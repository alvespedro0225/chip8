use std::{cell::RefCell, rc::Rc};

use sdl3::{EventPump, keyboard::Scancode};

type Pump = Rc<RefCell<EventPump>>;

pub trait KeyboardManager {
    /// Returns None if the given scancode is not valid
    fn is_pressed(&self, code: Scancode) -> bool;
}

pub struct SdlKeyboard {
    inner: Pump,
}

impl SdlKeyboard {
    pub fn new(pump: Pump) -> Self {
        Self { inner: pump }
    }
}

impl KeyboardManager for SdlKeyboard {
    fn is_pressed(&self, code: Scancode) -> bool {
        let events = &self.inner.borrow();
        let kb = events.keyboard_state();
        kb.is_scancode_pressed(code)
    }
}
