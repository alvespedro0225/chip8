use std::collections::HashMap;

use sdl3::keyboard::Scancode;

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
pub enum KeyAction {
    _0,
    _1,
    _2,
    _3,
    _4,
    _5,
    _6,
    _7,
    _8,
    _9,
    A,
    B,
    C,
    D,
    E,
    F,
    Reset,
    Mute,
    Pause,
}

#[derive(Debug)]
pub struct Keymap {
    scan_to_key: HashMap<Scancode, KeyAction>,
    key_to_scan: HashMap<KeyAction, Scancode>,
}

impl Keymap {
    pub fn new(
        key_to_scan: HashMap<KeyAction, Scancode>,
        scan_to_key: HashMap<Scancode, KeyAction>,
    ) -> Self {
        Self {
            scan_to_key,
            key_to_scan,
        }
    }

    pub fn get_by_key(&self, key: &KeyAction) -> Scancode {
        *self.key_to_scan.get(key).unwrap()
    }

    pub fn get_by_scancode(&self, code: &Scancode) -> Option<KeyAction> {
        self.scan_to_key.get(code).cloned()
    }
}

impl Default for Keymap {
    fn default() -> Self {
        {
            let mut key_to_scan = HashMap::new();
            let mut scan_to_key = HashMap::new();
            let codes = [
                (Scancode::_1, KeyAction::_1),
                (Scancode::_2, KeyAction::_2),
                (Scancode::_3, KeyAction::_3),
                (Scancode::_4, KeyAction::C),
                (Scancode::Q, KeyAction::_4),
                (Scancode::W, KeyAction::_5),
                (Scancode::E, KeyAction::_6),
                (Scancode::R, KeyAction::D),
                (Scancode::A, KeyAction::_7),
                (Scancode::S, KeyAction::_8),
                (Scancode::D, KeyAction::_9),
                (Scancode::F, KeyAction::E),
                (Scancode::Z, KeyAction::A),
                (Scancode::X, KeyAction::_0),
                (Scancode::C, KeyAction::B),
                (Scancode::V, KeyAction::F),
                (Scancode::P, KeyAction::Pause),
                (Scancode::T, KeyAction::Reset),
                (Scancode::M, KeyAction::Mute),
            ];

            for (scancode, key_action) in codes {
                key_to_scan.insert(key_action, scancode);
                scan_to_key.insert(scancode, key_action);
            }

            Keymap::new(key_to_scan, scan_to_key)
        }
    }
}
