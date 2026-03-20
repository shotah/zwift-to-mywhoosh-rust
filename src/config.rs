//! Load `zwift-whoosh.toml` next to the executable; create it with defaults if missing.

use std::env;
use std::fs;
use std::path::PathBuf;

use enigo::Key;
use log::info;
use serde::{Deserialize, Serialize};

pub const CONFIG_FILENAME: &str = "zwift-whoosh.toml";

/// Keyboard bindings for MyWhoosh (see README). Empty string = no key sent.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyBindings {
    pub shift_up: String,
    pub shift_down: String,
    pub steer_left: String,
    pub steer_right: String,
    pub toggle_ui: String,
    /// A button (Zwift Play / Ride)
    pub select: String,
    /// B button
    pub back: String,
    /// Y button
    pub menu: String,
    /// Z button / Ride-on
    pub ride_on_bomb: String,
    pub u_turn: String,
    pub tuck: String,
    pub up: String,
    pub down: String,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            shift_up: "i".to_string(),
            shift_down: "k".to_string(),
            steer_left: "LeftArrow".to_string(),
            steer_right: "RightArrow".to_string(),
            toggle_ui: "u".to_string(),
            select: "7".to_string(),
            back: "Space".to_string(),
            menu: "5".to_string(),
            ride_on_bomb: "6".to_string(),
            u_turn: String::new(),
            tuck: String::new(),
            up: String::new(),
            down: String::new(),
        }
    }
}

impl KeyBindings {
    pub fn binding_for(&self, action: crate::zwift::InGameAction) -> &str {
        use crate::zwift::InGameAction::*;
        match action {
            ShiftUp => &self.shift_up,
            ShiftDown => &self.shift_down,
            SteerLeft => &self.steer_left,
            SteerRight => &self.steer_right,
            ToggleUi => &self.toggle_ui,
            Select => &self.select,
            Back => &self.back,
            Menu => &self.menu,
            RideOnBomb => &self.ride_on_bomb,
            UTurn => &self.u_turn,
            Tuck => &self.tuck,
            Up => &self.up,
            Down => &self.down,
        }
    }
}

/// Path to `zwift-whoosh.toml` beside the running executable.
pub fn config_path() -> Result<PathBuf, Box<dyn std::error::Error + Send + Sync>> {
    let exe = env::current_exe()?;
    let dir = exe
        .parent()
        .ok_or("executable has no parent directory")?;
    Ok(dir.join(CONFIG_FILENAME))
}

/// Load TOML from disk, or write defaults and load.
pub fn load_or_create() -> Result<KeyBindings, Box<dyn std::error::Error + Send + Sync>> {
    let path = config_path()?;
    if !path.exists() {
        let defaults = KeyBindings::default();
        let toml = toml::to_string_pretty(&defaults)?;
        fs::write(&path, toml)?;
        info!("Created default config: {}", path.display());
        return Ok(defaults);
    }
    let raw = fs::read_to_string(&path)?;
    let cfg: KeyBindings = toml::from_str(&raw)?;
    info!("Loaded config: {}", path.display());
    Ok(cfg)
}

/// Parse a config key name into an [`enigo::Key`]. Single ASCII/Unicode character uses
/// [`Key::Unicode`]; otherwise a small set of names is supported (case-insensitive).
pub fn key_from_string(s: &str) -> Result<Key, String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("empty key".into());
    }

    let mut chars = s.chars();
    let first = chars.next().unwrap();
    if chars.next().is_none() {
        return Ok(Key::Unicode(first));
    }

    let lower = s.to_lowercase();
    match lower.as_str() {
        "leftarrow" | "left" => Ok(Key::LeftArrow),
        "rightarrow" | "right" => Ok(Key::RightArrow),
        "uparrow" | "up" => Ok(Key::UpArrow),
        "downarrow" | "down" => Ok(Key::DownArrow),
        "space" => Ok(Key::Space),
        "escape" | "esc" => Ok(Key::Escape),
        "tab" => Ok(Key::Tab),
        "return" | "enter" => Ok(Key::Return),
        "backspace" => Ok(Key::Backspace),
        "f11" => Ok(Key::F11),
        "numpad0" => Ok(Key::Numpad0),
        "numpad1" => Ok(Key::Numpad1),
        "numpad2" => Ok(Key::Numpad2),
        "numpad3" => Ok(Key::Numpad3),
        "numpad4" => Ok(Key::Numpad4),
        "numpad5" => Ok(Key::Numpad5),
        "numpad6" => Ok(Key::Numpad6),
        "numpad7" => Ok(Key::Numpad7),
        "numpad8" => Ok(Key::Numpad8),
        "numpad9" => Ok(Key::Numpad9),
        _ => Err(format!("unknown key name: {s}")),
    }
}
