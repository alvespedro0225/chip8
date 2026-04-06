use std::{
    env::args,
    fs::File,
    io::Read,
    thread,
    time::{Duration, Instant},
};

use chip8::{
    audio::AudioControllerSdl,
    chip8::Chip8,
    display::Renderer,
    keyboard::{KeyAction, Keymap},
};
use color_eyre::eyre::Result;
use sdl3::event::Event;

const INSTRUCTIONS_PER_SECOND: f64 = 700.0;
const TIME_PER_INSTRUCTION: f64 = 1.0 / INSTRUCTIONS_PER_SECOND;
fn main() -> Result<()> {
    // TODO proper arg parsing and config file
    let mut args = args();
    let _ = args.next();
    let path = args.next().unwrap();
    let mut buf = Vec::new();
    File::open(path).unwrap().read_to_end(&mut buf).unwrap();
    let context = sdl3::init().unwrap();

    let mut pump = context.event_pump().unwrap();
    let keymap = Keymap::default();
    let mut c8 = Chip8::new(buf, None, AudioControllerSdl::new(&context)?);
    let mut renderer = Renderer::new(&context);

    loop {
        let start = Instant::now();
        let render = c8.update();
        if render {
            renderer.draw(c8.display());
        }

        for event in pump.poll_iter() {
            match event {
                Event::Quit { timestamp: _ } => return Ok(()),
                Event::KeyDown {
                    timestamp: _,
                    window_id: _,
                    keycode: _,
                    scancode: Some(code),
                    keymod: _,
                    repeat: _,
                    which: _,
                    raw: _,
                } => {
                    if let Some(action) = keymap.get(&code) {
                        match action {
                            KeyAction::Pause => {
                                c8.toggle_pause();
                            }
                            KeyAction::Mute => c8.toggle_mute(),
                            KeyAction::Reset => c8.reset(),
                            KeyAction::Chip8Key(key) => c8.press_key(key),
                        }
                    }
                }
                Event::KeyUp {
                    timestamp: _,
                    window_id: _,
                    keycode: _,
                    scancode: Some(code),
                    keymod: _,
                    repeat: _,
                    which: _,
                    raw: _,
                } => {
                    if let Some(action) = keymap.get(&code) {
                        match action {
                            KeyAction::Reset | KeyAction::Mute | KeyAction::Pause => {}
                            KeyAction::Chip8Key(key) => c8.release_key(key),
                        }
                    }
                }
                _ => {}
            }
        }

        let end = Instant::now();
        let elapsed = end.saturating_duration_since(start);
        let time = Duration::from_secs_f64(TIME_PER_INSTRUCTION).saturating_sub(elapsed);
        thread::sleep(time);
    }
}
