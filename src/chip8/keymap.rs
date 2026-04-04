use std::collections::HashMap;

use sdl3::keyboard::Scancode;

#[derive(Debug, Default, Hash, PartialEq, Eq, Clone, Copy)]
pub struct HexNumber {
    pub(super) inner: usize,
}

#[derive(Debug, Default)]
pub(super) struct Keymap {
    scan_to_key: HashMap<Scancode, HexNumber>,
    key_to_scan: HashMap<HexNumber, Scancode>,
}

impl Keymap {
    pub fn new(
        key_to_scan: HashMap<HexNumber, Scancode>,
        scan_to_key: HashMap<Scancode, HexNumber>,
    ) -> Self {
        Self {
            scan_to_key,
            key_to_scan,
        }
    }

    pub fn get_by_key(&self, key: &HexNumber) -> Scancode {
        *self.key_to_scan.get(key).unwrap()
    }

    pub fn get_by_scancode(&self, code: &Scancode) -> Option<HexNumber> {
        self.scan_to_key.get(code).cloned()
    }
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
    let mut key_to_scan = HashMap::new();
    let mut scan_to_key = HashMap::new();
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
        key_to_scan.insert(HexNumber::new(idx).unwrap(), code);
        scan_to_key.insert(code, HexNumber::new(idx).unwrap());
    }

    Keymap::new(key_to_scan, scan_to_key)
}
