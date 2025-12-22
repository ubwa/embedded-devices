//! I2C address configuration for the SHT4x sensor family.

/// Default I2C address for SHT40/SHT41
const ADDRESS_A: u8 = 0x44;
/// I2C address for SHT45
const ADDRESS_B: u8 = 0x45;
/// I2C address for SHT40-BD1B
const ADDRESS_C: u8 = 0x46;

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Address {
    /// Default address 0x44 (SHT40, SHT41)
    Default,
    /// Address 0x45 (SHT45)
    AddressB,
    /// Address 0x46 (SHT40-BD1B)
    AddressC,
    /// Custom address not directly supported by the device, but may be useful
    /// when using I2C address translators.
    Custom(u8),
}

impl From<Address> for u8 {
    fn from(address: Address) -> Self {
        match address {
            Address::Default => ADDRESS_A,
            Address::AddressB => ADDRESS_B,
            Address::AddressC => ADDRESS_C,
            Address::Custom(x) => x,
        }
    }
}
