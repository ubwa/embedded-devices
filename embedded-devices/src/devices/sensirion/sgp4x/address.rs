/// I2C address options for SGP4x family sensors (SGP40, SGP41)
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Address {
    /// Default I2C address for SGP4x sensors (0x59)
    Default,
}

impl From<Address> for u8 {
    fn from(address: Address) -> u8 {
        match address {
            Address::Default => 0x59,
        }
    }
}
