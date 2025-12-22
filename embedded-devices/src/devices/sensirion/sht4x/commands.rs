use crate::devices::sensirion::commands::define_sensirion_commands;
use embedded_interfaces::codegen::interface_objects;
use uom::si::{
    f64::{Ratio, ThermodynamicTemperature},
    ratio::percent,
    thermodynamic_temperature::degree_celsius,
};

interface_objects! {
    struct RawMeasurement(size=4) {
        /// Ambient temperature, T(°C) = -45 + 175 * value / (2^16 - 1)
        raw_temperature: u16 = 0 => {
            quantity: ThermodynamicTemperature,
            unit: degree_celsius,
            from_raw: |x| -45.0 + (175.0 * x as f64) / ((1 << 16) - 1) as f64,
            into_raw: |x| (((x + 45.0) * ((1 << 16) - 1) as f64) / 175.0) as u16,
        },
        /// Ambient relative humidity, RH(%) = -6 + 125 * value / (2^16 - 1)
        /// Note: Values below 0% and above 100% are physically impossible but may occur due to sensor tolerance
        raw_relative_humidity: u16 = 0 => {
            quantity: Ratio,
            unit: percent,
            from_raw: |x| -6.0 + (125.0 * x as f64) / ((1 << 16) - 1) as f64,
            into_raw: |x| (((x + 6.0) * ((1 << 16) - 1) as f64) / 125.0) as u16,
        },
    }

    struct SerialNumber(size=4) {
        /// 4-byte serial number (two 16-bit words)
        serial_number: [u8; 4],
    }
}

define_sensirion_commands! {
    id_len 1;
    marker [
        ("sensirion-sht40", crate::devices::sensirion::sht40::SHT40Command),
        ("sensirion-sht41", crate::devices::sensirion::sht41::SHT41Command),
        ("sensirion-sht45", crate::devices::sensirion::sht45::SHT45Command),
    ];

    /// Measure temperature and humidity with high repeatability (high precision).
    /// Measurement duration is typically 8.3ms.
    read 0xFD time_ms=10 MeasureHighPrecision() -> RawMeasurement;

    /// Measure temperature and humidity with medium repeatability (medium precision).
    /// Measurement duration is typically 4.5ms.
    read 0xF6 time_ms=5 MeasureMediumPrecision() -> RawMeasurement;

    /// Measure temperature and humidity with low repeatability (low precision).
    /// Measurement duration is typically 1.7ms.
    read 0xE0 time_ms=2 MeasureLowPrecision() -> RawMeasurement;

    /// Read the unique serial number of the sensor.
    read 0x89 time_ms=1 ReadSerialNumber() -> SerialNumber;

    /// Perform a soft reset of the sensor.
    /// After the reset, the sensor will be in idle state and ready to receive commands.
    send 0x94 time_ms=1 SoftReset();

    /// Activate heater with 200mW for 1s, then measure with high precision.
    /// This can be used to verify the proper functionality of the heater and
    /// to accelerate sensor re-conditioning after storage at high humidity.
    read 0x39 time_ms=1100 ActivateHeater200mW1s() -> RawMeasurement;

    /// Activate heater with 200mW for 0.1s, then measure with high precision.
    read 0x32 time_ms=110 ActivateHeater200mW100ms() -> RawMeasurement;

    /// Activate heater with 110mW for 1s, then measure with high precision.
    read 0x2F time_ms=1100 ActivateHeater110mW1s() -> RawMeasurement;

    /// Activate heater with 110mW for 0.1s, then measure with high precision.
    read 0x24 time_ms=110 ActivateHeater110mW100ms() -> RawMeasurement;

    /// Activate heater with 20mW for 1s, then measure with high precision.
    read 0x1E time_ms=1100 ActivateHeater20mW1s() -> RawMeasurement;

    /// Activate heater with 20mW for 0.1s, then measure with high precision.
    read 0x15 time_ms=110 ActivateHeater20mW100ms() -> RawMeasurement;
}
