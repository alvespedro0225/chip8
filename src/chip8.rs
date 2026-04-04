use crate::chip8::intruction::Instruction;

mod intruction;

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
pub(crate) const DISPLAY_W: u32 = 64;
pub(crate) const DISPLAY_H: u32 = 32;
const DISPLAY_LEN: i32 = 256;
const MEM_START: usize = 0x200;
const REGISTER_AMOUNT: usize = 16;
const SCREEN_START: usize = 0xF00;
const SCREEN_END: usize = 0xFFF;

#[derive(Debug)]
pub struct Chip8 {
    memory: [u8; MEM_SIZE],
    register_v: [u8; REGISTER_AMOUNT],
    register_i: usize,
    call_stack: Vec<u16>,
    pc: usize,
}

impl Chip8 {
    pub fn new(rom: Vec<u8>) -> Self {
        let mut chip8 = Self {
            memory: [0; MEM_SIZE],
            register_v: [0; REGISTER_AMOUNT],
            call_stack: Vec::new(),
            pc: MEM_START,
            register_i: 0,
        };
        chip8.memory[MEM_START..(MEM_START + rom.len())].copy_from_slice(&rom);
        chip8.memory[FONT_START..(FONT_START + 80)].copy_from_slice(&FONT);
        chip8
    }

    pub fn fetch_and_decode(&mut self) -> Instruction {
        let high = self.memory[self.pc] as u16;
        let low = self.memory[self.pc + 1] as u16;
        self.pc += 2;
        let instruction = high << 8 | low;
        let x = ((instruction & 0x0F00) >> 8) as usize;
        let y = ((instruction & 0x00F0) >> 4) as usize;
        let n = (instruction & 0x000F) as u8;
        let nn = (instruction & 0x00FF) as u8;
        let nnn = instruction & 0x0FFF;

        match (instruction & 0xF000) >> 12 {
            0x0 => Instruction::I00E0,
            0x1 => Instruction::I1NNN(nnn),
            0x2 => {
                todo!()
            }
            0x3 => {
                todo!()
            }
            0x4 => {
                todo!()
            }
            0x5 => {
                todo!()
            }
            0x6 => Instruction::I6XNN(x, nn),
            0x7 => Instruction::I7XNN(x, nn),
            0x8 => {
                todo!()
            }
            0x9 => {
                todo!()
            }
            0xA => Instruction::IANNN(nnn),
            0xB => {
                todo!()
            }
            0xC => {
                todo!()
            }
            0xD => Instruction::IDXYN(x, y, n),
            0xE => {
                todo!()
            }
            0xF => {
                todo!()
            }
            _ => unreachable!(),
        }
    }

    pub fn execute(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::I00E0 => {
                // Clears screen
                for i in &mut self.memory[SCREEN_START..(SCREEN_END + 1)] {
                    *i = 0;
                }
            }
            Instruction::I1NNN(nnn) => {
                self.pc = nnn as usize;
            }
            Instruction::I6XNN(x, nn) => {
                self.register_v[x] = nn;
            }
            Instruction::I7XNN(x, nn) => {
                self.register_v[x] = self.register_v[x].wrapping_add(nn);
            }
            Instruction::IANNN(nnn) => {
                self.register_i = nnn as usize;
            }
            Instruction::IDXYN(x, y, n) => {
                self.draw_screen(x, y, n);
            }
        }
    }

    fn draw_screen(&mut self, x: usize, y: usize, n: u8) {
        let coord_x = (self.register_v[x] % 64) as usize;
        let coord_y = (self.register_v[y] % 32) as usize;
        let offset = coord_x % 8;
        *self.flag_mut() = 0;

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
                *self.flag_mut() = 1;
            }

            self.memory[index] ^= first_byte_sprite;

            if offset > 0 && index < SCREEN_END {
                let second_byte = self.memory[index + 1];
                let second_byte_sprite = sprite << (8 - offset);

                if second_byte & second_byte_sprite != 0 {
                    *self.flag_mut() = 1;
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
    fn flag_mut(&mut self) -> &mut u8 {
        &mut self.register_v[0xF]
    }

    #[inline]
    fn flag(&self) -> u8 {
        self.register_v[0xF]
    }
}
