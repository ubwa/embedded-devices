use crate::devices::sensirion::commands::define_sensirion_commands;
use embedded_interfaces::codegen::interface_objects;
use uom::si::{
    f64::{Ratio, ThermodynamicTemperature},
    ratio::{part_per_billion, percent},
    thermodynamic_temperature::degree_celsius,
};

// Re-export shared types and commands from sgp4x
pub use crate::devices::sensirion::sgp4x::commands::{
    CompensationParams, ExecuteConditioning, GetFeatureSet, GetSerialNumber, HeaterOff, SelfTest,
};

interface_objects! {
    /// Raw gas sensor signal (VOC only)
    struct RawSignal(size=3) {
        /// Raw gas sensor signal
        raw_signal: u16 = 0,
        _: u8, // CRC byte
    }

    /// Processed VOC index reading
    struct VocIndex(size=3) {
        /// VOC index value (0-500)
        voc_index: u16 = 0,
        _: u8, // CRC byte
    }

    /// Temperature and humidity compensation parameters with absolute humidity
    struct CompensationParamsWithAbsHumidity(size=6) {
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
        /// Absolute humidity in g/m³
        raw_absolute_humidity: u16 = 0 => {
            quantity: Ratio,
            unit: part_per_billion,
            from_raw: |x| x as f64 * 1e6, // Convert to approximate scale
            into_raw: |x| (x / 1e6) as u16,
        },
    }
}

define_sensirion_commands! {
    id_len 2;
    marker [
        ("sensirion-sgp40", crate::devices::sensirion::sgp40::SGP40Command),
    ];

    /// Read the raw gas sensor signal
    write_read 0x260f time_ms=25 MeasureRawSignal(CompensationParams) -> RawSignal;

    /// Read the processed VOC index value
    write_read 0x2608 time_ms=25 MeasureIndex(CompensationParams) -> VocIndex;

    /// Read the processed VOC index value with absolute humidity compensation
    write_read 0x2619 time_ms=25 MeasureIndexWithAbsHumidity(CompensationParamsWithAbsHumidity) -> VocIndex;
}
