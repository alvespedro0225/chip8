use std::array;

use color_eyre::Result;
use sdl3::{
    Sdl,
    audio::{AudioCallback, AudioFormat, AudioSpec, AudioStream, AudioStreamWithCallback},
};

const SAMPLE_RATE: usize = 44_100;
const FREQUENCY: usize = 350;
const AMPLITUDE: i16 = 5_000;

pub trait AudioController {
    fn play(&mut self) -> Result<()>;
    fn pause(&mut self) -> Result<()>;
}

pub struct AudioControllerSdl {
    device: AudioStreamWithCallback<BeepCb>,
}

impl AudioControllerSdl {
    pub fn new(context: &Sdl) -> Result<Self> {
        let audio = context.audio()?;
        let spec = AudioSpec::new(
            Some(SAMPLE_RATE as i32),
            Some(1),
            Some(AudioFormat::s16_sys()),
        );
        Ok(Self {
            device: audio.open_playback_stream(&spec, BeepCb::new())?,
        })
    }
}

impl AudioController for AudioControllerSdl {
    fn play(&mut self) -> Result<()> {
        Ok(self.device.resume()?)
    }

    fn pause(&mut self) -> Result<()> {
        Ok(self.device.pause()?)
    }
}

struct BeepCb {
    buf: [i16; SAMPLE_RATE / 8],
    cur: usize,
}

impl BeepCb {
    // Generates square wave
    // Inspired from https://github.com/vajradevam/chip8
    pub fn new() -> Self {
        let mut wave_phase = 0.0;
        let buf = array::from_fn(|_| {
            let val = if wave_phase < 0.5 {
                AMPLITUDE
            } else {
                -AMPLITUDE
            };
            wave_phase += FREQUENCY as f64 / SAMPLE_RATE as f64;
            if wave_phase >= 1.0 {
                wave_phase -= 1.0;
            }
            val
        });
        Self { buf, cur: 0 }
    }
}

impl AudioCallback<i16> for BeepCb {
    fn callback(&mut self, stream: &mut AudioStream, requested: i32) {
        let last_idx = self.buf.len() - 1;
        if self.cur > last_idx {
            stream.pause().unwrap();
            self.cur = 0;
            return;
        }

        let requested = requested as usize;
        let end = (self.cur + requested).min(last_idx + 1);
        stream.put_data_i16(&self.buf[self.cur..end]).unwrap();
        self.cur = self.cur.saturating_add(requested).min(last_idx + 1);
    }
}
