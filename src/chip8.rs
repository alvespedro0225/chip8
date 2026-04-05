use std::{
    cell::LazyCell,
    collections::HashSet,
    hash::Hash,
    process,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    thread,
    time::Duration,
};

use sdl3::keyboard::Scancode;

use crate::{
    audio::AudioController,
    chip8::{
        intruction::Instruction,
        keymap::{KeyAction, Keymap},
    },
};

mod intruction;
pub mod keymap;

const FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];
const MEM_SIZE: usize = 4096;
const FONT_START: usize = 0x50;
pub(crate) const SCREEN_W: u32 = 64;
pub(crate) const SCREEN_H: u32 = 32;
const MEM_START: usize = 0x200;
const REGISTER_AMOUNT: usize = 16;
const SCREEN_START: usize = 0xF00;
const SCREEN_END: usize = 0xFFF;
const KEYBOARD_SIZE: usize = 16;
#[allow(clippy::declare_interior_mutable_const)]
const DECREMENT_TIME: LazyCell<Duration> = LazyCell::new(|| Duration::from_secs_f64(1.0 / 60.0));

type Quirks = HashSet<Quirk>;

#[derive(Debug)]
pub struct Chip8<'a, A: AudioController> {
    memory: [u8; MEM_SIZE],
    register_v: [u8; REGISTER_AMOUNT],
    register_i: usize,
    call_stack: Vec<usize>,
    pc: usize,
    quirks: HashSet<Quirk>,
    keyboard: [bool; KEYBOARD_SIZE],
    keymap: &'a Keymap,
    watch_key: Option<usize>,
    reset_keyboard: bool,
    delay: Arc<AtomicU8>,
    sound: Arc<AtomicU8>,
    audio_controller: A,
}

impl<'a, A: AudioController> Chip8<'a, A> {
    pub fn new(
        rom: Vec<u8>,
        keymap: &'a Keymap,
        quirks: Option<Quirks>,
        audio_controller: A,
    ) -> Self {
        let mut chip8 = Self {
            memory: [0; MEM_SIZE],
            register_v: [0; REGISTER_AMOUNT],
            call_stack: Vec::new(),
            pc: MEM_START,
            register_i: 0,
            quirks: quirks.unwrap_or_else(default_quirks),
            keyboard: [false; 16],
            keymap,
            watch_key: None,
            delay: Arc::new(AtomicU8::default()),
            sound: Arc::new(AtomicU8::default()),
            reset_keyboard: false,
            audio_controller,
        };
        chip8.memory[MEM_START..(MEM_START + rom.len())].copy_from_slice(&rom);
        chip8.memory[FONT_START..(FONT_START + 80)].copy_from_slice(&FONT);

        let d = chip8.delay.clone();
        thread::spawn(move || {
            loop {
                decrement_timer(&d);
                let sleep_time = DECREMENT_TIME;
                thread::sleep(*sleep_time);
            }
        });
        let s = chip8.sound.clone();
        thread::spawn(move || {
            loop {
                decrement_timer(&s);
                let sleep_time = DECREMENT_TIME;
                thread::sleep(*sleep_time);
            }
        });
        chip8
    }

    pub fn update(&mut self) -> bool {
        let instruction = self.fetch_and_decode();
        let render = instruction.should_render();

        if self.sound.load(Ordering::Relaxed) > 0
            && let Err(err) = self.audio_controller.play()
        {
            eprintln!("{}", err);
        }

        self.execute(instruction);
        render
    }

    fn fetch_and_decode(&mut self) -> Instruction {
        let high = self.memory[self.pc] as u16;
        let low = self.memory[self.pc + 1] as u16;
        self.pc += 2;
        let instruction = high << 8 | low;
        let x = ((instruction & 0x0F00) >> 8) as usize;
        let y = ((instruction & 0x00F0) >> 4) as usize;
        let n = (instruction & 0x000F) as u8;
        let nn = (instruction & 0x00FF) as u8;
        let nnn = (instruction & 0x0FFF) as usize;

        match (instruction & 0xF000) >> 12 {
            0x0 => match nnn {
                0x0E0 => Instruction::I00E0,
                0x0EE => Instruction::I00EE,
                _ => {
                    self.unknown_instruction(instruction);
                    unreachable!()
                }
            },
            0x1 => Instruction::I1NNN(nnn),
            0x2 => Instruction::I2NNN(nnn),
            0x3 => Instruction::I3XNN(x, nn),
            0x4 => Instruction::I4XNN(x, nn),
            0x5 => match n {
                0 => Instruction::I5XY0(x, y),
                _ => {
                    self.unknown_instruction(instruction);
                    unreachable!();
                }
            },
            0x6 => Instruction::I6XNN(x, nn),
            0x7 => Instruction::I7XNN(x, nn),
            0x8 => match n {
                0 => Instruction::I8XY0(x, y),
                1 => Instruction::I8XY1(x, y),
                2 => Instruction::I8XY2(x, y),
                3 => Instruction::I8XY3(x, y),
                4 => Instruction::I8XY4(x, y),
                5 => Instruction::I8XY5(x, y),
                6 => Instruction::I8XY6(x, y),
                7 => Instruction::I8XY7(x, y),
                0xE => Instruction::I8XYE(x, y),
                _ => {
                    self.unknown_instruction(instruction);
                    unreachable!();
                }
            },
            0x9 => match n {
                0 => Instruction::I9XY0(x, y),
                _ => {
                    self.unknown_instruction(instruction);
                    unreachable!();
                }
            },
            0xA => Instruction::IANNN(nnn),
            0xB => Instruction::IBNNN(nnn),
            0xC => Instruction::ICXNN(x, nn),
            0xD => Instruction::IDXYN(x, y, n),
            0xE => match nn {
                0x9E => Instruction::IEX9E(x),
                0xA1 => Instruction::IEXA1(x),
                _ => {
                    self.unknown_instruction(instruction);
                    unreachable!();
                }
            },
            0xF => match nn {
                0x0A => Instruction::IFX0A(x),
                0x07 => Instruction::IFX07(x),
                0x15 => Instruction::IFX15(x),
                0x1E => Instruction::IFX1E(x),
                0x18 => Instruction::IFX18(x),
                0x29 => Instruction::IFX29(x),
                0x33 => Instruction::IFX33(x),
                0x55 => Instruction::IFX55(x),
                0x65 => Instruction::IFX65(x),
                _ => {
                    self.unknown_instruction(instruction);
                    unreachable!();
                }
            },
            _ => {
                unreachable!();
            }
        }
    }

    fn execute(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::I00E0 => {
                // Clears screen
                for i in &mut self.memory[SCREEN_START..(SCREEN_END + 1)] {
                    *i = 0;
                }
            }
            Instruction::I00EE => {
                self.pc = self.call_stack.pop().unwrap();
            }
            Instruction::I1NNN(nnn) => {
                self.pc = nnn;
            }
            Instruction::I2NNN(pc) => {
                self.call_stack.push(self.pc);
                self.pc = pc;
            }
            Instruction::I3XNN(x, nn) => {
                if self.register_v[x] == nn {
                    self.pc += 2;
                }
            }
            Instruction::I4XNN(x, nn) => {
                if self.register_v[x] != nn {
                    self.pc += 2;
                }
            }
            Instruction::I5XY0(x, y) => {
                if self.register_v[x] == self.register_v[y] {
                    self.pc += 2;
                }
            }
            Instruction::I6XNN(x, nn) => {
                self.register_v[x] = nn;
            }
            Instruction::I7XNN(x, nn) => {
                self.register_v[x] = self.register_v[x].wrapping_add(nn);
            }
            Instruction::I8XY0(x, y) => {
                self.register_v[x] = self.register_v[y];
            }
            Instruction::I8XY1(x, y) => {
                if self.quirks.contains(&Quirk::VfReset) {
                    self.set_flag(0);
                }
                self.register_v[x] |= self.register_v[y];
            }
            Instruction::I8XY2(x, y) => {
                if self.quirks.contains(&Quirk::VfReset) {
                    self.set_flag(0);
                }
                self.register_v[x] &= self.register_v[y];
            }
            Instruction::I8XY3(x, y) => {
                if self.quirks.contains(&Quirk::VfReset) {
                    self.set_flag(0);
                }
                self.register_v[x] ^= self.register_v[y];
            }
            Instruction::I8XY4(x, y) => {
                let (res, of) = self.register_v[x].overflowing_add(self.register_v[y]);
                self.register_v[x] = res;
                self.set_flag(if of { 1 } else { 0 });
            }
            Instruction::I8XY5(x, y) => {
                let (res, uf) = self.register_v[x].overflowing_sub(self.register_v[y]);
                self.register_v[x] = res;
                self.set_flag(if uf { 0 } else { 1 });
            }
            Instruction::I8XY6(x, y) => {
                if self.quirks.contains(&Quirk::SetYOnShift) {
                    self.register_v[x] = self.register_v[y];
                }

                let flag = (self.register_v[x] & 1) == 1;
                self.register_v[x] >>= 1;
                self.set_flag(if flag { 1 } else { 0 });
            }
            Instruction::I8XY7(x, y) => {
                let (res, uf) = self.register_v[y].overflowing_sub(self.register_v[x]);
                self.register_v[x] = res;
                self.set_flag(if uf { 0 } else { 1 });
            }
            Instruction::I8XYE(x, y) => {
                if self.quirks.contains(&Quirk::SetYOnShift) {
                    self.register_v[x] = self.register_v[y];
                }

                let flag = (self.register_v[x] & (1 << 7)) > 0;
                self.register_v[x] <<= 1;
                self.set_flag(if flag { 1 } else { 0 });
            }
            Instruction::I9XY0(x, y) => {
                if self.register_v[x] != self.register_v[y] {
                    self.pc += 2;
                }
            }
            Instruction::IANNN(nnn) => {
                self.register_i = nnn;
            }
            Instruction::IBNNN(nnn) => {
                if self.quirks.contains(&Quirk::Nnx) {
                    let x = (nnn & 0xF00) >> 8;
                    let nn = nnn & 0x0FF;
                    let index = x * 100 + nn;
                    self.pc = index + self.register_v[x] as usize;
                } else {
                    self.pc = nnn + self.register_v[0] as usize;
                }
            }
            Instruction::ICXNN(x, nn) => {
                let r = rand::random_range(0..=255);
                self.register_v[x] = r & nn;
            }
            Instruction::IDXYN(x, y, n) => {
                self.draw_screen(x, y, n);
            }
            Instruction::IEX9E(x) => {
                let code = self.keymap.get_by_key(&self.register_to_key_action(x));
                if self.is_scancode_pressed(code) {
                    self.pc += 2;
                }
            }
            Instruction::IEXA1(x) => {
                let code = self.keymap.get_by_key(&self.register_to_key_action(x));
                if !self.is_scancode_pressed(code) {
                    self.pc += 2;
                }
            }
            Instruction::IFX07(x) => {
                self.register_v[x] = self.delay.load(Ordering::Relaxed);
            }
            Instruction::IFX0A(x) => {
                if let Some(watch) = self.watch_key {
                    if !self.keyboard[watch] {
                        self.register_v[x] = watch as u8;
                        self.watch_key = None;
                        return;
                    }
                } else {
                    if !self.reset_keyboard {
                        self.reset_keyboard();
                        self.reset_keyboard = true;
                    } else {
                        for (idx, &pressed) in self.keyboard.iter().enumerate() {
                            if pressed {
                                self.watch_key = Some(idx);
                                self.reset_keyboard = false;
                                break;
                            }
                        }
                    }
                }

                self.pc -= 2;
            }
            Instruction::IFX15(x) => {
                self.delay.store(self.register_v[x], Ordering::Relaxed);
            }
            Instruction::IFX18(x) => {
                self.sound.store(self.register_v[x], Ordering::Relaxed);
            }
            Instruction::IFX1E(x) => {
                self.register_i += self.register_v[x] as usize;
                if self.register_i >= MEM_SIZE {
                    self.set_flag(1);
                }
            }
            Instruction::IFX29(x) => {
                let index = self.register_v[x] as usize + FONT_START;
                self.register_i = index;
            }
            Instruction::IFX33(x) => {
                // Calculate BCD of VX and store ar RI
                let mut num = self.register_v[x];

                // Calculates the decimal digits from right to left
                for i in (0..=2).rev() {
                    self.memory[self.register_i + i] = num % 10;
                    num /= 10;
                }
            }
            Instruction::IFX55(x) => {
                for i in 0..=x {
                    self.memory[self.register_i + i] = self.register_v[i];
                }

                if self.quirks.contains(&Quirk::IncrementIOnMemory) {
                    self.register_i += x + 1;
                }
            }
            Instruction::IFX65(x) => {
                for i in 0..=x {
                    self.register_v[i] = self.memory[self.register_i + i];
                }

                if self.quirks.contains(&Quirk::IncrementIOnMemory) {
                    self.register_i += x + 1;
                }
            }
        }
    }

    fn draw_screen(&mut self, x: usize, y: usize, n: u8) {
        let coord_x = (self.register_v[x] % 64) as usize;
        let coord_y = (self.register_v[y] % 32) as usize;
        let offset = coord_x % 8;
        self.set_flag(0);

        for i in 0..n {
            let sprite = self.memory[self.register_i + i as usize];
            let index = SCREEN_START + coord_x / 8 + (coord_y + i as usize) * 8;

            if index > SCREEN_END {
                break;
            }
            // Contiguos pixels may be stored in different bytes
            // so an offset is necessary for that case
            let first_byte = self.memory[index];
            let first_byte_sprite = sprite >> offset;

            if first_byte & first_byte_sprite != 0 {
                self.set_flag(1);
            }

            self.memory[index] ^= first_byte_sprite;

            // coord_x / 8 being 7 means it's the x axis is
            // wrapping. since wrapping is clipped just continue
            if coord_x / 8 == 7 {
                continue;
            }

            if offset > 0 && index < SCREEN_END {
                let second_byte = self.memory[index + 1];
                let second_byte_sprite = sprite << (8 - offset);

                if second_byte & second_byte_sprite != 0 {
                    self.set_flag(1);
                }

                self.memory[index + 1] ^= second_byte_sprite;
            }
        }
    }

    #[inline]
    pub fn display(&self) -> &[u8] {
        &self.memory[SCREEN_START..(SCREEN_END + 1)]
    }

    #[inline]
    fn set_flag(&mut self, value: u8) {
        self.register_v[0xF] = value;
    }

    fn unknown_instruction(&self, instruction: u16) {
        eprintln!("Unkown instruction: {:4X}", instruction);
        process::exit(1);
    }

    fn is_scancode_pressed(&self, code: Scancode) -> bool {
        let key = self.keymap.get_by_scancode(&code).unwrap() as usize;
        self.keyboard[key]
    }

    pub fn press_key(&mut self, code: Scancode) {
        if let Some(key) = self.keymap.get_by_scancode(&code) {
            let key = key as usize;

            if key >= self.keyboard.len() {
                return;
            }

            self.keyboard[key] = true;
        }
    }

    pub fn release_key(&mut self, code: Scancode) {
        if let Some(key) = self.keymap.get_by_scancode(&code) {
            let key = key as usize;

            if key >= self.keyboard.len() {
                return;
            }

            self.keyboard[key] = false;
        }
    }

    fn reset_keyboard(&mut self) {
        for key in &mut self.keyboard {
            *key = false;
        }
    }

    fn register_to_key_action(&self, register: usize) -> KeyAction {
        match self.register_v[register] {
            0 => KeyAction::_0,
            1 => KeyAction::_1,
            2 => KeyAction::_2,
            3 => KeyAction::_3,
            4 => KeyAction::_4,
            5 => KeyAction::_5,
            6 => KeyAction::_6,
            7 => KeyAction::_7,
            8 => KeyAction::_8,
            9 => KeyAction::_9,
            0xA => KeyAction::A,
            0xB => KeyAction::B,
            0xC => KeyAction::C,
            0xD => KeyAction::D,
            0xE => KeyAction::E,
            0xF => KeyAction::F,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq)]
pub enum Quirk {
    SetYOnShift,
    IncrementIOnMemory,
    Nnx,
    VfReset,
}

fn default_quirks() -> Quirks {
    let mut set = HashSet::new();
    set.insert(Quirk::VfReset);
    set.insert(Quirk::IncrementIOnMemory);
    set.insert(Quirk::SetYOnShift);

    set
}

fn decrement_timer(timer: &AtomicU8) {
    timer
        .fetch_update(Ordering::Release, Ordering::Acquire, |v| {
            Some(v.saturating_sub(1))
        })
        .unwrap();
}
