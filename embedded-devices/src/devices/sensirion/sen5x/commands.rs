use crate::devices::sensirion::commands::define_sensirion_commands;
use embedded_interfaces::codegen::interface_objects;
use uom::si::{
    f64::{MassConcentration, Pressure, ThermodynamicTemperature, Time, VolumetricNumberDensity},
    mass_concentration::microgram_per_cubic_meter,
    pressure::hectopascal,
    thermodynamic_temperature::degree_celsius,
    time::second,
    volumetric_number_density::per_cubic_centimeter,
};

interface_objects! {
    /// Whether data is ready to be read out
    enum DataReadyStatus: u8{1} {
        0 NotReady,
        1 Ready,
    }

    struct DataReady(size=2) {
        _: u16{15},
        /// When no measurement is running, [`DataReadyStatus::NotReady`] will be returned.
        data_ready: DataReadyStatus = DataReadyStatus::NotReady,
    }

    struct MeasuredValuesMassConcentrationOnly(size=8) {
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
    }

    struct NumberConcentrationValues(size=10) {
        /// PM0.5 volumetric number density, LSB = 0.1 particles/cm³
        raw_number_concentration_pm0_5: u16 = u16::MAX => {
            quantity: VolumetricNumberDensity,
            unit: per_cubic_centimeter,
            lsb: 1f64 / 10f64,
        },
        /// PM1 volumetric number density, LSB = 0.1 particles/cm³
        raw_number_concentration_pm1: u16 = u16::MAX => {
            quantity: VolumetricNumberDensity,
            unit: per_cubic_centimeter,
            lsb: 1f64 / 10f64,
        },
        /// PM2.5 volumetric number density, LSB = 0.1 particles/cm³
        raw_number_concentration_pm2_5: u16 = u16::MAX => {
            quantity: VolumetricNumberDensity,
            unit: per_cubic_centimeter,
            lsb: 1f64 / 10f64,
        },
        /// PM4 volumetric number density, LSB = 0.1 particles/cm³
        raw_number_concentration_pm4: u16 = u16::MAX => {
            quantity: VolumetricNumberDensity,
            unit: per_cubic_centimeter,
            lsb: 1f64 / 10f64,
        },
        /// PM10 volumetric number density, LSB = 0.1 particles/cm³
        raw_number_concentration_pm10: u16 = u16::MAX => {
            quantity: VolumetricNumberDensity,
            unit: per_cubic_centimeter,
            lsb: 1f64 / 10f64,
        },
    }

    struct TemperatureOffsetParameters(size=6) {
        /// Temperature offset, LSB = 1/200 °C
        raw_offset: i16 = 0 => {
            quantity: ThermodynamicTemperature,
            unit: degree_celsius,
            lsb: 1f64 / 200f64,
        },
        /// Normalized temperature offset slope factor, LSB = 1/10000
        slope: i16 = 0,
        /// The time constant determines how fast the new slope and offset will be applied. After the
        /// specified value in seconds, 63% of the new slope and offset are applied. A time constant of
        /// zero means the new values will be applied immediately (within the next measure interval of
        /// 1 second). LSB = 1 second.
        raw_time_constant: u16 = 0 => {
            quantity: Time,
            unit: second,
            lsb: 1f64 / 1f64,
        },
    }

    struct WarmStartParameter(size=2) {
        /// Warm start parameter. Allowed values are 0x0000 (cold start) or 0x8000 (warm start).
        warm_start: u16 = 0,
    }

    struct ProductName(size=32) {
        /// Null-terminated ASCII string containing the product name.
        name: [u8; 32],
    }

    struct SerialNumber(size=32) {
        /// Null-terminated ASCII string containing the serial number.
        serial_number: [u8; 32],
    }

    struct FirmwareVersion(size=1) {
        /// Firmware version.
        version: u8,
    }

    struct VOCAlgorithmTuningParameters(size=12) {
        /// VOC index representing typical (average) conditions. Allowed values are in range 1-250.
        /// The default value is 100.
        index_offset: i16 = 100,
        /// Time constant to estimate the VOC algorithm offset from the history in hours. Past events
        /// will be forgotten after about twice the learning time. Allowed values are in range 1-1000.
        /// The default value is 12 hours.
        learning_time_offset_hours: i16 = 12,
        /// Time constant to estimate the VOC algorithm gain from the history in hours. Past events
        /// will be forgotten after about twice the learning time. Allowed values are in range 1-1000.
        /// The default value is 12 hours.
        learning_time_gain_hours: i16 = 12,
        /// Maximum duration of gating in minutes (freeze of estimator during high VOC index signal).
        /// Set to zero to disable the gating. Allowed values are in range 0-3000. The default value
        /// is 180 minutes.
        gating_max_duration_minutes: i16 = 180,
        /// Initial estimate for standard deviation. Lower value boosts events during initial learning
        /// period but may result in larger device-to-device variations. Allowed values are in range
        /// 10-5000. The default value is 50.
        std_initial: i16 = 50,
        /// Gain factor to amplify or to attenuate the VOC index output. Allowed values are in range
        /// 1-1000. The default value is 230.
        gain_factor: i16 = 230,
    }

    struct VOCAlgorithmState(size=8) {
        /// The opaque internal state.
        state: [u8; 8],
    }

    struct NOxAlgorithmTuningParameters(size=12) {
        /// NOx index representing typical (average) conditions. Allowed values are in range 1-250.
        /// The default value is 1.
        index_offset: i16 = 1,
        /// Time constant to estimate the NOx algorithm offset from the history in hours. Past events
        /// will be forgotten after about twice the learning time. Allowed values are in range 1-1000.
        /// The default value is 12 hours.
        learning_time_offset_hours: i16 = 12,
        /// The time constant to estimate the NOx algorithm gain from the history has no impact for
        /// NOx. This parameter is still in place for consistency reasons with the VOC tuning
        /// parameters command. This parameter must always be set to 12 hours.
        learning_time_gain_hours: i16 = 12,
        /// Maximum duration of gating in minutes (freeze of estimator during high NOx index signal).
        /// Set to zero to disable the gating. Allowed values are in range 0-3000. The default value
        /// is 720 minutes.
        gating_max_duration_minutes: i16 = 720,
        /// The initial estimate for standard deviation parameter has no impact for NOx. This parameter
        /// is still in place for consistency reasons with the VOC tuning parameters command. This
        /// parameter must always be set to 50.
        std_initial: i16 = 50,
        /// Gain factor to amplify or to attenuate the NOx index output. Allowed values are in range
        /// 1-1000. The default value is 230.
        gain_factor: i16 = 230,
    }

    struct AmbientPressure(size=2) {
        /// Ambient pressure in hPa to be used for pressure compensation. LSB = 1 hPa.
        raw_pressure: u16 = 1013 => {
            quantity: Pressure,
            unit: hectopascal,
            lsb: 1f64 / 1f64,
        },
    }

    struct AutoCleaningInterval(size=4) {
        /// Auto-cleaning interval in seconds. Set to 0 to disable auto-cleaning. Default is 604800
        /// seconds (1 week).
        interval_seconds: u32 = 604800,
    }

    struct DeviceStatus(size=4) {
        _: u8, // reserved high byte
        _: u8{5},
        /// Fan is switched on, but its speed is more than 10% off the target speed for multiple
        /// consecutive measurement intervals. During the first 10 seconds after starting the
        /// measurement, the fan speed is not checked (settling time). Very low or very high ambient
        /// temperature could trigger this warning during startup. If this flag is set constantly, it
        /// might indicate a problem with the power supply or with the fan, and the measured PM values
        /// might be wrong. This flag is automatically cleared as soon as the measured speed is within
        /// 10% of the target speed or when leaving the measure mode.
        ///
        /// Can occur only in measurement mode.
        fan_speed_warning: bool = false,
        _: u8, // reserved
        _: u8{2}, // reserved
        /// Error related to the gas sensor. The VOC index and NOx index might be unknown or wrong if
        /// this flag is set, relative humidity and temperature values might be out of specs due to
        /// compensation algorithms depending on gas sensor state. (SEN54/SEN55 only)
        ///
        /// Can occur only in measurement mode.
        gas_error: bool = false,
        /// Error related to the RH&T sensor. The temperature and humidity values might be unknown or
        /// wrong if this flag is set, and other measured values might be out of specs due compensation
        /// algorithms depending on RH&T sensor values. (SEN54/SEN55 only)
        ///
        /// Can occur only in measurement mode.
        rh_t_error: bool = false,
        _: bool, // reserved
        /// Fan is switched on, but 0 RPM is measured for multiple consecutive measurement intervals.
        /// This can occur if the fan is mechanically blocked or broken. Note that the measured values
        /// are most likely wrong if this error is reported.
        ///
        /// Can occur only in measurement mode.
        fan_error: bool = false,
        /// Laser failure. Note that the measured values are most likely wrong if this error is
        /// reported.
        ///
        /// Can occur only in measurement mode.
        laser_error: bool = false,
        _: u8{3}, // reserved
    }
}

define_sensirion_commands! {
    id_len 2;
    marker [
        ("sensirion-sen50", crate::devices::sensirion::sen50::SEN50Command),
        ("sensirion-sen54", crate::devices::sensirion::sen54::SEN54Command),
        ("sensirion-sen55", crate::devices::sensirion::sen55::SEN55Command),
    ];

    /// Starts a continuous measurement. After starting the measurement, it takes some time (~1s)
    /// until the first measurement results are available. You could poll with the command
    /// [`GetDataReady`] to check when the results are ready to be read.
    ///
    /// Cannot be executed during measurement.
    send 0x0021 time_ms=50 StartContinuousMeasurement();

    /// Starts a continuous measurement without PM measurements (RHT/Gas only mode). This mode
    /// allows the user to run gas and RH/T measurements only. During this mode, no particulate
    /// matter measurement will be performed. Only SEN54 and SEN55 support this command.
    ///
    /// Cannot be executed during measurement.
    send 0x0037 time_ms=50 StartContinuousMeasurementWithoutPM();

    /// Stops the measurement and returns to idle mode.
    ///
    /// May be executed during measurement.
    send 0x0104 time_ms=200 StopMeasurement();

    /// This command can be used to check if new measurement results are ready to read. The data ready
    /// flag is automatically reset after reading the measurement values.
    ///
    /// May be executed during measurement.
    read 0x0202 time_ms=20 GetDataReady() -> DataReady;

    /// Returns the measured mass concentration values. The command [`GetDataReady`] can be used to
    /// check if new data is available since the last read operation. If no new data is available, the
    /// previous values will be returned. If no data is available at all (e.g. measurement not running
    /// for at least one second), all values will be at their upper limit (0xFFFF for u16).
    ///
    /// May be executed during measurement.
    read 0x0300 time_ms=20 ReadMeasuredValuesMassConcentrationOnly() -> MeasuredValuesMassConcentrationOnly;

    /// Returns the measured number concentration values. The command [`GetDataReady`] can be used to
    /// check if new data is available since the last read operation. If no new data is available, the
    /// previous values will be returned. If no data is available at all (e.g. measurement not running
    /// for at least one second), all values will be at their upper limit (0xFFFF for u16).
    ///
    /// May be executed during measurement.
    read 0x0316 time_ms=20 ReadNumberConcentrationValues() -> NumberConcentrationValues;

    /// This command allows to compensate temperature effects of the design-in at customer side by
    /// applying custom temperature offsets to the ambient temperature. The compensated ambient
    /// temperature is calculated as follows:
    ///
    /// ```text
    /// T_Ambient_Compensated = T_Ambient + (slope * T_Ambient) + offset
    /// ```
    ///
    /// Where slope and offset are the values set with this command, smoothed with the specified time
    /// constant.
    ///
    /// Note: This configuration is volatile, i.e. the parameters will be reverted to their default
    /// value of zero after a device reset.
    ///
    /// Cannot be executed during measurement.
    write 0x60B2 time_ms=20 SetTemperatureOffsetParameters(TemperatureOffsetParameters);

    /// Gets the temperature offset parameters currently configured.
    ///
    /// Cannot be executed during measurement.
    read 0x60B2 time_ms=20 GetTemperatureOffsetParameters() -> TemperatureOffsetParameters;

    /// This command allows to set warm start parameter. By default, the cold start is selected,
    /// i.e. the VOC algorithm assumes a neutral ambient when the measurement starts. With the
    /// warm start parameter, the VOC algorithm assumes the previous ambient to be restored when
    /// the measurement is started.
    ///
    /// Cannot be executed during measurement.
    write 0x60C6 time_ms=20 SetWarmStartParameter(WarmStartParameter);

    /// Gets the warm start parameter currently configured.
    ///
    /// Cannot be executed during measurement.
    read 0x60C6 time_ms=20 GetWarmStartParameter() -> WarmStartParameter;

    /// Gets the VOC algorithm tuning parameters. These parameters allow fine-tuning the VOC
    /// algorithm behavior.
    ///
    /// Cannot be executed during measurement.
    read 0x60D0 time_ms=20 GetVOCAlgorithmTuningParameters() -> VOCAlgorithmTuningParameters;

    /// Sets the VOC algorithm tuning parameters. These parameters allow fine-tuning the VOC
    /// algorithm behavior.
    ///
    /// Cannot be executed during measurement.
    write 0x60D0 time_ms=20 SetVOCAlgorithmTuningParameters(VOCAlgorithmTuningParameters);

    /// Gets the NOx algorithm tuning parameters. These parameters allow fine-tuning the NOx
    /// algorithm behavior. Only SEN55 supports this command.
    ///
    /// Cannot be executed during measurement.
    read 0x60E1 time_ms=20 GetNOxAlgorithmTuningParameters() -> NOxAlgorithmTuningParameters;

    /// Sets the NOx algorithm tuning parameters. These parameters allow fine-tuning the NOx
    /// algorithm behavior. Only SEN55 supports this command.
    ///
    /// Cannot be executed during measurement.
    write 0x60E1 time_ms=20 SetNOxAlgorithmTuningParameters(NOxAlgorithmTuningParameters);

    /// Gets the VOC algorithm state. This state allows to save/restore the VOC algorithm state
    /// to/from external memory (e.g. EEPROM). This can be useful to preserve the VOC algorithm
    /// state across power cycles, allowing faster stabilization after boot.
    ///
    /// Cannot be executed during measurement.
    read 0x6181 time_ms=20 GetVOCAlgorithmState() -> VOCAlgorithmState;

    /// Sets the VOC algorithm state. This state allows to save/restore the VOC algorithm state
    /// to/from external memory (e.g. EEPROM). This can be useful to preserve the VOC algorithm
    /// state across power cycles, allowing faster stabilization after boot.
    ///
    /// Cannot be executed during measurement.
    write 0x6181 time_ms=20 SetVOCAlgorithmState(VOCAlgorithmState);

    /// Sets the ambient pressure value. This command is used to enable/disable the ambient pressure
    /// compensation of the measurement results. Sending the command without parameter activates the
    /// ambient pressure compensation using a reference pressure of 1013.25 hPa.
    ///
    /// May be executed during measurement.
    write 0x60E0 time_ms=20 SetAmbientPressure(AmbientPressure);

    /// Gets the auto-cleaning interval. The interval is the time between two automatic fan cleaning
    /// cycles. A value of 0 means auto-cleaning is disabled.
    ///
    /// Cannot be executed during measurement.
    read 0x8004 time_ms=20 GetAutoCleaningInterval() -> AutoCleaningInterval;

    /// Sets the auto-cleaning interval. The interval is the time between two automatic fan cleaning
    /// cycles. A value of 0 means auto-cleaning is disabled. Default is 604800 seconds (1 week).
    ///
    /// Cannot be executed during measurement.
    write 0x8004 time_ms=20 SetAutoCleaningInterval(AutoCleaningInterval);

    /// Gets the product name from the device.
    ///
    /// May be executed during measurement.
    read 0xD014 time_ms=20 GetProductName() -> ProductName;

    /// Gets the serial number from the device.
    ///
    /// May be executed during measurement.
    read 0xD033 time_ms=20 GetSerialNumber() -> SerialNumber;

    /// Gets the firmware version from the device.
    ///
    /// May be executed during measurement.
    read 0xD100 time_ms=20 GetFirmwareVersion() -> FirmwareVersion;

    /// Reads the current device status.
    ///
    /// Note: The status flags of type `Error` are sticky, i.e. they are not cleared automatically even
    /// if the error condition no longer exists. So, they can only be cleared manually with
    /// [`ReadAndClearDeviceStatus`] or through a reset, either by calling [`DeviceReset`] or through a
    /// power cycle. All other flags are not sticky, i.e. they are cleared automatically if the trigger
    /// condition disappears.
    ///
    /// May be executed during measurement.
    read 0xD206 time_ms=20 ReadDeviceStatus() -> DeviceStatus;

    /// Reads the current device status (like command [`ReadDeviceStatus`]) and clears all
    /// flags afterwards.
    ///
    /// May be executed during measurement.
    read 0xD210 time_ms=20 ReadAndClearDeviceStatus() -> DeviceStatus;

    /// Executes a reset on the device. This has the same effect as a power cycle.
    ///
    /// Cannot be executed during measurement.
    send 0xD304 time_ms=100 DeviceReset();

    /// This command triggers fan cleaning. The fan is set to the maximum speed for 10 seconds and then
    /// automatically stopped. Wait at least 10s after this command before starting a measurement.
    ///
    /// Cannot be executed during measurement.
    send 0x5607 time_ms=20 StartFanCleaning();
}
