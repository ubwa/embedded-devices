//! The SHT40 is a 4th generation digital temperature and humidity sensor from Sensirion's
//! SHT4x family, offering excellent accuracy and low power consumption.
//!
//! The SHT4x sensor family features a digital I2C interface, fast startup time, and an integrated
//! heater for sensor conditioning. The SHT40 is the base variant with ±0.2°C temperature accuracy
//! and ±1.8% RH humidity accuracy.
//!
//! ## Usage (sync)
//!
//! ```rust
//! # #[cfg(feature = "sync")] mod test {
//! # fn test<I, D>(mut i2c: I, delay: D) -> Result<(), embedded_devices::devices::sensirion::sht40::TransportError<I::Error>>
//! # where
//! #   I: embedded_hal::i2c::I2c + embedded_hal::i2c::ErrorType,
//! #   D: embedded_hal::delay::DelayNs
//! # {
//! use embedded_devices::devices::sensirion::sht40::{SHT40Sync, address::Address};
//! use embedded_devices::sensor::OneshotSensorSync;
//! use uom::si::{
//!    ratio::percent,
//!    thermodynamic_temperature::degree_celsius,
//! };
//!
//! // Create and initialize the device
//! let mut sht40 = SHT40Sync::new_i2c(delay, i2c, Address::Default);
//! sht40.init()?;
//!
//! // Read measurements
//! let measurement = sht40.measure()?;
//! let humidity = measurement.relative_humidity.get::<percent>();
//! let temperature = measurement.temperature.get::<degree_celsius>();
//! println!("Current measurement: {:?}%RH, {:?}°C", humidity, temperature);
//! # Ok(())
//! # }
//! # }
//! ```
//!
//! ## Usage (async)
//!
//! ```rust
//! # #[cfg(feature = "async")] mod test {
//! # async fn test<I, D>(mut i2c: I, delay: D) -> Result<(), embedded_devices::devices::sensirion::sht40::TransportError<I::Error>>
//! # where
//! #   I: embedded_hal_async::i2c::I2c + embedded_hal_async::i2c::ErrorType,
//! #   D: embedded_hal_async::delay::DelayNs
//! # {
//! use embedded_devices::devices::sensirion::sht40::{SHT40Async, address::Address};
//! use embedded_devices::sensor::OneshotSensorAsync;
//! use uom::si::{
//!    ratio::percent,
//!    thermodynamic_temperature::degree_celsius,
//! };
//!
//! // Create and initialize the device
//! let mut sht40 = SHT40Async::new_i2c(delay, i2c, Address::Default);
//! sht40.init().await?;
//!
//! // Read measurements
//! let measurement = sht40.measure().await?;
//! let humidity = measurement.relative_humidity.get::<percent>();
//! let temperature = measurement.temperature.get::<degree_celsius>();
//! println!("Current measurement: {:?}%RH, {:?}°C", humidity, temperature);
//! # Ok(())
//! # }
//! # }
//! ```

use self::commands::{
    ActivateHeater110mW100ms, ActivateHeater110mW1s, ActivateHeater200mW100ms, ActivateHeater200mW1s,
    ActivateHeater20mW100ms, ActivateHeater20mW1s, MeasureHighPrecision, MeasureLowPrecision, MeasureMediumPrecision,
    ReadSerialNumber, SoftReset,
};
use embedded_devices_derive::{forward_command_fns, sensor};
use uom::si::f64::{Ratio, ThermodynamicTemperature};

use super::commands::Crc8Error;
use super::sht4x::commands::RawMeasurement;

pub use super::sht4x::address;
pub mod commands;

/// Any CRC or Bus related error
pub type TransportError<E> = embedded_interfaces::TransportError<Crc8Error, E>;

/// Measurement data
#[derive(Debug, embedded_devices_derive::Measurement)]
pub struct Measurement {
    /// Ambient relative humidity
    #[measurement(RelativeHumidity)]
    pub relative_humidity: Ratio,
    /// Ambient temperature
    #[measurement(Temperature)]
    pub temperature: ThermodynamicTemperature,
}

/// The SHT40 is a 4th generation digital temperature and humidity sensor from Sensirion's
/// SHT4x family, offering excellent accuracy and low power consumption.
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
pub struct SHT40<D: hal::delay::DelayNs, I: embedded_interfaces::commands::CommandInterface> {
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
impl<D, I> SHT40<D, embedded_interfaces::i2c::I2cDevice<I, hal::i2c::SevenBitAddress>>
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

pub trait SHT40Command {}

#[forward_command_fns]
#[sensor(RelativeHumidity, Temperature)]
#[maybe_async_cfg::maybe(
    idents(
        hal(sync = "embedded_hal", async = "embedded_hal_async"),
        CommandInterface,
        ResettableDevice
    ),
    sync(feature = "sync"),
    async(feature = "async")
)]
impl<D: hal::delay::DelayNs, I: embedded_interfaces::commands::CommandInterface> SHT40<D, I> {
    /// Initializes the sensor by performing a soft reset.
    pub async fn init(&mut self) -> Result<(), TransportError<I::BusError>> {
        use crate::device::ResettableDevice;

        // Datasheet specifies 1ms for power-up
        self.delay.delay_ms(1).await;
        self.reset().await?;
        Ok(())
    }

    /// Reads the unique serial number of the sensor.
    pub async fn serial_number(&mut self) -> Result<[u8; 4], TransportError<I::BusError>> {
        let serial: super::sht4x::commands::SerialNumber = self.execute::<ReadSerialNumber>(()).await?;
        Ok(serial.read_serial_number())
    }

    /// Performs a single measurement with high precision (repeatability).
    /// Measurement duration is typically 8.3ms.
    pub async fn measure_high_precision(&mut self) -> Result<Measurement, TransportError<I::BusError>> {
        let raw: RawMeasurement = self.execute::<MeasureHighPrecision>(()).await?;
        Ok(Measurement {
            relative_humidity: raw.read_relative_humidity(),
            temperature: raw.read_temperature(),
        })
    }

    /// Performs a single measurement with medium precision (repeatability).
    /// Measurement duration is typically 4.5ms.
    pub async fn measure_medium_precision(&mut self) -> Result<Measurement, TransportError<I::BusError>> {
        let raw: RawMeasurement = self.execute::<MeasureMediumPrecision>(()).await?;
        Ok(Measurement {
            relative_humidity: raw.read_relative_humidity(),
            temperature: raw.read_temperature(),
        })
    }

    /// Performs a single measurement with low precision (repeatability).
    /// Measurement duration is typically 1.7ms.
    pub async fn measure_low_precision(&mut self) -> Result<Measurement, TransportError<I::BusError>> {
        let raw: RawMeasurement = self.execute::<MeasureLowPrecision>(()).await?;
        Ok(Measurement {
            relative_humidity: raw.read_relative_humidity(),
            temperature: raw.read_temperature(),
        })
    }

    /// Activates the heater with 200mW for 1s, then measures with high precision.
    /// This can be used to verify proper heater functionality or to accelerate
    /// sensor re-conditioning after storage at high humidity.
    ///
    /// **Warning:** The heater should not be used continuously and there must be
    /// a minimum delay between heater activations to avoid damage to the sensor.
    pub async fn measure_with_heater_200mw_1s(&mut self) -> Result<Measurement, TransportError<I::BusError>> {
        let raw: RawMeasurement = self.execute::<ActivateHeater200mW1s>(()).await?;
        Ok(Measurement {
            relative_humidity: raw.read_relative_humidity(),
            temperature: raw.read_temperature(),
        })
    }

    /// Activates the heater with 200mW for 100ms, then measures with high precision.
    pub async fn measure_with_heater_200mw_100ms(&mut self) -> Result<Measurement, TransportError<I::BusError>> {
        let raw: RawMeasurement = self.execute::<ActivateHeater200mW100ms>(()).await?;
        Ok(Measurement {
            relative_humidity: raw.read_relative_humidity(),
            temperature: raw.read_temperature(),
        })
    }

    /// Activates the heater with 110mW for 1s, then measures with high precision.
    pub async fn measure_with_heater_110mw_1s(&mut self) -> Result<Measurement, TransportError<I::BusError>> {
        let raw: RawMeasurement = self.execute::<ActivateHeater110mW1s>(()).await?;
        Ok(Measurement {
            relative_humidity: raw.read_relative_humidity(),
            temperature: raw.read_temperature(),
        })
    }

    /// Activates the heater with 110mW for 100ms, then measures with high precision.
    pub async fn measure_with_heater_110mw_100ms(&mut self) -> Result<Measurement, TransportError<I::BusError>> {
        let raw: RawMeasurement = self.execute::<ActivateHeater110mW100ms>(()).await?;
        Ok(Measurement {
            relative_humidity: raw.read_relative_humidity(),
            temperature: raw.read_temperature(),
        })
    }

    /// Activates the heater with 20mW for 1s, then measures with high precision.
    pub async fn measure_with_heater_20mw_1s(&mut self) -> Result<Measurement, TransportError<I::BusError>> {
        let raw: RawMeasurement = self.execute::<ActivateHeater20mW1s>(()).await?;
        Ok(Measurement {
            relative_humidity: raw.read_relative_humidity(),
            temperature: raw.read_temperature(),
        })
    }

    /// Activates the heater with 20mW for 100ms, then measures with high precision.
    pub async fn measure_with_heater_20mw_100ms(&mut self) -> Result<Measurement, TransportError<I::BusError>> {
        let raw: RawMeasurement = self.execute::<ActivateHeater20mW100ms>(()).await?;
        Ok(Measurement {
            relative_humidity: raw.read_relative_humidity(),
            temperature: raw.read_temperature(),
        })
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
    for SHT40<D, I>
{
    type Error = TransportError<I::BusError>;

    /// Resets the sensor by issuing a soft reset command.
    async fn reset(&mut self) -> Result<(), Self::Error> {
        self.execute::<SoftReset>(()).await?;
        // Wait for the sensor to be ready after reset
        self.delay.delay_ms(1).await;
        Ok(())
    }
}

#[maybe_async_cfg::maybe(
    idents(
        hal(sync = "embedded_hal", async = "embedded_hal_async"),
        CommandInterface,
        OneshotSensor
    ),
    sync(feature = "sync"),
    async(feature = "async")
)]
impl<D: hal::delay::DelayNs, I: embedded_interfaces::commands::CommandInterface> crate::sensor::OneshotSensor
    for SHT40<D, I>
{
    type Error = TransportError<I::BusError>;
    type Measurement = Measurement;

    /// Performs a single measurement with high precision.
    async fn measure(&mut self) -> Result<Self::Measurement, Self::Error> {
        self.measure_high_precision().await
    }
}
