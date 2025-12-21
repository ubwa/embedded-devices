//! The SGP30 is a digital multi-pixel gas sensor for indoor air quality applications.
//! It outputs CO2 equivalent (eCO2) and Total Volatile Organic Compounds (TVOC) signals.
//!
//! ## Usage (sync)
//!
//! ```rust
//! # #[cfg(feature = "sync")] mod test {
//! # fn test<I, D>(mut i2c: I, delay: D) -> Result<(), embedded_devices::devices::sensirion::sgp30::InitError<I::Error>>
//! # where
//! #   I: embedded_hal::i2c::I2c + embedded_hal::i2c::ErrorType,
//! #   D: embedded_hal::delay::DelayNs
//! # {
//! use embedded_devices::devices::sensirion::sgp30::{SGP30Sync, address::Address};
//! use embedded_devices::sensor::ContinuousSensorSync;
//! use uom::si::ratio::{part_per_million, part_per_billion};
//!
//! // Create and initialize the device
//! let mut sgp30 = SGP30Sync::new_i2c(delay, i2c, Address::Default);
//! sgp30.init()?;
//! sgp30.start_measuring()?;
//!
//! // Read measurements
//! let measurement = sgp30.next_measurement()?;
//! println!("eCO2: {:?}, TVOC: {:?}", measurement.eco2_concentration, measurement.tvoc_concentration);
//! # Ok(())
//! # }
//! # }
//! ```

use self::commands::{
    AbsoluteHumidity, GetFeatureSet, InitAirQuality, MeasureAirQuality, MeasureTest,
};
use embedded_devices_derive::{forward_command_fns, sensor};
use uom::si::f64::Ratio;

pub mod address;
pub mod commands;

/// Any CRC or Bus related error
pub type TransportError<E> = embedded_interfaces::TransportError<super::commands::Crc8Error, E>;

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Debug, thiserror::Error)]
pub enum InitError<BusError> {
    /// Transport error
    #[error("transport error")]
    Transport(#[from] TransportError<BusError>),
    /// Self-test failed
    #[error("self-test failed with result: {0:#04x}")]
    SelfTestFailed(u16),
    /// Invalid feature set
    #[error("invalid feature set: product_type={product_type:#02x}, product_version={product_version:#02x}")]
    InvalidFeatureSet {
        product_type: u8,
        product_version: u8,
    },
}

/// Measurement data for SGP30
#[derive(Debug, embedded_devices_derive::Measurement)]
pub struct Measurement {
    /// CO2 equivalent concentration
    #[measurement(Eco2Concentration)]
    pub eco2_concentration: Ratio,
    /// Total VOC concentration
    #[measurement(TvocConcentration)]
    pub tvoc_concentration: Ratio,
}

/// The SGP30 is a digital multi-pixel gas sensor for indoor air quality applications.
#[maybe_async_cfg::maybe(
    idents(
        hal(sync = "embedded_hal", async = "embedded_hal_async"),
        CommandInterface,
        I2cDevice
    ),
    sync(feature = "sync"),
    async(feature = "async")
)]
pub struct SGP30<D: hal::delay::DelayNs, I: embedded_interfaces::commands::CommandInterface> {
    /// The delay provider
    delay: D,
    /// The interface to communicate with the device
    interface: I,
}

#[maybe_async_cfg::maybe(
    idents(hal(sync = "embedded_hal", async = "embedded_hal_async"), I2cDevice),
    sync(feature = "sync"),
    async(feature = "async")
)]
impl<D, I> SGP30<D, embedded_interfaces::i2c::I2cDevice<I, hal::i2c::SevenBitAddress>>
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
    pub fn new_i2c(delay: D, interface: I, address: self::address::Address) -> Self {
        Self {
            delay,
            interface: embedded_interfaces::i2c::I2cDevice::new(interface, address.into()),
        }
    }
}

pub trait SGP30Command {}

#[forward_command_fns]
#[sensor(Eco2Concentration, TvocConcentration)]
#[maybe_async_cfg::maybe(
    idents(
        hal(sync = "embedded_hal", async = "embedded_hal_async"),
        CommandInterface,
        ResettableDevice
    ),
    sync(feature = "sync"),
    async(feature = "async")
)]
impl<D: hal::delay::DelayNs, I: embedded_interfaces::commands::CommandInterface> SGP30<D, I> {
    /// Initializes the sensor by performing a self-test and conditioning.
    pub async fn init(&mut self) -> Result<(), InitError<I::BusError>> {
        // Datasheet specifies a short delay after power-up (0.6ms)
        self.delay.delay_ms(1).await;

        // Check feature set
        let feature_set = self.execute::<GetFeatureSet>(()).await?;
        // SGP30 product type is 0
        if feature_set.read_product_type() != 0 {
            return Err(InitError::InvalidFeatureSet {
                product_type: feature_set.read_product_type(),
                product_version: feature_set.read_product_version(),
            });
        }

        // Perform self-test
        let self_test_result = self.execute::<MeasureTest>(()).await?;
        if self_test_result.read_result() != 0xD400 {
            return Err(InitError::SelfTestFailed(self_test_result.read_result()));
        }

        // Initialize air quality measurement
        self.execute::<InitAirQuality>(()).await?;

        Ok(())
    }

    /// Set absolute humidity for compensation.
    ///
    /// `humidity` is in g/m³.
    pub async fn set_absolute_humidity(&mut self, humidity: f64) -> Result<(), TransportError<I::BusError>> {
        use uom::si::mass_concentration::gram_per_cubic_meter;
        let params = AbsoluteHumidity::default()
            .with_value(uom::si::f64::MassConcentration::new::<gram_per_cubic_meter>(humidity));
        self.execute::<commands::SetHumidity>(params).await?;
        Ok(())
    }

    /// Performs a measurement.
    ///
    /// Note: The first 15s after initialization, the sensor returns 400 ppm CO2eq and 0 ppb TVOC.
    pub async fn measure(&mut self) -> Result<Measurement, TransportError<I::BusError>> {
        let raw = self.execute::<MeasureAirQuality>(()).await?;
        Ok(Measurement {
            eco2_concentration: raw.read_co2_eq(),
            tvoc_concentration: raw.read_tvoc(),
        })
    }

    /// Returns the raw H2 and Ethanol signals.
    ///
    /// These are useful for custom algorithms or debugging.
    pub async fn measure_raw_signals(&mut self) -> Result<(u16, u16), TransportError<I::BusError>> {
        let raw = self.execute::<commands::MeasureRawSignals>(()).await?;
        Ok((raw.read_h2_signal(), raw.read_ethanol_signal()))
    }

    /// Returns the baseline values for eCO2 and TVOC.
    ///
    /// These values can be stored in non-volatile memory and restored after power cycling
    /// using [`Self::set_baseline`] to speed up sensor warm-up.
    pub async fn get_baseline(&mut self) -> Result<(u16, u16), TransportError<I::BusError>> {
        let baseline = self.execute::<commands::GetBaseline>(()).await?;
        Ok((baseline.read_co2_eq_baseline(), baseline.read_tvoc_baseline()))
    }

    /// Sets the baseline values for eCO2 and TVOC.
    ///
    /// Use values previously obtained from [`Self::get_baseline`] to restore sensor state
    /// after power cycling.
    pub async fn set_baseline(&mut self, eco2_baseline: u16, tvoc_baseline: u16) -> Result<(), TransportError<I::BusError>> {
        let baseline = commands::Baseline::default()
            .with_co2_eq_baseline(eco2_baseline)
            .with_tvoc_baseline(tvoc_baseline);
        self.execute::<commands::SetBaseline>(baseline).await?;
        Ok(())
    }

    /// Returns the serial number of the sensor.
    pub async fn get_serial_number(&mut self) -> Result<u64, TransportError<I::BusError>> {
        let serial = self.execute::<commands::GetSerialNumber>(()).await?;
        let word1 = serial.read_word1() as u64;
        let word2 = serial.read_word2() as u64;
        let word3 = serial.read_word3() as u64;
        Ok((word1 << 32) | (word2 << 16) | word3)
    }

    /// Returns the feature set version.
    ///
    /// Returns (product_type, product_version).
    pub async fn get_feature_set(&mut self) -> Result<(u8, u8), TransportError<I::BusError>> {
        let feature_set = self.execute::<GetFeatureSet>(()).await?;
        Ok((feature_set.read_product_type(), feature_set.read_product_version()))
    }
}

#[maybe_async_cfg::maybe(
    idents(
        hal(sync = "embedded_hal", async = "embedded_hal_async"),
        CommandInterface,
        ContinuousSensor
    ),
    sync(feature = "sync"),
    async(feature = "async")
)]
impl<D: hal::delay::DelayNs, I: embedded_interfaces::commands::CommandInterface> crate::sensor::ContinuousSensor
    for SGP30<D, I>
{
    type Error = TransportError<I::BusError>;
    type Measurement = Measurement;

    async fn start_measuring(&mut self) -> Result<(), Self::Error> {
        // SGP30 needs InitAirQuality which is done in init().
        // But if we stopped measuring (which isn't really a thing for SGP30 other than stopping calls),
        // we might want to re-init.
        // However, the datasheet says "Init_air_quality" should be sent after power-up.
        // If we call it again, it resets the baseline.
        // So maybe we shouldn't call it here if we want to preserve baseline?
        // But `start_measuring` implies starting a session.
        // For now, let's assume the user calls init() once.
        // We can just do nothing here, or re-send InitAirQuality.
        // Re-sending InitAirQuality resets the baseline, which might be what we want for "start_measuring".
        self.execute::<InitAirQuality>(()).await?;
        Ok(())
    }

    async fn stop_measuring(&mut self) -> Result<(), Self::Error> {
        // No stop command.
        Ok(())
    }

    async fn measurement_interval_us(&mut self) -> Result<u32, Self::Error> {
        // 1 second interval recommended
        Ok(1_000_000)
    }

    async fn current_measurement(&mut self) -> Result<Option<Self::Measurement>, Self::Error> {
        // SGP30 doesn't store the last measurement, we have to trigger one.
        // But `current_measurement` implies reading a register without triggering.
        // SGP30 doesn't support this.
        Ok(None)
    }

    async fn is_measurement_ready(&mut self) -> Result<bool, Self::Error> {
        Ok(true)
    }

    async fn next_measurement(&mut self) -> Result<Self::Measurement, Self::Error> {
        self.measure().await
    }
}
