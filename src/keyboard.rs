use std::collections::HashMap;

use sdl3::keyboard::Scancode;

use crate::chip8::Key;

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
pub enum KeyAction {
    Chip8Key(Key),
    Reset,
    Mute,
    Pause,
}

#[derive(Debug)]
pub struct Keymap {
    inner: HashMap<Scancode, KeyAction>,
}

impl Keymap {
    pub fn get(&self, code: &Scancode) -> Option<KeyAction> {
        self.inner.get(code).cloned()
    }

    pub fn replace(&mut self, action: KeyAction, code: Scancode) {
        // TODO log this
        let _ = self.inner.insert(code, action);
    }
}

impl Default for Keymap {
    fn default() -> Self {
        {
            let codes = [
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

            Self {
                inner: HashMap::from(codes),
            }
        }
    }
}
