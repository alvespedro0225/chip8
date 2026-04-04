use std::{
    cell::RefCell,
    env::args,
    fs::File,
    io::Read,
    rc::Rc,
    thread,
    time::{Duration, Instant},
};

use chip8::{
    chip8::{Chip8, SdlKeyboard},
    display::Renderer,
};
use sdl3::event::Event;

const TARGET_FPS: f64 = 800.0;
const FRAME_TIME: f64 = 1.0 / TARGET_FPS;
fn main() {
    // TODO proper arg parsing and config file
    let mut args = args();
    let _ = args.next();
    let path = args.next().unwrap();
    let mut buf = Vec::new();
    File::open(path).unwrap().read_to_end(&mut buf).unwrap();
    let context = sdl3::init().unwrap();
    let pump = Rc::new(RefCell::new(context.event_pump().unwrap()));
    let mut renderer = Renderer::new(context);
    let mut c8 = Chip8::new(buf, SdlKeyboard::new(pump.clone()), None, None);

    loop {
        let start = Instant::now();
        let render = c8.update();

        for event in pump.borrow_mut().poll_iter() {
            if let Event::Quit { timestamp: _ } = event {
                return;
            }
        }

        if render {
            renderer.draw(c8.display());
        }

        let end = Instant::now();
        let elapsed = end.saturating_duration_since(start);
        if !elapsed.is_zero() {
            thread::sleep(Duration::from_secs_f64(FRAME_TIME).saturating_sub(elapsed));
        }
    }
}
