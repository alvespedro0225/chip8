use sdl3::{
    Sdl,
    pixels::Color,
    render::{Canvas, FPoint},
    sys::render::SDL_LOGICAL_PRESENTATION_LETTERBOX,
    video::Window,
};

use crate::chip8::{SCREEN_H, SCREEN_W};

pub struct Renderer {
    canvas: Canvas<Window>,
    points: Vec<FPoint>,
}

impl Renderer {
    pub fn new(context: &Sdl) -> Self {
        let video = context.video().unwrap();
        let mut canvas = video
            .window("Chip8", SCREEN_W * 10, SCREEN_H * 10)
            .position_centered()
            .build()
            .unwrap()
            .into_canvas();
        canvas.set_draw_color(Color::BLACK);
        canvas.clear();
        canvas.present();

        Self {
            canvas,
            points: Vec::new(),
        }
    }

    pub fn draw(&mut self, buf: &[u8]) {
        self.points.clear();

        buf.iter().enumerate().for_each(|(idx, cur)| {
            // Each pixel corresponds to a bit, so it's
            // necessary to unroll the byte
            for i in 0..8 {
                if (cur >> (7 - i) & 1) == 1 {
                    let point = FPoint {
                        x: ((idx % 8) * 8 + i) as f32,
                        y: (idx / 8) as f32,
                    };
                    self.points.push(point);
                }
            }
        });

        self.canvas.set_draw_color(Color::BLACK);
        self.canvas.clear();
        self.canvas.set_draw_color(Color::WHITE);
        self.canvas
            .set_logical_size(SCREEN_W, SCREEN_H, SDL_LOGICAL_PRESENTATION_LETTERBOX)
            .unwrap();
        self.canvas.draw_points(self.points.as_slice()).unwrap();
        self.canvas.present();
    }
}
