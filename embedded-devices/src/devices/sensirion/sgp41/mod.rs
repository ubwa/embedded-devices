//! The SGP41 is a digital gas sensor for indoor air quality applications from Sensirion.
//! It measures both VOC (Volatile Organic Compounds) and NOx (Nitrogen Oxides) signals
//! and requires temperature and humidity compensation for accurate readings.
//!
//! The SGP41 features a digital I2C interface, low power consumption, and is designed for
//! easy integration into various air quality monitoring applications. The sensor outputs
//! raw signals that can be processed by Sensirion's gas index algorithm.
//!
//! ## Usage (sync)
//!
//! ```rust
//! # #[cfg(feature = "sync")] mod test {
//! # fn test<I, D>(mut i2c: I, delay: D) -> Result<(), embedded_devices::devices::sensirion::sgp41::InitError<I::Error>>
//! # where
//! #   I: embedded_hal::i2c::I2c + embedded_hal::i2c::ErrorType,
//! #   D: embedded_hal::delay::DelayNs
//! # {
//! use embedded_devices::devices::sensirion::sgp41::{SGP41Sync, address::Address};
//!
//! // Create and initialize the device
//! let mut sgp41 = SGP41Sync::new_i2c(delay, i2c, Address::Default);
//! sgp41.init()?;
//!
//! // Read measurements (requires temperature and humidity compensation)
//! let temperature = 25.0; // °C
//! let humidity = 50.0;   // %RH
//! let measurement = sgp41.measure_with_compensation(temperature, humidity)?;
//! println!("VOC index: {:?}, NOx index: {:?}", measurement.voc_index, measurement.nox_index);
//! # Ok(())
//! # }
//! # }
//! ```
//!
//! ## NOx Warmup
//!
//! The NOx sensor requires approximately 10 seconds to warm up after initialization.
//! During this period, `nox_index` will be `None`. The VOC sensor is ready immediately.

use self::commands::{
    CompensationParams, ExecuteConditioningWithVoc, GetFeatureSet, HeaterOff, MeasureRawSignals,
    SelfTest,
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

/// Measurement data for SGP41
#[derive(Debug, embedded_devices_derive::Measurement)]
pub struct Measurement {
    /// VOC index value (0-500, where lower is better air quality)
    #[measurement(VocIndex)]
    pub voc_index: Ratio,
    /// NOx index value (0-500, where lower is better air quality).
    /// Will be `None` for the first ~10 seconds after initialization while the NOx sensor warms up.
    #[measurement(NoxIndex)]
    pub nox_index: Option<Ratio>,
}

/// The SGP41 is a digital gas sensor for indoor air quality applications from Sensirion.
/// It measures both VOC and NOx signals and requires temperature and humidity compensation.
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
pub struct SGP41<D: hal::delay::DelayNs, I: embedded_interfaces::commands::CommandInterface> {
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
impl<D, I> SGP41<D, embedded_interfaces::i2c::I2cDevice<I, hal::i2c::SevenBitAddress>>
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

pub trait SGP41Command {}

#[forward_command_fns]
#[sensor(VocIndex, NoxIndex)]
#[maybe_async_cfg::maybe(
    idents(
        hal(sync = "embedded_hal", async = "embedded_hal_async"),
        CommandInterface,
        ResettableDevice
    ),
    sync(feature = "sync"),
    async(feature = "async")
)]
impl<D: hal::delay::DelayNs, I: embedded_interfaces::commands::CommandInterface> SGP41<D, I> {
    /// Initializes the sensor by performing a self-test and conditioning.
    ///
    /// After initialization, the VOC sensor is ready immediately, but the NOx sensor
    /// requires approximately 10 seconds to warm up. During warmup, NOx readings will
    /// return `None`.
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
        // Validate that this is indeed an SGP41
        // SGP41 should have product type 0x00 (different from SGP40's 0x01)
        if feature_set.read_product_type() != 0x00 {
            return Err(InitError::InvalidFeatureSet {
                version: feature_set.read_feature_set_version(),
                product_type: feature_set.read_product_type(),
                product_version: feature_set.read_product_version(),
            });
        }

        // Execute conditioning to prepare the sensor
        // Uses default 50%RH for initial conditioning
        let default_conditioning = commands::ConditioningParams::default();
        self.execute::<ExecuteConditioningWithVoc>(default_conditioning).await?;

        Ok(())
    }

    /// Read raw VOC and NOx signals with temperature and humidity compensation.
    ///
    /// Returns the raw signal values (0-65535 ticks) for both sensors.
    /// NOx readings will be 0 or invalid for the first ~10s after initialization.
    pub async fn read_raw_signals(
        &mut self,
        temperature: f64,
        humidity: f64,
    ) -> Result<(u16, u16), TransportError<I::BusError>> {
        use uom::si::{ratio::percent, thermodynamic_temperature::degree_celsius};

        let temp = uom::si::f64::ThermodynamicTemperature::new::<degree_celsius>(temperature);
        let rh = Ratio::new::<percent>(humidity);

        let compensation = CompensationParams::default()
            .with_temperature(temp)
            .with_relative_humidity(rh);

        let result = self.execute::<MeasureRawSignals>(compensation).await?;
        Ok((result.read_raw_voc_signal(), result.read_raw_nox_signal()))
    }

    /// Get measurement with temperature and humidity compensation.
    ///
    /// The VOC and NOx values are raw signal values that should be processed
    /// by Sensirion's gas index algorithm for meaningful index values.
    /// NOx readings will be `None` for the first ~10 seconds after initialization.
    pub async fn measure_with_compensation(
        &mut self,
        temperature: f64,
        humidity: f64,
    ) -> Result<Measurement, TransportError<I::BusError>> {
        use uom::si::ratio::ratio;

        let (voc_raw, nox_raw) = self.read_raw_signals(temperature, humidity).await?;

        // VOC index is always valid
        let voc_index = Ratio::new::<ratio>(voc_raw as f64);

        // NOx index is None during warmup (indicated by 0 or max value)
        let nox_index = if nox_raw == 0 || nox_raw == u16::MAX {
            None
        } else {
            Some(Ratio::new::<ratio>(nox_raw as f64))
        };

        Ok(Measurement { voc_index, nox_index })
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
    for SGP41<D, I>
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
    for SGP41<D, I>
{
    type Error = TransportError<I::BusError>;
    type Measurement = Measurement;

    /// SGP41 doesn't have continuous measurement mode, but we can simulate it
    /// by taking periodic measurements.
    async fn start_measuring(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    /// Stop measuring (turn off heater to save power)
    async fn stop_measuring(&mut self) -> Result<(), Self::Error> {
        self.turn_off_heater().await
    }

    /// Expected amount of time between measurements in microseconds.
    /// SGP41 measurements take about 50ms plus processing time.
    async fn measurement_interval_us(&mut self) -> Result<u32, Self::Error> {
        Ok(1_000_000) // 1s recommended interval
    }

    /// Returns the most recent measurement.
    /// Note: This requires external temperature and humidity compensation,
    /// so this method returns None as it cannot be implemented without parameters.
    async fn current_measurement(&mut self) -> Result<Option<Self::Measurement>, Self::Error> {
        Ok(None)
    }

    /// SGP41 doesn't have a data ready flag, so this always returns false
    async fn is_measurement_ready(&mut self) -> Result<bool, Self::Error> {
        Ok(false)
    }

    /// Wait indefinitely and get next measurement.
    /// Note: This method uses default compensation values (25°C, 50%RH).
    async fn next_measurement(&mut self) -> Result<Self::Measurement, Self::Error> {
        self.measure_with_compensation(25.0, 50.0).await
    }
}
