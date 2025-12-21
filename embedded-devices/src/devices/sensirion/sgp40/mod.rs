//! The SGP40 is a metal-oxide gas sensor for indoor air quality applications from Sensirion.
//! It provides a VOC (Volatile Organic Compounds) index based on the detected gas concentration
//! and requires temperature and humidity compensation for accurate readings.
//!
//! The SGP40 features a digital I2C interface, low power consumption, and is designed for
//! easy integration into various air quality monitoring applications. The sensor outputs
//! a VOC index value that correlates with air quality, where lower values indicate better air quality.
//!
//! ## Usage (sync)
//!
//! ```rust
//! # #[cfg(feature = "sync")] mod test {
//! # fn test<I, D>(mut i2c: I, delay: D) -> Result<(), embedded_devices::devices::sensirion::sgp40::InitError<I::Error>>
//! # where
//! #   I: embedded_hal::i2c::I2c + embedded_hal::i2c::ErrorType,
//! #   D: embedded_hal::delay::DelayNs
//! # {
//! use embedded_devices::devices::sensirion::sgp40::{SGP40Sync, address::Address};
//! use embedded_devices::sensor::ContinuousSensorSync;
//! use uom::si::{
//!    ratio::percent,
//!    thermodynamic_temperature::degree_celsius,
//! };
//!
//! // Create and initialize the device
//! let mut sgp40 = SGP40Sync::new_i2c(delay, i2c, Address::Default);
//! sgp40.init()?;
//! sgp40.start_measuring()?;
//!
//! // Read measurements (requires temperature and humidity compensation)
//! let temperature = 25.0; // °C
//! let humidity = 50.0;   // %RH
//! let measurement = sgp40.next_measurement_with_compensation(temperature, humidity)?;
//! let voc_index = measurement.voc_index;
//! println!("Current VOC index: {:?}", voc_index);
//! # Ok(())
//! # }
//! # }
//! ```
//!
//! ## Usage (async)
//!
//! ```rust
//! # #[cfg(feature = "async")] mod test {
//! # async fn test<I, D>(mut i2c: I, delay: D) -> Result<(), embedded_devices::devices::sensirion::sgp40::InitError<I::Error>>
//! # where
//! #   I: embedded_hal_async::i2c::I2c + embedded_hal_async::i2c::ErrorType,
//! #   D: embedded_hal_async::delay::DelayNs
//! # {
//! use embedded_devices::devices::sensirion::sgp40::{SGP40Async, address::Address};
//! use embedded_devices::sensor::ContinuousSensorAsync;
//! use uom::si::{
//!    ratio::percent,
//!    thermodynamic_temperature::degree_celsius,
//! };
//!
//! // Create and initialize the device
//! let mut sgp40 = SGP40Async::new_i2c(delay, i2c, Address::Default);
//! sgp40.init().await?;
//! sgp40.start_measuring().await?;
//!
//! // Read measurements (requires temperature and humidity compensation)
//! let temperature = 25.0; // °C
//! let humidity = 50.0;   // %RH
//! let measurement = sgp40.next_measurement_with_compensation(temperature, humidity).await?;
//! let voc_index = measurement.voc_index;
//! println!("Current VOC index: {:?}", voc_index);
//! # Ok(())
//! # }
//! # }
//! ```

use self::commands::{
    CompensationParams, ExecuteConditioning, GetFeatureSet, HeaterOff, MeasureIndex,
    MeasureRawSignal, SelfTest,
};
use embedded_devices_derive::{forward_command_fns, sensor};
use uom::si::f64::{Ratio, ThermodynamicTemperature};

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
    #[error("self-test failed with result: {0:#02x}")]
    SelfTestFailed(u8),
    /// Invalid feature set
    #[error("invalid feature set: version={version:#02x}, product_type={product_type:#02x}, product_version={product_version:#02x}")]
    InvalidFeatureSet {
        version: u8,
        product_type: u8,
        product_version: u8,
    },
}

/// Measurement data for SGP40
#[derive(Debug, embedded_devices_derive::Measurement)]
pub struct Measurement {
    /// VOC index value (0-500, where lower is better air quality)
    #[measurement(VocIndex)]
    pub voc_index: Ratio,
}

/// The SGP40 is a metal-oxide gas sensor for indoor air quality applications from Sensirion.
/// It provides a VOC (Volatile Organic Compounds) index based on the detected gas concentration
/// and requires temperature and humidity compensation for accurate readings.
///
/// For a full description and usage examples, refer to the [module documentation](self).
#[maybe_async_cfg::maybe(
    idents(
        hal(sync = "embedded_hal", async = "embedded_hal_async"),
        CommandInterface,
        I2cDevice
    ),
    sync(feature = "sync"),
    async(feature = "async")
)]
pub struct SGP40<D: hal::delay::DelayNs, I: embedded_interfaces::commands::CommandInterface> {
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
impl<D, I> SGP40<D, embedded_interfaces::i2c::I2cDevice<I, hal::i2c::SevenBitAddress>>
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

pub trait SGP40Command {}

#[forward_command_fns]
#[sensor(VocIndex)]
#[maybe_async_cfg::maybe(
    idents(
        hal(sync = "embedded_hal", async = "embedded_hal_async"),
        CommandInterface,
        ResettableDevice
    ),
    sync(feature = "sync"),
    async(feature = "async")
)]
impl<D: hal::delay::DelayNs, I: embedded_interfaces::commands::CommandInterface> SGP40<D, I> {
    /// Initializes the sensor by performing a self-test and conditioning.
    pub async fn init(&mut self) -> Result<(), InitError<I::BusError>> {
        // Datasheet specifies a short delay after power-up
        self.delay.delay_ms(10).await;

        // Perform self-test
        let self_test_result = self.execute::<SelfTest>(()).await?;
        if self_test_result.read_result() != 0x00 {
            return Err(InitError::SelfTestFailed(self_test_result.read_result()));
        }

        // Check feature set
        let feature_set = self.execute::<GetFeatureSet>(()).await?;
        // Validate that this is indeed an SGP40
        // SGP40 should have specific product type and version
        if feature_set.read_product_type() != 0x01 || feature_set.read_product_version() != 0x00 {
            return Err(InitError::InvalidFeatureSet {
                version: feature_set.read_feature_set_version(),
                product_type: feature_set.read_product_type(),
                product_version: feature_set.read_product_version(),
            });
        }

        // Execute conditioning to prepare the sensor
        let default_compensation = CompensationParams::default();
        self.execute::<ExecuteConditioning>(default_compensation).await?;

        Ok(())
    }

    /// Read the raw gas sensor signal with temperature and humidity compensation
    pub async fn read_raw_signal(
        &mut self,
        temperature: ThermodynamicTemperature,
        humidity: Ratio,
    ) -> Result<u16, TransportError<I::BusError>> {
        let compensation = CompensationParams::default()
            .with_temperature(temperature)
            .with_relative_humidity(humidity);
        
        let result = self.execute::<MeasureRawSignal>(compensation).await?;
        Ok(result.read_raw_signal())
    }

    /// Read the VOC index with temperature and humidity compensation
    pub async fn read_voc_index(
        &mut self,
        temperature: ThermodynamicTemperature,
        humidity: Ratio,
    ) -> Result<u16, TransportError<I::BusError>> {
        let compensation = CompensationParams::default()
            .with_temperature(temperature)
            .with_relative_humidity(humidity);
        
        let result = self.execute::<MeasureIndex>(compensation).await?;
        Ok(result.read_voc_index())
    }

    /// Get the next measurement with automatic temperature and humidity compensation
    pub async fn next_measurement_with_compensation(
        &mut self,
        temperature: f64,
        humidity: f64,
    ) -> Result<Measurement, TransportError<I::BusError>> {
        use uom::si::{ratio::ratio, thermodynamic_temperature::degree_celsius};
        
        let temp = ThermodynamicTemperature::new::<degree_celsius>(temperature);
        let rh = Ratio::new::<ratio>(humidity / 100.0);
        
        let voc_index_raw = self.read_voc_index(temp, rh).await?;
        // VOC index is a unitless value from 0-500, convert to ratio (0-500 scale)
        let voc_index = Ratio::new::<ratio>(voc_index_raw as f64);
        Ok(Measurement { voc_index })
    }

    /// Get the next measurement with typed temperature and humidity compensation
    pub async fn next_measurement_with_typed_compensation(
        &mut self,
        temperature: ThermodynamicTemperature,
        humidity: Ratio,
    ) -> Result<Measurement, TransportError<I::BusError>> {
        use uom::si::ratio::ratio;
        
        let voc_index_raw = self.read_voc_index(temperature, humidity).await?;
        // VOC index is a unitless value from 0-500, convert to ratio (0-500 scale)
        let voc_index = Ratio::new::<ratio>(voc_index_raw as f64);
        Ok(Measurement { voc_index })
    }

    /// Turn off the heater to reduce power consumption
    pub async fn turn_off_heater(&mut self) -> Result<(), TransportError<I::BusError>> {
        self.execute::<HeaterOff>(()).await?;
        Ok(())
    }
}

#[maybe_async_cfg::maybe(
    idents(
        hal(sync = "embedded_hal", async = "embedded_hal_async"),
        CommandInterface,
        ResettableDevice
    ),
    sync(feature = "sync"),
    async(feature = "async")
)]
impl<D: hal::delay::DelayNs, I: embedded_interfaces::commands::CommandInterface> crate::device::ResettableDevice
    for SGP40<D, I>
{
    type Error = TransportError<I::BusError>;

    /// Resets the sensor by turning off the heater
    async fn reset(&mut self) -> Result<(), Self::Error> {
        self.turn_off_heater().await?;
        // Wait a bit for the sensor to reset
        self.delay.delay_ms(100).await;
        Ok(())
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
    for SGP40<D, I>
{
    type Error = TransportError<I::BusError>;
    type Measurement = Measurement;

    /// SGP40 doesn't have continuous measurement mode, but we can simulate it
    /// by taking periodic measurements. This method doesn't start any internal
    /// measurement process but prepares the sensor for measurements.
    async fn start_measuring(&mut self) -> Result<(), Self::Error> {
        // SGP40 is always ready for measurements when called
        // We could execute conditioning here if needed
        Ok(())
    }

    /// Stop measuring (turn off heater to save power)
    async fn stop_measuring(&mut self) -> Result<(), Self::Error> {
        self.turn_off_heater().await
    }

    /// Expected amount of time between measurements in microseconds.
    /// SGP40 measurements take about 25ms plus processing time.
    async fn measurement_interval_us(&mut self) -> Result<u32, Self::Error> {
        Ok(100_000) // 100ms recommended interval for VOC measurements
    }

    /// Returns the most recent measurement.
    /// Note: This requires external temperature and humidity compensation,
    /// so this method returns None as it cannot be implemented without parameters.
    async fn current_measurement(&mut self) -> Result<Option<Self::Measurement>, Self::Error> {
        // Cannot provide measurement without temperature/humidity compensation
        Ok(None)
    }

    /// SGP40 doesn't have a data ready flag, so this always returns false
    async fn is_measurement_ready(&mut self) -> Result<bool, Self::Error> {
        Ok(false)
    }

    /// Wait indefinitely and get next measurement.
    /// Note: This method uses default compensation values (25°C, 50%RH).
    async fn next_measurement(&mut self) -> Result<Self::Measurement, Self::Error> {
        self.next_measurement_with_compensation(25.0, 50.0).await
    }
}
