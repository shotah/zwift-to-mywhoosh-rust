use prost::Message;
use uuid::Uuid;

// BLE Service UUIDs
pub const ZWIFT_CUSTOM_SERVICE: Uuid = Uuid::from_bytes([
    0x00, 0x00, 0x00, 0x01, 0x19, 0xCA, 0x46, 0x51,
    0x86, 0xE5, 0xFA, 0x29, 0xDC, 0xDD, 0x09, 0xD1,
]);
pub const ZWIFT_RIDE_CUSTOM_SERVICE: Uuid = Uuid::from_bytes([
    0x00, 0x00, 0xFC, 0x82, 0x00, 0x00, 0x10, 0x00,
    0x80, 0x00, 0x00, 0x80, 0x5F, 0x9B, 0x34, 0xFB,
]);

// BLE Characteristic UUIDs
pub const ZWIFT_ASYNC_CHAR: Uuid = Uuid::from_bytes([
    0x00, 0x00, 0x00, 0x02, 0x19, 0xCA, 0x46, 0x51,
    0x86, 0xE5, 0xFA, 0x29, 0xDC, 0xDD, 0x09, 0xD1,
]);
pub const ZWIFT_SYNC_RX_CHAR: Uuid = Uuid::from_bytes([
    0x00, 0x00, 0x00, 0x03, 0x19, 0xCA, 0x46, 0x51,
    0x86, 0xE5, 0xFA, 0x29, 0xDC, 0xDD, 0x09, 0xD1,
]);
pub const ZWIFT_SYNC_TX_CHAR: Uuid = Uuid::from_bytes([
    0x00, 0x00, 0x00, 0x04, 0x19, 0xCA, 0x46, 0x51,
    0x86, 0xE5, 0xFA, 0x29, 0xDC, 0xDD, 0x09, 0xD1,
]);

pub const ZWIFT_MANUFACTURER_ID: u16 = 2378;

pub const RIDE_ON: &[u8] = &[0x52, 0x69, 0x64, 0x65, 0x4F, 0x6E];

// Device identification bytes from manufacturer data
const PLAY_LEFT: u8 = 0x03;
const PLAY_RIGHT: u8 = 0x02;
const RIDE_RIGHT: u8 = 0x07;
const RIDE_LEFT: u8 = 0x08;
const CLICK_V1: u8 = 0x09;
const CLICK_V2_RIGHT: u8 = 0x0A;
const CLICK_V2_LEFT: u8 = 0x0B;

// Notification message type bytes
const CLICK_NOTIFICATION: u8 = 0x37;
const PLAY_NOTIFICATION: u8 = 0x07;
const RIDE_CONTROLLER_NOTIFICATION: u8 = 0x07;

// Ride button bitmask constants (active-low: bit clear = pressed)
mod ride_mask {
    pub const LEFT: u32     = 0x00001;
    pub const UP: u32       = 0x00002;
    pub const RIGHT: u32    = 0x00004;
    pub const DOWN: u32     = 0x00008;
    pub const A: u32        = 0x00010;
    pub const B: u32        = 0x00020;
    pub const Y: u32        = 0x00040;
    pub const Z: u32        = 0x00080;
    pub const SHFT_UP_L: u32  = 0x00100;
    pub const SHFT_DN_L: u32  = 0x00200;
    pub const POWERUP_L: u32  = 0x00400;
    pub const ONOFF_L: u32    = 0x00800;
    pub const SHFT_UP_R: u32  = 0x01000;
    pub const SHFT_DN_R: u32  = 0x02000;
    pub const POWERUP_R: u32  = 0x04000;
    pub const ONOFF_R: u32    = 0x08000;
}

const ANALOG_PADDLE_THRESHOLD: i32 = 25;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceType {
    Click,
    ClickV2Left,
    ClickV2Right,
    PlayLeft,
    PlayRight,
    RideLeft,
    RideRight,
}

impl DeviceType {
    pub fn from_manufacturer_byte(byte: u8) -> Option<Self> {
        match byte {
            CLICK_V1 => Some(Self::Click),
            CLICK_V2_LEFT => Some(Self::ClickV2Left),
            CLICK_V2_RIGHT => Some(Self::ClickV2Right),
            PLAY_LEFT => Some(Self::PlayLeft),
            PLAY_RIGHT => Some(Self::PlayRight),
            RIDE_LEFT => Some(Self::RideLeft),
            RIDE_RIGHT => Some(Self::RideRight),
            _ => None,
        }
    }
}

impl std::fmt::Display for DeviceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Click => write!(f, "Zwift Click"),
            Self::ClickV2Left => write!(f, "Zwift Click V2 (Left)"),
            Self::ClickV2Right => write!(f, "Zwift Click V2 (Right)"),
            Self::PlayLeft => write!(f, "Zwift Play (Left)"),
            Self::PlayRight => write!(f, "Zwift Play (Right)"),
            Self::RideLeft => write!(f, "Zwift Ride (Left)"),
            Self::RideRight => write!(f, "Zwift Ride (Right)"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub enum InGameAction {
    ShiftUp,
    ShiftDown,
    SteerLeft,
    SteerRight,
    UTurn,
    Tuck,
    ToggleUi,
    Select,
    Back,
    Up,
    Down,
    Menu,
    RideOnBomb,
}

#[derive(Debug, Clone)]
pub enum WhooshAction {
    ButtonPress(InGameAction),
    ButtonRelease(InGameAction),
}

// --- Protobuf message types (hand-defined, no .proto or protoc needed) ---

#[derive(Clone, PartialEq, Message)]
pub struct PlayKeyPadStatus {
    /// 0 = right controller, 1 = left controller
    #[prost(int32, tag = "1")]
    pub right_pad: i32,
    #[prost(int32, tag = "2")]
    pub button_y_up: i32,
    #[prost(int32, tag = "3")]
    pub button_z_left: i32,
    #[prost(int32, tag = "4")]
    pub button_a_right: i32,
    #[prost(int32, tag = "5")]
    pub button_b_down: i32,
    #[prost(int32, tag = "6")]
    pub button_shift: i32,
    #[prost(int32, tag = "7")]
    pub button_on: i32,
    #[prost(sint32, tag = "8")]
    pub analog_lr: i32,
    #[prost(sint32, tag = "9")]
    pub analog_ud: i32,
}

#[derive(Clone, PartialEq, Message)]
pub struct ClickKeyPadStatus {
    #[prost(int32, tag = "1")]
    pub button_plus: i32,
    #[prost(int32, tag = "2")]
    pub button_minus: i32,
}

#[derive(Clone, PartialEq, Message)]
pub struct RideAnalogKeyPress {
    /// 0 = LEFT, 1 = RIGHT
    #[prost(int32, tag = "1")]
    pub location: i32,
    #[prost(sint32, tag = "2")]
    pub analog_value: i32,
}

#[derive(Clone, PartialEq, Message)]
pub struct RideKeyPadStatus {
    #[prost(uint32, tag = "1")]
    pub button_map: u32,
    #[prost(message, repeated, tag = "3")]
    pub analog_paddles: Vec<RideAnalogKeyPress>,
}

// --- Notification parsing ---

/// Parse a raw BLE notification into a list of currently-active actions.
/// Returns `None` for non-button messages (idle, battery, etc.).
pub fn parse_notification(device_type: DeviceType, raw: &[u8]) -> Option<Vec<InGameAction>> {
    if raw.is_empty() {
        return None;
    }

    let msg_type = raw[0];
    let data = &raw[1..];

    match (device_type, msg_type) {
        (DeviceType::Click, CLICK_NOTIFICATION) => Some(parse_click(data)),
        (DeviceType::PlayLeft | DeviceType::PlayRight, PLAY_NOTIFICATION) => {
            Some(parse_play(data))
        }
        (DeviceType::RideLeft | DeviceType::RideRight
        | DeviceType::ClickV2Left | DeviceType::ClickV2Right, RIDE_CONTROLLER_NOTIFICATION) => {
            Some(parse_ride(data))
        }
        _ => None,
    }
}

fn parse_click(data: &[u8]) -> Vec<InGameAction> {
    let Ok(status) = ClickKeyPadStatus::decode(data) else {
        return vec![];
    };
    let mut out = vec![];
    if status.button_plus == 0 {
        out.push(InGameAction::ShiftUp);
    }
    if status.button_minus == 0 {
        out.push(InGameAction::ShiftDown);
    }
    out
}

fn parse_play(data: &[u8]) -> Vec<InGameAction> {
    let Ok(status) = PlayKeyPadStatus::decode(data) else {
        return vec![];
    };
    let is_right = status.right_pad == 0;
    let mut out = vec![];

    if is_right {
        if status.button_y_up == 0 { out.push(InGameAction::Menu); }
        if status.button_z_left == 0 { out.push(InGameAction::RideOnBomb); }
        if status.button_a_right == 0 { out.push(InGameAction::Select); }
        if status.button_b_down == 0 { out.push(InGameAction::Back); }
        if status.button_on == 0 { out.push(InGameAction::ToggleUi); }
        if status.button_shift == 0 { out.push(InGameAction::ShiftUp); }
        if status.analog_lr.abs() == 100 { out.push(InGameAction::ShiftUp); }
    } else {
        if status.button_y_up == 0 { out.push(InGameAction::Up); }
        if status.button_z_left == 0 { out.push(InGameAction::SteerLeft); }
        if status.button_a_right == 0 { out.push(InGameAction::SteerRight); }
        if status.button_b_down == 0 { out.push(InGameAction::Down); }
        if status.button_on == 0 { out.push(InGameAction::ToggleUi); }
        if status.button_shift == 0 { out.push(InGameAction::ShiftDown); }
        if status.analog_lr.abs() == 100 { out.push(InGameAction::ShiftDown); }
    }

    out
}

fn parse_ride(data: &[u8]) -> Vec<InGameAction> {
    let Ok(status) = RideKeyPadStatus::decode(data) else {
        return vec![];
    };
    let map = status.button_map;
    let pressed = |mask: u32| -> bool { (map & mask) == 0 };

    let mut out = vec![];

    if pressed(ride_mask::LEFT) { out.push(InGameAction::SteerLeft); }
    if pressed(ride_mask::RIGHT) { out.push(InGameAction::SteerRight); }
    if pressed(ride_mask::UP) { out.push(InGameAction::Up); }
    if pressed(ride_mask::DOWN) { out.push(InGameAction::Down); }
    if pressed(ride_mask::A) { out.push(InGameAction::Select); }
    if pressed(ride_mask::B) { out.push(InGameAction::Back); }
    if pressed(ride_mask::Y) { out.push(InGameAction::Menu); }
    if pressed(ride_mask::Z) { out.push(InGameAction::RideOnBomb); }
    if pressed(ride_mask::SHFT_UP_L) { out.push(InGameAction::ShiftDown); }
    if pressed(ride_mask::SHFT_DN_L) { out.push(InGameAction::ShiftDown); }
    if pressed(ride_mask::SHFT_UP_R) { out.push(InGameAction::ShiftUp); }
    if pressed(ride_mask::SHFT_DN_R) { out.push(InGameAction::ShiftUp); }
    if pressed(ride_mask::POWERUP_L) { out.push(InGameAction::ShiftDown); }
    if pressed(ride_mask::POWERUP_R) { out.push(InGameAction::ShiftUp); }
    if pressed(ride_mask::ONOFF_L) { out.push(InGameAction::ToggleUi); }
    if pressed(ride_mask::ONOFF_R) { out.push(InGameAction::ToggleUi); }

    for paddle in &status.analog_paddles {
        if paddle.analog_value.abs() >= ANALOG_PADDLE_THRESHOLD {
            match paddle.location {
                0 => out.push(InGameAction::ShiftDown),
                1 => out.push(InGameAction::ShiftUp),
                _ => {}
            }
        }
    }

    out
}
