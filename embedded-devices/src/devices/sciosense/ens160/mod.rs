//! ScioSense ENS160 digital metal-oxide multi-gas sensor.
//!
//! The ENS160 is a digital multi-gas sensor solution for indoor air quality monitoring.
//! It uses metal-oxide (MOX) technology to detect a broad range of volatile organic
//! compounds (VOCs) including ethanol, toluene, hydrogen and oxidizing gases.
//!
//! The sensor provides:
//! - Equivalent CO2 (eCO2) concentration in ppm (400-65000)
//! - Total VOC (TVOC) concentration in ppb (0-65000)
//! - Air Quality Index (AQI-UBA) on a 1-5 scale
//!
//! ## Warmup Period
//!
//! The ENS160 requires a warmup period after power-on:
//! - **Initial warmup**: ~3 minutes for stable readings
//! - **Full conditioning**: ~1 hour for optimal accuracy
//!
//! During warmup, the `DeviceStatus` register's `validity` field indicates the current state.
//! Readings taken during warmup may be less accurate.
//!
//! ## Operating Modes
//!
//! The sensor supports multiple operating modes:
//! - **Standard**: 1 second measurement rate (default for most applications)
//! - **Low Power**: 30 second measurement rate (for battery-powered devices)
//! - **Idle**: Low power mode, no measurements
//! - **Deep Sleep**: Lowest power mode
//!
//! ## Usage (sync)
//!
//! ```
//! # #[cfg(feature = "sync")] mod test {
//! # fn test<I, D>(mut i2c: I, delay: D) -> Result<(), embedded_devices::devices::sciosense::ens16x::InitError<I::Error>>
//! # where
//! #   I: embedded_hal::i2c::I2c + embedded_hal::i2c::ErrorType,
//! #   D: embedded_hal::delay::DelayNs
//! # {
//! use embedded_devices::devices::sciosense::ens160::{ENS160Sync, address::ENS16xAddress};
//! use embedded_devices::devices::sciosense::ens16x::registers::OperatingMode;
//! use embedded_devices::sensor::ContinuousSensorSync;
//!
//! // Create and initialize the device
//! let mut ens160 = ENS160Sync::new_i2c(delay, i2c, ENS16xAddress::Default);
//! ens160.init()?;
//!
//! // Set operating mode (Standard = 1s, LowPower = 30s)
//! ens160.set_operating_mode(OperatingMode::Standard)?;
//!
//! // Wait for sensor warmup (~3 minutes) and then start measuring
//! ens160.start_measuring()?;
//!
//! // Read a measurement
//! if let Some(measurement) = ens160.current_measurement()? {
//!     println!("eCO2: {:?} ppm, TVOC: {:?} ppb, AQI: {:?}",
//!         measurement.eco2_concentration,
//!         measurement.tvoc_concentration,
//!         measurement.air_quality_index);
//! }
//! # Ok(())
//! # }
//! # }
//! ```
//!
//! ## Usage (async)
//!
//! ```
//! # #[cfg(feature = "async")] mod test {
//! # async fn test<I, D>(mut i2c: I, delay: D) -> Result<(), embedded_devices::devices::sciosense::ens16x::InitError<I::Error>>
//! # where
//! #   I: embedded_hal_async::i2c::I2c + embedded_hal_async::i2c::ErrorType,
//! #   D: embedded_hal_async::delay::DelayNs
//! # {
//! use embedded_devices::devices::sciosense::ens160::{ENS160Async, address::ENS16xAddress};
//! use embedded_devices::devices::sciosense::ens16x::registers::OperatingMode;
//! use embedded_devices::sensor::ContinuousSensorAsync;
//!
//! // Create and initialize the device
//! let mut ens160 = ENS160Async::new_i2c(delay, i2c, ENS16xAddress::Default);
//! ens160.init().await?;
//!
//! // Set operating mode (Standard = 1s, LowPower = 30s)
//! ens160.set_operating_mode(OperatingMode::Standard).await?;
//!
//! // Wait for sensor warmup (~3 minutes) and then start measuring
//! ens160.start_measuring().await?;
//!
//! // Read a measurement
//! if let Some(measurement) = ens160.current_measurement().await? {
//!     println!("eCO2: {:?} ppm, TVOC: {:?} ppb, AQI: {:?}",
//!         measurement.eco2_concentration,
//!         measurement.tvoc_concentration,
//!         measurement.air_quality_index);
//! }
//! # Ok(())
//! # }
//! # }
//! ```

use super::ens16x::registers::ENS160_PART_ID;

pub mod address {
    //! ENS160 I2C address.
    pub use super::super::ens16x::ENS16xAddress;
}

/// ENS160 sensor type (sync variant).
///
/// The ENS160 is a digital metal-oxide multi-gas sensor for indoor air quality monitoring.
/// It provides eCO2, TVOC, and AQI readings.
#[cfg(feature = "sync")]
pub type ENS160Sync<D, I> = super::ens16x::ENS16xCommonSync<D, I, { ENS160_PART_ID }>;

/// ENS160 sensor type (async variant).
///
/// The ENS160 is a digital metal-oxide multi-gas sensor for indoor air quality monitoring.
/// It provides eCO2, TVOC, and AQI readings.
#[cfg(feature = "async")]
pub type ENS160Async<D, I> = super::ens16x::ENS16xCommonAsync<D, I, { ENS160_PART_ID }>;
