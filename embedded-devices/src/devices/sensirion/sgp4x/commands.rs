use crate::devices::sensirion::commands::define_sensirion_commands;
use embedded_interfaces::codegen::interface_objects;
use uom::si::{
    f64::{Ratio, ThermodynamicTemperature},
    ratio::percent,
    thermodynamic_temperature::degree_celsius,
};

interface_objects! {
    /// The serial number of the sensor
    struct SerialNumber(size=6) {
        /// 6-byte serial number
        serial_number: [u8; 6],
    }

    /// The feature set version of the sensor
    struct FeatureSet(size=3) {
        /// Feature set version number
        feature_set_version: u8,
        /// Product type (0x00 for SGP40, 0x01 for SGP41)
        product_type: u8,
        /// Product version
        product_version: u8,
    }

    /// Self test result
    struct SelfTestResult(size=1) {
        /// Self test result, 0x00 for success
        result: u8,
    }

    /// Temperature and humidity compensation parameters
    struct CompensationParams(size=4) {
        /// Temperature for compensation, T(°C) = -45 + 175 / (2^16 - 1) * value
        raw_temperature: u16 = 0 => {
            quantity: ThermodynamicTemperature,
            unit: degree_celsius,
            from_raw: |x| -45.0 + (175.0 * x as f64) / ((1 << 16) - 1) as f64,
            into_raw: |x| (((x + 45.0) * ((1 << 16) - 1) as f64) / 175.0) as u16,
        },
        /// Relative humidity for compensation, RH(%) = 100 / (2^16 - 1) * value
        raw_relative_humidity: u16 = 0 => {
            quantity: Ratio,
            unit: percent,
            from_raw: |x| (100.0 * x as f64) / ((1 << 16) - 1) as f64,
            into_raw: |x| ((x * ((1 << 16) - 1) as f64) / 100.0) as u16,
        },
    }
}

define_sensirion_commands! {
    id_len 2;
    marker [
        ("sensirion-sgp40", crate::devices::sensirion::sgp40::SGP40Command),
        ("sensirion-sgp41", crate::devices::sensirion::sgp41::SGP41Command),
    ];

    /// Execute a self-test to check if the sensor is functional
    read 0x280e time_ms=320 SelfTest() -> SelfTestResult;

    /// Turn off the heater to reduce power consumption
    send 0x3615 time_ms=1 HeaterOff();

    /// Execute conditioning to prepare the sensor for measurements
    write 0x2612 time_ms=50 ExecuteConditioning(CompensationParams);

    /// Read the serial number of the sensor
    read 0x3682 time_ms=1 GetSerialNumber() -> SerialNumber;

    /// Read the feature set version of the sensor
    read 0x202f time_ms=1 GetFeatureSet() -> FeatureSet;
}
