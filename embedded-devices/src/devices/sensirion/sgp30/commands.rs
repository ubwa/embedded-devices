use crate::devices::sensirion::commands::define_sensirion_commands;
use embedded_interfaces::codegen::interface_objects;
use uom::si::{
    f64::{MassConcentration, Ratio},
    mass_concentration::gram_per_cubic_meter,
    ratio::{part_per_billion, part_per_million},
};

interface_objects! {
    /// The serial number of the sensor
    struct SerialNumber(size=9) {
        /// 6-byte serial number (actually 3 words with CRCs)
        word1: u16,
        _: u8,
        word2: u16,
        _: u8,
        word3: u16,
        _: u8,
    }

    /// The feature set version of the sensor
    struct FeatureSet(size=3) {
        /// Product type (should be 0)
        product_type: u8, // MSB
        /// Product version
        product_version: u8, // LSB
        _: u8, // CRC
    }

    /// Self test result
    struct SelfTestResult(size=3) {
        /// Self test result, 0xD400 for success
        result: u16,
        _: u8,
    }

    /// Raw gas sensor signals
    struct RawSignals(size=6) {
        /// H2 signal
        h2_signal: u16,
        _: u8,
        /// Ethanol signal
        ethanol_signal: u16,
        _: u8,
    }

    /// Air quality measurement
    struct AirQuality(size=6) {
        /// CO2 equivalent (ppm)
        raw_co2_eq: u16 = 400 => {
            quantity: Ratio,
            unit: part_per_million,
            from_raw: |x| x as f64,
            into_raw: |x| x as u16,
        },
        _: u8,
        /// Total VOC (ppb)
        raw_tvoc: u16 = 0 => {
            quantity: Ratio,
            unit: part_per_billion,
            from_raw: |x| x as f64,
            into_raw: |x| x as u16,
        },
        _: u8,
    }

    /// Baseline values
    struct Baseline(size=6) {
        /// CO2 equivalent baseline
        co2_eq_baseline: u16,
        _: u8,
        /// TVOC baseline
        tvoc_baseline: u16,
        _: u8,
    }

    /// Absolute humidity for compensation
    struct AbsoluteHumidity(size=2) {
        /// Absolute humidity in g/m^3, 8.8 fixed point
        raw_value: u16 = 0 => {
            quantity: MassConcentration,
            unit: gram_per_cubic_meter,
            from_raw: |x| (x as f64) / 256.0,
            into_raw: |x| (x * 256.0) as u16,
        },
    }
}

define_sensirion_commands! {
    id_len 2;
    marker [
        ("sensirion-sgp30", crate::devices::sensirion::sgp30::SGP30Command),
    ];

    /// Initialize air quality measurement
    send 0x2003 time_ms=10 InitAirQuality();

    /// Measure air quality
    read 0x2008 time_ms=12 MeasureAirQuality() -> AirQuality;

    /// Get baseline
    read 0x2015 time_ms=10 GetBaseline() -> Baseline;

    /// Set baseline
    write 0x201e time_ms=10 SetBaseline(Baseline);

    /// Set absolute humidity for compensation
    write 0x2061 time_ms=10 SetHumidity(AbsoluteHumidity);

    /// Measure test
    read 0x2032 time_ms=220 MeasureTest() -> SelfTestResult;

    /// Get feature set
    read 0x202f time_ms=10 GetFeatureSet() -> FeatureSet;

    /// Measure raw signals
    read 0x2050 time_ms=25 MeasureRawSignals() -> RawSignals;

    /// Get serial number
    read 0x3682 time_ms=1 GetSerialNumber() -> SerialNumber;
}
