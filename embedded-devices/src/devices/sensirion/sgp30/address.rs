/// I2C address options for the SGP30 sensor
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Address {
    /// Default I2C address for SGP30 (0x58)
    Default,
}

impl From<Address> for u8 {
    fn from(address: Address) -> u8 {
        match address {
            Address::Default => 0x58,
        }
    }
}
