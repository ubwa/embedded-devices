use crate::devices::sensirion::commands::define_sensirion_commands;
use embedded_interfaces::codegen::interface_objects;
use uom::si::f64::Ratio;
use uom::si::ratio::percent;

// Re-export shared types and commands from sgp4x
pub use crate::devices::sensirion::sgp4x::commands::{
    CompensationParams, ExecuteConditioning, GetFeatureSet, GetSerialNumber, HeaterOff, SelfTest,
};

interface_objects! {
    /// Raw gas sensor signals (VOC and NOx)
    struct RawSignals(size=6) {
        /// Raw VOC signal (SRAW_VOC), 0-65535 ticks
        raw_voc_signal: u16 = 0,
        _: u8, // CRC byte
        /// Raw NOx signal (SRAW_NOX), 0-65535 ticks.
        /// Will be 0 or u16::MAX for the first ~10 seconds after startup.
        raw_nox_signal: u16 = 0,
        _: u8, // CRC byte
    }

    /// Raw VOC signal only
    struct RawVocSignal(size=3) {
        /// Raw VOC signal (SRAW_VOC), 0-65535 ticks
        raw_voc_signal: u16 = 0,
        _: u8, // CRC byte
    }

    /// Compensation parameters for conditioning (temperature only needed initially)
    struct ConditioningParams(size=2) {
        /// Default relative humidity for conditioning (50%RH encoded)
        raw_relative_humidity: u16 = 0x8000 => {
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
        ("sensirion-sgp41", crate::devices::sensirion::sgp41::SGP41Command),
    ];

    /// Execute conditioning to prepare the sensor for NOx measurements.
    /// Only VOC raw signal is returned during conditioning; NOx needs ~10s to warm up.
    write_read 0x2612 time_ms=50 ExecuteConditioningWithVoc(ConditioningParams) -> RawVocSignal;

    /// Measure raw VOC and NOx signals with temperature and humidity compensation.
    /// NOx readings will be invalid for the first ~10s after conditioning.
    write_read 0x2619 time_ms=50 MeasureRawSignals(CompensationParams) -> RawSignals;
}
