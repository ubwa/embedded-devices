//! ENS16x I2C addresses.

/// The valid I2C addresses for ENS160/ENS161 sensors.
///
/// The ENS16x sensors can be configured to use one of two I2C addresses
/// based on the ADDR pin:
/// - `0x52` (default): ADDR pin low
/// - `0x53` (alternate): ADDR pin high
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ENS16xAddress {
    /// Default address (0x52), ADDR pin low.
    Default = 0x52,
    /// Alternate address (0x53), ADDR pin high.
    Alternate = 0x53,
}

impl Default for ENS16xAddress {
    fn default() -> Self {
        Self::Default
    }
}

impl From<ENS16xAddress> for u8 {
    fn from(address: ENS16xAddress) -> Self {
        address as u8
    }
}
