use std::{
    env::args,
    fs::File,
    io::Read,
    sync::mpsc::{self},
    thread,
    time::{Duration, Instant},
};

use chip8::{chip8::Chip8, display::Renderer};
use sdl3::event::Event;

const TARGET_FPS: f64 = 144.0;
const FRAME_TIME: f64 = 1.0 / TARGET_FPS;
fn main() {
    // TODO proper arg parsing and config file
    let mut args = args();
    let _ = args.next();
    let path = args.next().unwrap();
    let mut buf = Vec::new();
    File::open(path).unwrap().read_to_end(&mut buf).unwrap();
    let mut c8 = Chip8::new(buf);
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        loop {
            let start = Instant::now();
            let instruction = c8.fetch_and_decode();
            let should_render = instruction.should_render();
            c8.execute(instruction);

            let msg = if should_render {
                let buf = Box::new(c8.display().to_owned());
                Some(buf)
            } else {
                None
            };

            let send = tx.send(msg);

            if send.is_err() {
                return;
            }

            let end = Instant::now();
            let elapsed = end - start;
            if !elapsed.is_zero() {
                thread::sleep(Duration::from_secs_f64(FRAME_TIME) - elapsed);
            }
        }
    });

    let mut event_handler = sdl3::init().unwrap().event_pump().unwrap();
    let mut renderer = Renderer::new();

    while let Ok(msg) = rx.recv() {
        if let Some(buf) = msg {
            renderer.draw(&buf);
        }

        for event in event_handler.poll_iter() {
            if let Event::Quit { timestamp: _ } = event {
                return;
            }
        }
    }
}
