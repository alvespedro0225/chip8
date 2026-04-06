use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
    process,
};

use sdl3::keyboard::Scancode;

use crate::{ConvertError, chip8::Key};

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
pub enum KeyAction {
    Chip8Key(Key),
    Reset,
    Mute,
    Pause,
}

impl TryFrom<String> for KeyAction {
    type Error = ConvertError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.to_lowercase().as_str() {
            "pause" => Ok(KeyAction::Pause),
            "reset" => Ok(KeyAction::Reset),
            "mute" => Ok(KeyAction::Mute),
            "0" => Ok(KeyAction::Chip8Key(Key::_0)),
            "1" => Ok(KeyAction::Chip8Key(Key::_1)),
            "2" => Ok(KeyAction::Chip8Key(Key::_2)),
            "3" => Ok(KeyAction::Chip8Key(Key::_3)),
            "4" => Ok(KeyAction::Chip8Key(Key::_4)),
            "5" => Ok(KeyAction::Chip8Key(Key::_5)),
            "6" => Ok(KeyAction::Chip8Key(Key::_6)),
            "7" => Ok(KeyAction::Chip8Key(Key::_7)),
            "8" => Ok(KeyAction::Chip8Key(Key::_8)),
            "9" => Ok(KeyAction::Chip8Key(Key::_9)),
            "a" => Ok(KeyAction::Chip8Key(Key::A)),
            "b" => Ok(KeyAction::Chip8Key(Key::B)),
            "c" => Ok(KeyAction::Chip8Key(Key::C)),
            "d" => Ok(KeyAction::Chip8Key(Key::D)),
            "e" => Ok(KeyAction::Chip8Key(Key::E)),
            "f" => Ok(KeyAction::Chip8Key(Key::F)),
            _ => Err(ConvertError::InvalidConvertion("Action".into(), value)),
        }
    }
}

impl Display for KeyAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Chip8Key(key) => write!(f, "Keypad \"{key}\""),
            Self::Reset => write!(f, "Reset"),
            Self::Mute => write!(f, "Mute"),
            Self::Pause => write!(f, "Pause"),
        }
    }
}

const DEFAULT_KEYS: [(Scancode, KeyAction); 19] = [
    (Scancode::_1, KeyAction::Chip8Key(Key::_1)),
    (Scancode::_2, KeyAction::Chip8Key(Key::_2)),
    (Scancode::_3, KeyAction::Chip8Key(Key::_3)),
    (Scancode::_4, KeyAction::Chip8Key(Key::C)),
    (Scancode::Q, KeyAction::Chip8Key(Key::_4)),
    (Scancode::W, KeyAction::Chip8Key(Key::_5)),
    (Scancode::E, KeyAction::Chip8Key(Key::_6)),
    (Scancode::R, KeyAction::Chip8Key(Key::D)),
    (Scancode::A, KeyAction::Chip8Key(Key::_7)),
    (Scancode::S, KeyAction::Chip8Key(Key::_8)),
    (Scancode::D, KeyAction::Chip8Key(Key::_9)),
    (Scancode::F, KeyAction::Chip8Key(Key::E)),
    (Scancode::Z, KeyAction::Chip8Key(Key::A)),
    (Scancode::X, KeyAction::Chip8Key(Key::_0)),
    (Scancode::C, KeyAction::Chip8Key(Key::B)),
    (Scancode::V, KeyAction::Chip8Key(Key::F)),
    (Scancode::P, KeyAction::Pause),
    (Scancode::T, KeyAction::Reset),
    (Scancode::M, KeyAction::Mute),
];

#[derive(Debug)]
pub struct Keymap {
    inner: HashMap<Scancode, KeyAction>,
}

impl Keymap {
    pub fn new(config: &[(Scancode, KeyAction)]) -> Self {
        let mut inner = HashMap::new();
        let mut actions = HashSet::new();

        for (code, action) in config {
            inner.insert(*code, *action);
            actions.insert(*action);
        }

        for (code, action) in DEFAULT_KEYS {
            if !actions.contains(&action)
                && let Some(old) = inner.insert(code, action)
            {
                eprintln!("Key {} is registered for both {} and {}", code, old, action);
                process::exit(1);
            }
        }

        Self { inner }
    }

    pub fn get(&self, code: &Scancode) -> Option<KeyAction> {
        self.inner.get(code).cloned()
    }
}

impl Default for Keymap {
    fn default() -> Self {
        {
            Self {
                inner: HashMap::from(DEFAULT_KEYS),
            }
        }
    }
}
