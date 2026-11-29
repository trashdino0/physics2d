mod physics;
mod render;

use macroquad::prelude::*;
use physics::{Body, Bounds, Vec2 as P2, World};

const FIXED_DT: f32 = 1.0 / 120.0;
const MAX_STEPS_PER_FRAME: usize = 8;

const PALETTE: [[f32; 4]; 6] = [
    [0.95, 0.42, 0.36, 1.0],
    [0.96, 0.74, 0.30, 1.0],
    [0.40, 0.80, 0.55, 1.0],
    [0.38, 0.68, 0.95, 1.0],
    [0.72, 0.52, 0.95, 1.0],
    [0.95, 0.55, 0.75, 1.0],
];

fn window_conf() -> Conf {
    Conf {
        window_title: "physics2d — phase 1".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut world = World::new(Bounds::new(0.0, 0.0, screen_width(), screen_height()));
    let mut rng = Rng::new(0xCAFE_F00D);
    seed_world(&mut world, &mut rng);

    let mut accumulator = 0.0;
    let mut paused = false;
    let mut drag_start: Option<P2> = None;

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::R) {
            world.clear();
            seed_world(&mut world, &mut rng);
        }
        if is_key_pressed(KeyCode::Space) {
            paused = !paused;
        }

        let bounds = Bounds::new(0.0, 0.0, screen_width(), screen_height());
        world.set_bounds(bounds);

        let mouse = {
            let (x, y) = mouse_position();
            P2::new(x, y)
        };

        if is_mouse_button_pressed(MouseButton::Left) {
            drag_start = Some(mouse);
        }

        if is_mouse_button_released(MouseButton::Left) {
            if let Some(start) = drag_start.take() {
                let launch = (start - mouse) * 5.0;
                let radius = rng.range(8.0, 22.0);
                let color = PALETTE[(rng.next_u32() as usize) % PALETTE.len()];
                let mut body = Body::circle(start.x, start.y, radius);
                body.velocity = launch;
                body.color = color;
                world.add_body(body);
            }
        }

        if !paused {
            let frame_time = get_frame_time().min(0.1);
            accumulator += frame_time;
            let mut steps = 0;
            while accumulator >= FIXED_DT && steps < MAX_STEPS_PER_FRAME {
                world.step(FIXED_DT);
                accumulator -= FIXED_DT;
                steps += 1;
            }
            if steps == MAX_STEPS_PER_FRAME {
                // Drop backlog rather than spiral after a stall.
                accumulator = 0.0;
            }
        }

        render::draw(&world, drag_start, mouse, paused);
        next_frame().await;
    }
}

fn seed_world(world: &mut World, rng: &mut Rng) {
    let width = screen_width();
    for row in 0..5 {
        for column in 0..9 {
            let x = width * 0.5 + (column as f32 - 4.0) * 52.0 + rng.range(-8.0, 8.0);
            let y = 90.0 + row as f32 * 56.0;
            let radius = rng.range(10.0, 18.0);
            let mut body = Body::circle(x, y, radius);
            body.color = PALETTE[(rng.next_u32() as usize) % PALETTE.len()];
            world.add_body(body);
        }
    }
}

/// Tiny xorshift so the engine and demo stay dependency-free.
struct Rng(u32);

impl Rng {
    fn new(seed: u32) -> Self {
        Self(seed | 1)
    }

    fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    fn next_f32(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.next_f32()
    }
}
