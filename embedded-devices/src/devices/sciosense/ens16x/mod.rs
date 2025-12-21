//! Common definitions for ENS160 and ENS161 sensors.
//!
//! The ENS16x series are digital metal-oxide multi-gas sensors for indoor air quality monitoring.
//! They use metal-oxide (MOX) technology to detect a broad range of volatile organic compounds
//! (VOCs) including ethanol, toluene, hydrogen and oxidizing gases.
//!
//! ## Warmup Period
//!
//! The ENS16x sensors require a warmup period after power-on:
//! - **Initial warmup**: ~3 minutes for stable readings
//! - **Full conditioning**: ~1 hour for optimal accuracy
//!
//! During warmup, the `DeviceStatus` register's `validity` field indicates the current state.
//! Readings taken during warmup may be less accurate.
//!
//! ## Operating Modes
//!
//! The sensors support multiple operating modes:
//! - **Standard**: 1 second measurement rate (default for most applications)
//! - **Low Power**: 30 second measurement rate (for battery-powered devices)
//! - **Idle**: Low power mode, no measurements
//! - **Deep Sleep**: Lowest power mode

mod address;
pub mod registers;

pub use address::ENS16xAddress;

use embedded_devices_derive::{forward_register_fns, sensor};
use embedded_interfaces::TransportError;
use uom::si::f64::Ratio;
use uom::si::ratio::ratio;

use self::registers::{
    AqiUba, Command, DataAqi, DataEco2, DataTvoc, DeviceStatus, GprRead4, GprRead5, GprRead6,
    OpMode, OperatingMode, PartId, RhIn, TempIn, ValidityFlag,
};

/// Error type for ENS16x initialization.
#[derive(Debug, thiserror::Error)]
pub enum InitError<BusError> {
    /// Transport error
    #[error("transport error")]
    Transport(#[from] TransportError<(), BusError>),
    /// Invalid Part ID was encountered
    #[error("invalid part id {0:#06x}")]
    InvalidPartId(u16),
}

/// Measurement data from the ENS16x sensors.
#[derive(Debug, embedded_devices_derive::Measurement)]
pub struct Measurement {
    /// Equivalent CO2 concentration in ppm (400-65000).
    #[measurement(Eco2Concentration)]
    pub eco2_concentration: Ratio,
    /// Total VOC concentration in ppb (0-65000).
    #[measurement(TvocConcentration)]
    pub tvoc_concentration: Ratio,
    /// Air Quality Index on UBA scale (1-5).
    #[measurement(AirQualityIndex)]
    pub air_quality_index: Ratio,
}

/// Common device struct for ENS160 and ENS161 sensors.
///
/// The ENS16x sensors are digital metal-oxide multi-gas sensors providing
/// eCO2, TVOC, and AQI readings. The `PART_ID` const parameter is used to
/// validate the correct sensor type during initialization.
#[maybe_async_cfg::maybe(
    idents(hal(sync = "embedded_hal", async = "embedded_hal_async"), RegisterInterface),
    sync(feature = "sync"),
    async(feature = "async")
)]
pub struct ENS16xCommon<
    D: hal::delay::DelayNs,
    I: embedded_interfaces::registers::RegisterInterface,
    const PART_ID: u16,
> {
    /// The delay provider.
    delay: D,
    /// The interface to communicate with the device.
    interface: I,
}

/// Marker trait for ENS16x registers.
pub trait ENS16xCommonRegister {}

#[maybe_async_cfg::maybe(
    idents(hal(sync = "embedded_hal", async = "embedded_hal_async"), I2cDevice),
    sync(feature = "sync"),
    async(feature = "async")
)]
impl<D, I, const PART_ID: u16>
    ENS16xCommon<D, embedded_interfaces::i2c::I2cDevice<I, hal::i2c::SevenBitAddress>, PART_ID>
where
    I: hal::i2c::I2c<hal::i2c::SevenBitAddress> + hal::i2c::ErrorType,
    D: hal::delay::DelayNs,
{
    /// Initializes a new device with the given address on the specified bus.
    /// This consumes the I2C bus `I`.
    ///
    /// Before using this device, you should call the [`Self::init`] method which
    /// initializes the device and ensures that it is working correctly.
    #[inline]
    pub fn new_i2c(delay: D, interface: I, address: ENS16xAddress) -> Self {
        Self {
            delay,
            interface: embedded_interfaces::i2c::I2cDevice::new(interface, address.into()),
        }
    }
}

#[forward_register_fns]
#[sensor(Eco2Concentration, TvocConcentration, AirQualityIndex)]
#[maybe_async_cfg::maybe(
    idents(
        hal(sync = "embedded_hal", async = "embedded_hal_async"),
        RegisterInterface,
    ),
    sync(feature = "sync"),
    async(feature = "async")
)]
impl<D: hal::delay::DelayNs, I: embedded_interfaces::registers::RegisterInterface, const PART_ID: u16>
    ENS16xCommon<D, I, PART_ID>
{
    /// Initialize the sensor by verifying its part ID and transitioning to idle mode.
    ///
    /// After initialization, the sensor is in Idle mode. Call [`Self::set_operating_mode`]
    /// to start measurements.
    ///
    /// Note: The sensor requires approximately 3 minutes of warmup time for stable readings,
    /// and up to 1 hour for optimal accuracy.
    pub async fn init(&mut self) -> Result<(), InitError<I::BusError>> {
        // Wait for sensor boot-up (10ms typical)
        self.delay.delay_ms(10).await;

        // Verify part ID
        let part_id = self.read_register::<PartId>().await?.read_part_id();
        if part_id != PART_ID {
            return Err(InitError::InvalidPartId(part_id));
        }

        // Transition to idle mode
        self.write_register(OpMode::default().with_mode(OperatingMode::Idle))
            .await?;

        // Wait for mode transition
        self.delay.delay_ms(10).await;

        Ok(())
    }

    /// Set the operating mode of the sensor.
    ///
    /// - [`OperatingMode::Standard`]: 1 second measurement rate
    /// - [`OperatingMode::LowPower`]: 30 second measurement rate
    /// - [`OperatingMode::Idle`]: Low power mode, no measurements
    /// - [`OperatingMode::DeepSleep`]: Lowest power mode
    pub async fn set_operating_mode(
        &mut self,
        mode: OperatingMode,
    ) -> Result<(), TransportError<(), I::BusError>> {
        self.write_register(OpMode::default().with_mode(mode)).await?;

        // Wait for mode transition
        self.delay.delay_ms(10).await;

        Ok(())
    }

    /// Get the current device status.
    ///
    /// Use this to check:
    /// - `new_data`: Whether new measurement data is available
    /// - `validity`: Current warmup state (Normal, WarmUp, InitialStartUp, Invalid)
    /// - `error`: Whether an error was detected
    pub async fn get_status(&mut self) -> Result<DeviceStatus, TransportError<(), I::BusError>> {
        self.read_register::<DeviceStatus>().await
    }

    /// Set temperature compensation value.
    ///
    /// Providing ambient temperature improves measurement accuracy.
    /// Temperature should be in degrees Celsius.
    pub async fn set_temperature_compensation(
        &mut self,
        temperature_celsius: f64,
    ) -> Result<(), TransportError<(), I::BusError>> {
        // Temperature is encoded as (T + 273.15) * 64
        let raw_temp = ((temperature_celsius + 273.15) * 64.0) as u16;
        self.write_register(TempIn::default().with_raw_temperature(raw_temp))
            .await
    }

    /// Set relative humidity compensation value.
    ///
    /// Providing ambient humidity improves measurement accuracy.
    /// Humidity should be in percent (0-100).
    pub async fn set_humidity_compensation(
        &mut self,
        humidity_percent: f64,
    ) -> Result<(), TransportError<(), I::BusError>> {
        // Humidity is encoded as RH% * 512
        let raw_rh = (humidity_percent * 512.0) as u16;
        self.write_register(RhIn::default().with_raw_humidity(raw_rh)).await
    }

    /// Set both temperature and humidity compensation values.
    ///
    /// This is a convenience method that sets both compensation values.
    pub async fn set_compensation(
        &mut self,
        temperature_celsius: f64,
        humidity_percent: f64,
    ) -> Result<(), TransportError<(), I::BusError>> {
        self.set_temperature_compensation(temperature_celsius).await?;
        self.set_humidity_compensation(humidity_percent).await
    }

    /// Get the firmware version.
    ///
    /// Returns (major, minor, release) version numbers.
    pub async fn get_firmware_version(&mut self) -> Result<(u8, u8, u8), TransportError<(), I::BusError>> {
        // Send command to read firmware version
        self.write_register(Command::default().with_command(0x0E))
            .await?;

        // Wait for GPR data
        self.delay.delay_ms(10).await;

        let major = self.read_register::<GprRead4>().await?.read_fw_major();
        let minor = self.read_register::<GprRead5>().await?.read_fw_minor();
        let release = self.read_register::<GprRead6>().await?.read_fw_release();

        Ok((major, minor, release))
    }
}

#[maybe_async_cfg::maybe(
    idents(
        hal(sync = "embedded_hal", async = "embedded_hal_async"),
        RegisterInterface,
        ContinuousSensor
    ),
    sync(feature = "sync"),
    async(feature = "async")
)]
impl<D: hal::delay::DelayNs, I: embedded_interfaces::registers::RegisterInterface, const PART_ID: u16>
    crate::sensor::ContinuousSensor for ENS16xCommon<D, I, PART_ID>
{
    type Error = TransportError<(), I::BusError>;
    type Measurement = Measurement;

    /// Starts continuous measurement in Standard mode (1 second interval).
    ///
    /// Use [`ENS16xCommon::set_operating_mode`] to switch to Low Power mode (30 second interval)
    /// if lower power consumption is required.
    async fn start_measuring(&mut self) -> Result<(), Self::Error> {
        self.write_register(OpMode::default().with_mode(OperatingMode::Standard))
            .await
    }

    /// Stops continuous measurement by transitioning to Idle mode.
    async fn stop_measuring(&mut self) -> Result<(), Self::Error> {
        self.write_register(OpMode::default().with_mode(OperatingMode::Idle))
            .await
    }

    /// Returns the measurement interval in microseconds.
    ///
    /// - Standard mode: 1,000,000 µs (1 second)
    /// - Low Power mode: 30,000,000 µs (30 seconds)
    async fn measurement_interval_us(&mut self) -> Result<u32, Self::Error> {
        let mode = self.read_register::<OpMode>().await?.read_mode();
        match mode {
            OperatingMode::Standard => Ok(1_000_000),
            OperatingMode::LowPower => Ok(30_000_000),
            _ => Ok(1_000_000), // Default to standard interval
        }
    }

    /// Returns the most recent measurement, or None if data is invalid.
    ///
    /// Returns None if:
    /// - No new data is available
    /// - The sensor is in warmup phase with invalid data
    async fn current_measurement(&mut self) -> Result<Option<Self::Measurement>, Self::Error> {
        // Check status first
        let status = self.read_register::<DeviceStatus>().await?;

        // Check for valid data
        if status.read_validity() == ValidityFlag::Invalid {
            return Ok(None);
        }

        if !status.read_new_data() {
            return Ok(None);
        }

        // Read measurement data
        let eco2 = self.read_register::<DataEco2>().await?.read_eco2_ppm();
        let tvoc = self.read_register::<DataTvoc>().await?.read_tvoc_ppb();
        let aqi_raw = self.read_register::<DataAqi>().await?.read_aqi_uba();

        // Convert AQI enum to numeric value
        let aqi = match aqi_raw {
            AqiUba::Invalid => 0,
            AqiUba::Excellent => 1,
            AqiUba::Good => 2,
            AqiUba::Moderate => 3,
            AqiUba::Poor => 4,
            AqiUba::Unhealthy => 5,
            AqiUba::Reserved(v) => v as u32,
        };

        Ok(Some(Measurement {
            eco2_concentration: Ratio::new::<ratio>(eco2 as f64),
            tvoc_concentration: Ratio::new::<ratio>(tvoc as f64),
            air_quality_index: Ratio::new::<ratio>(aqi as f64),
        }))
    }

    /// Returns true if new measurement data is available.
    async fn is_measurement_ready(&mut self) -> Result<bool, Self::Error> {
        let status = self.read_register::<DeviceStatus>().await?;
        Ok(status.read_new_data())
    }

    /// Waits for the next measurement and returns it.
    async fn next_measurement(&mut self) -> Result<Self::Measurement, Self::Error> {
        let interval = self.measurement_interval_us().await?;
        self.delay.delay_us(interval).await;
        self.current_measurement()
            .await?
            .ok_or_else(|| TransportError::Unexpected("measurement was not ready even though we expected it to be"))
    }
}
