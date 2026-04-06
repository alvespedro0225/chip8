use std::{
    env::args,
    fs::File,
    io::Read,
    process, thread,
    time::{Duration, Instant},
};

use chip8::{
    ConvertError,
    audio::AudioControllerSdl,
    chip8::{
        Chip8,
        quirk::{Quirk, Quirks},
    },
    display::Renderer,
    keyboard::{KeyAction, Keymap},
};
use color_eyre::eyre::Result;
use config::Config;
use sdl3::{event::Event, keyboard::Scancode};

const HELP: &str = "Usage: chip8 {path/to/rom}";

const IPS_DEFAULT: f64 = 700.0;
fn main() -> Result<()> {
    let args: Vec<_> = args().collect();

    if args.len() != 2 {
        println!("{HELP}");
        process::exit(1);
    }

    match args[1].as_str() {
        "--help" | "-h" => {
            println!("{HELP}");
            return Ok(());
        }
        _ => {}
    }

    let mut buf = Vec::new();
    File::open(&args[1])?.read_to_end(&mut buf)?;
    let context = sdl3::init()?;
    let mut pump = context.event_pump()?;
    let (quirks, keymap, time_per_instruction) = resolve_settings()?;
    let mut c8 = Chip8::new(buf, quirks, AudioControllerSdl::new(&context)?);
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
        let time = Duration::from_secs_f64(time_per_instruction).saturating_sub(elapsed);
        thread::sleep(time);
    }
}

fn resolve_settings() -> Result<(Quirks, Keymap, f64)> {
    let config = Config::builder()
        .add_source(config::File::with_name("config"))
        .build();

    if let Ok(config) = config {
        let mut quirks = Quirks::default();

        if let Ok(config) = config.get_table("Quirks") {
            let mut quirk_bitflag = 0;
            for (key, val) in config.into_iter() {
                let quirk_str = key.to_lowercase();
                let set = val.into_bool()?;

                let quirk = Quirk::try_from(quirk_str)? as u8;

                if set {
                    quirk_bitflag |= quirk;
                } else {
                    quirk_bitflag &= !quirk;
                }
            }
            quirks = Quirks::new(quirk_bitflag);
        }

        let mut actions = Vec::new();

        if let Ok(keys) = config.get_table("Keys") {
            for (action, key) in keys {
                let action = KeyAction::try_from(action)?;
                let key = key.into_string()?;
                let code = Scancode::from_name(key.as_str()).unwrap_or(Scancode::Unknown);

                if let Scancode::Unknown = code {
                    Err(ConvertError::UnknownScancode(key))?;
                }

                actions.push((code, action));
            }
        }

        let mut ips = IPS_DEFAULT;
        if let Ok(i) = config.get_int("ips") {
            ips = i as f64;
        }

        Ok((quirks, Keymap::new(&actions), 1.0 / ips))
    } else {
        Ok((Quirks::default(), Keymap::default(), 1.0 / IPS_DEFAULT))
    }
}
