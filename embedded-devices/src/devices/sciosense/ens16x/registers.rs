//! ENS16x register definitions.

use embedded_interfaces::codegen::interface_objects;
use embedded_interfaces::registers::i2c::codecs::OneByteRegAddrCodec;

/// The I2C register codec used by ENS16x sensors.
pub type ENS16xI2cCodec = OneByteRegAddrCodec;

/// Valid part ID for ENS160.
pub const ENS160_PART_ID: u16 = 0x0160;

/// Valid part ID for ENS161.
pub const ENS161_PART_ID: u16 = 0x0161;

interface_objects! {
    register_defaults {
        codec_error = (),
        i2c_codec = ENS16xI2cCodec,
        spi_codec = embedded_interfaces::registers::spi::codecs::unsupported_codec::UnsupportedCodec::<()>,
    }

    register_devices [ super::ENS16xCommon ]

    /// Operating mode of the sensor.
    enum OperatingMode: u8{2} {
        /// Deep sleep mode (low power standby).
        0x00 DeepSleep,
        /// Idle mode (low power mode).
        0x01 Idle,
        /// Standard gas sensing mode (1 second measurement rate).
        0x02 Standard,
        /// Low power gas sensing mode (30 second measurement rate).
        0x03 LowPower,
    }

    /// Interrupt configuration flags.
    enum InterruptEnable: u8{1} {
        /// Interrupt disabled.
        0 Disabled,
        /// Interrupt enabled.
        1 Enabled,
    }

    /// Interrupt pin polarity.
    enum InterruptPolarity: u8{1} {
        /// Active low (default).
        0 ActiveLow,
        /// Active high.
        1 ActiveHigh,
    }

    /// Interrupt pin driver mode.
    enum InterruptDrive: u8{1} {
        /// Open drain.
        0 OpenDrain,
        /// Push-pull.
        1 PushPull,
    }

    /// Validity flag indicating sensor data status.
    enum ValidityFlag: u8{2} {
        /// Normal operation.
        0b00 Normal,
        /// Warm-up phase (first 3 minutes after power-on).
        0b01 WarmUp,
        /// Initial start-up phase (first full hour of operation).
        0b10 InitialStartUp,
        /// Invalid output.
        0b11 Invalid,
    }

    /// Air Quality Index UBA scale (1-5).
    enum AqiUba: u8{3} {
        /// Invalid/reserved value.
        0 Invalid,
        /// Excellent air quality.
        1 Excellent,
        /// Good air quality.
        2 Good,
        /// Moderate air quality.
        3 Moderate,
        /// Poor air quality.
        4 Poor,
        /// Unhealthy air quality.
        5 Unhealthy,
        /// Reserved values.
        _ Reserved(u8),
    }

    /// Part ID register.
    /// Returns the part identification code.
    register PartId(addr = 0x00, mode = r, size = 2) {
        /// Part identification code (0x0160 for ENS160, 0x0161 for ENS161).
        part_id: u16 = ENS160_PART_ID,
    }

    /// Operating mode register.
    /// Controls the operating mode of the sensor.
    register OpMode(addr = 0x10, mode = rw, size = 1) {
        /// The current operating mode.
        mode: OperatingMode = OperatingMode::DeepSleep,
        /// Reserved bits.
        _: u8{6},
    }

    /// Interrupt configuration register.
    register Config(addr = 0x11, mode = rw, size = 1) {
        /// Enable interrupt on new data available.
        int_data_enable: InterruptEnable = InterruptEnable::Disabled,
        /// Enable interrupt on GPR read completion.
        int_gpr_enable: InterruptEnable = InterruptEnable::Disabled,
        /// Reserved bit.
        _: u8{1},
        /// Interrupt pin polarity.
        int_polarity: InterruptPolarity = InterruptPolarity::ActiveLow,
        /// Reserved bit.
        _: u8{1},
        /// Interrupt pin driver mode.
        int_drive: InterruptDrive = InterruptDrive::OpenDrain,
        /// Reserved bits.
        _: u8{2},
    }

    /// Command register.
    /// Used to send commands to the sensor.
    register Command(addr = 0x12, mode = w, size = 1) {
        /// Command byte.
        command: u8 = 0x00,
    }

    /// Temperature input register.
    /// Allows host to provide ambient temperature for compensation.
    /// Temperature is encoded as (T + 273.15) * 64 where T is in degrees Celsius.
    register TempIn(addr = 0x13, mode = rw, size = 2) {
        /// Raw temperature value. Default is (25 + 273.15) * 64 = 19091.
        raw_temperature: u16 = 19091,
    }

    /// Relative humidity input register.
    /// Allows host to provide ambient relative humidity for compensation.
    /// RH is encoded as RH% * 512.
    register RhIn(addr = 0x15, mode = rw, size = 2) {
        /// Raw relative humidity value. Default is 50% * 512 = 25600.
        raw_humidity: u16 = 25600,
    }

    /// Device status register.
    register DeviceStatus(addr = 0x20, mode = r, size = 1) {
        /// New data available in data registers.
        new_data: bool = false,
        /// New data available in GPR registers.
        new_gpr: bool = false,
        /// Validity flag indicating sensor operational state.
        validity: ValidityFlag = ValidityFlag::WarmUp,
        /// Reserved bits.
        _: u8{3},
        /// Set if an error was detected.
        error: bool = false,
    }

    /// Air Quality Index data register (UBA scale 1-5).
    register DataAqi(addr = 0x21, mode = r, size = 1) {
        /// Air Quality Index on UBA scale (1-5).
        /// Note: This is the raw byte value; extract bits [2:0] for AQI-UBA.
        aqi_uba: AqiUba = AqiUba::Excellent,
        /// Reserved bits.
        _: u8{5},
    }

    /// TVOC concentration data register.
    /// Returns Total Volatile Organic Compounds in ppb.
    register DataTvoc(addr = 0x22, mode = r, size = 2) {
        /// TVOC concentration in ppb (0-65000).
        tvoc_ppb: u16 = 0,
    }

    /// eCO2 concentration data register.
    /// Returns equivalent CO2 concentration in ppm.
    register DataEco2(addr = 0x24, mode = r, size = 2) {
        /// eCO2 concentration in ppm (400-65000).
        eco2_ppm: u16 = 400,
    }

    /// Temperature sensor data register (ENS161 only, for debugging).
    register DataT(addr = 0x30, mode = r, size = 2) {
        /// Raw temperature value from internal sensor.
        raw_temperature: u16 = 0,
    }

    /// Relative humidity sensor data register (ENS161 only, for debugging).
    register DataRh(addr = 0x32, mode = r, size = 2) {
        /// Raw relative humidity value from internal sensor.
        raw_humidity: u16 = 0,
    }

    /// Firmware version major register.
    register GprRead4(addr = 0x4C, mode = r, size = 1) {
        /// Firmware major version.
        fw_major: u8 = 0,
    }

    /// Firmware version minor register.
    register GprRead5(addr = 0x4D, mode = r, size = 1) {
        /// Firmware minor version.
        fw_minor: u8 = 0,
    }

    /// Firmware version release register.
    register GprRead6(addr = 0x4E, mode = r, size = 1) {
        /// Firmware release version.
        fw_release: u8 = 0,
    }
}
