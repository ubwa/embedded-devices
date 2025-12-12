use crate::devices::sensirion::commands::define_sensirion_commands;
use embedded_interfaces::codegen::interface_objects;
use uom::si::{
    f64::{MassConcentration, Ratio, ThermodynamicTemperature},
    mass_concentration::microgram_per_cubic_meter,
    ratio::percent,
    thermodynamic_temperature::degree_celsius,
};

pub use crate::devices::sensirion::sen5x::commands::{
    DeviceReset, GetAutoCleaningInterval, GetDataReady, GetFirmwareVersion, GetNOxAlgorithmTuningParameters,
    GetProductName, GetSerialNumber, GetTemperatureOffsetParameters, GetVOCAlgorithmState,
    GetVOCAlgorithmTuningParameters, GetWarmStartParameter, ReadAndClearDeviceStatus, ReadDeviceStatus,
    ReadMeasuredValuesMassConcentrationOnly, ReadNumberConcentrationValues, SetAmbientPressure,
    SetAutoCleaningInterval, SetNOxAlgorithmTuningParameters, SetTemperatureOffsetParameters, SetVOCAlgorithmState,
    SetVOCAlgorithmTuningParameters, SetWarmStartParameter, StartContinuousMeasurement,
    StartContinuousMeasurementWithoutPM, StartFanCleaning, StopMeasurement,
};

interface_objects! {
    struct MeasuredValues(size=16) {
        /// PM1 mass concentration, LSB = 0.1 µg/m³
        raw_mass_concentration_pm1: u16 = u16::MAX => {
            quantity: MassConcentration,
            unit: microgram_per_cubic_meter,
            lsb: 1f64 / 10f64,
        },
        /// PM2.5 mass concentration, LSB = 0.1 µg/m³
        raw_mass_concentration_pm2_5: u16 = u16::MAX => {
            quantity: MassConcentration,
            unit: microgram_per_cubic_meter,
            lsb: 1f64 / 10f64,
        },
        /// PM4 mass concentration, LSB = 0.1 µg/m³
        raw_mass_concentration_pm4: u16 = u16::MAX => {
            quantity: MassConcentration,
            unit: microgram_per_cubic_meter,
            lsb: 1f64 / 10f64,
        },
        /// PM10 mass concentration, LSB = 0.1 µg/m³
        raw_mass_concentration_pm10: u16 = u16::MAX => {
            quantity: MassConcentration,
            unit: microgram_per_cubic_meter,
            lsb: 1f64 / 10f64,
        },
        /// Ambient relative humidity, LSB = 0.01%
        raw_relative_humidity: i16 = i16::MAX => {
            quantity: Ratio,
            unit: percent,
            lsb: 1f64 / 100f64,
        },
        /// Ambient temperature, LSB = 1/200 °C
        raw_temperature: i16 = i16::MAX => {
            quantity: ThermodynamicTemperature,
            unit: degree_celsius,
            lsb: 1f64 / 200f64,
        },
        /// VOC index, LSB = 0.1
        raw_voc_index: i16 = i16::MAX => {
            quantity: Ratio,
            unit: percent,
            lsb: 1f64 / 10f64,
        },
        /// NOx index, LSB = 0.1
        /// Will be i16::MAX for the first 10-11 seconds after startup or reset.
        raw_nox_index: i16 = i16::MAX => {
            quantity: Ratio,
            unit: percent,
            lsb: 1f64 / 10f64,
        },
    }

    struct MeasuredRawValues(size=8) {
        /// Raw relative humidity, LSB = 0.01%
        raw_relative_humidity: i16 = i16::MAX => {
            quantity: Ratio,
            unit: percent,
            lsb: 1f64 / 100f64,
        },
        /// Raw temperature, LSB = 1/200 °C
        raw_temperature: i16 = i16::MAX => {
            quantity: ThermodynamicTemperature,
            unit: degree_celsius,
            lsb: 1f64 / 200f64,
        },
        /// VOC ticks, LSB = 1
        voc_ticks: u16 = u16::MAX,
        /// NOx ticks, LSB = 1
        /// Will be u16::MAX for the first 10-11 seconds after startup or reset.
        nox_ticks: u16 = u16::MAX,
    }
}

define_sensirion_commands! {
    id_len 2;
    marker [
        ("sensirion-sen55", crate::devices::sensirion::sen55::SEN55Command),
    ];

    /// Returns the measured values. The command [`GetDataReady`] can be used to check if new data is
    /// available since the last read operation. If no new data is available, the previous values will
    /// be returned. If no data is available at all (e.g. measurement not running for at least one
    /// second), all values will be at their upper limit (0xFFFF for u16, 0x7FFF for i16).
    ///
    /// May be executed during measurement.
    read 0x03C4 time_ms=20 ReadMeasuredValues() -> MeasuredValues;

    /// Returns the measured raw values. The command [`GetDataReady`] can be used to check if new data
    /// is available since the last read operation. If no new data is available, the previous values
    /// will be returned. If no data is available at all (e.g. measurement not running for at least one
    /// second), all values will be at their upper limit (0xFFFF for u16, 0x7FFF for i16).
    ///
    /// May be executed during measurement.
    read 0x03D2 time_ms=20 ReadMeasuredRawValues() -> MeasuredRawValues;
}
