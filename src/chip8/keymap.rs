use std::collections::HashMap;

use sdl3::keyboard::Scancode;

pub type Keymap = HashMap<HexNumber, Scancode>;

#[derive(Debug, Hash, PartialEq, Eq)]
pub struct HexNumber {
    pub(super) inner: usize,
}

#[derive(Debug)]
pub enum HexConvertError {
    TooBig,
}

impl HexNumber {
    pub fn new(num: usize) -> Result<Self, HexConvertError> {
        if num <= 0xF {
            Ok(Self { inner: num })
        } else {
            Err(HexConvertError::TooBig)
        }
    }
}

impl TryFrom<usize> for HexNumber {
    type Error = HexConvertError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<u8> for HexNumber {
    type Error = HexConvertError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::new(value as usize)
    }
}

pub(super) fn default_keymap() -> Keymap {
    let mut map = HashMap::new();
    let codes = [
        Scancode::X,
        Scancode::_1,
        Scancode::_2,
        Scancode::_3,
        Scancode::Q,
        Scancode::W,
        Scancode::E,
        Scancode::A,
        Scancode::S,
        Scancode::D,
        Scancode::Z,
        Scancode::C,
        Scancode::_4,
        Scancode::R,
        Scancode::F,
        Scancode::V,
    ];

    for (idx, code) in codes.into_iter().enumerate() {
        map.insert(HexNumber::new(idx).unwrap(), code);
    }

    map
}
