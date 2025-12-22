pub mod commands;

#[cfg(any(
    feature = "sensirion-scd40",
    feature = "sensirion-scd41",
    feature = "sensirion-scd43",
))]
pub mod scd4x;

#[cfg(feature = "sensirion-scd40")]
pub mod scd40;
#[cfg(feature = "sensirion-scd41")]
pub mod scd41;
#[cfg(feature = "sensirion-scd43")]
pub mod scd43;

#[cfg(any(
    feature = "sensirion-sen50",
    feature = "sensirion-sen54",
    feature = "sensirion-sen55"
))]
pub mod sen5x;

#[cfg(feature = "sensirion-sen50")]
pub mod sen50;
#[cfg(feature = "sensirion-sen54")]
pub mod sen54;
#[cfg(feature = "sensirion-sen55")]
pub mod sen55;

#[cfg(any(
    feature = "sensirion-sen63c",
    feature = "sensirion-sen65",
    feature = "sensirion-sen66",
    feature = "sensirion-sen68"
))]
pub mod sen6x;

#[cfg(feature = "sensirion-sen60")]
pub mod sen60;
#[cfg(feature = "sensirion-sen63c")]
pub mod sen63c;
#[cfg(feature = "sensirion-sen65")]
pub mod sen65;
#[cfg(feature = "sensirion-sen66")]
pub mod sen66;
#[cfg(feature = "sensirion-sen68")]
pub mod sen68;

#[cfg(feature = "sensirion-sgp30")]
pub mod sgp30;

#[cfg(any(feature = "sensirion-sgp40", feature = "sensirion-sgp41"))]
pub mod sgp4x;

#[cfg(feature = "sensirion-sgp40")]
pub mod sgp40;

#[cfg(feature = "sensirion-sgp41")]
pub mod sgp41;

#[cfg(any(
    feature = "sensirion-sht40",
    feature = "sensirion-sht41",
    feature = "sensirion-sht45"
))]
pub mod sht4x;

#[cfg(feature = "sensirion-sht40")]
pub mod sht40;
#[cfg(feature = "sensirion-sht41")]
pub mod sht41;
#[cfg(feature = "sensirion-sht45")]
pub mod sht45;
