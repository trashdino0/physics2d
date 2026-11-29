//! Rendering adapter. This is the only file (besides main) that knows about
//! macroquad. Replacing it with a wgpu renderer does not touch the physics.

use macroquad::prelude::*;

use crate::physics::{Vec2 as P2, World};

const BACKGROUND: Color = Color::new(0.055, 0.06, 0.08, 1.0);
const GRID: Color = Color::new(0.10, 0.11, 0.15, 1.0);
const HUD: Color = Color::new(0.75, 0.78, 0.85, 1.0);

pub fn draw(world: &World, drag_start: Option<P2>, mouse: P2, paused: bool) {
    clear_background(BACKGROUND);

    let bounds = world.bounds();
    draw_grid(bounds);

    draw_rectangle_lines(
        bounds.min.x,
        bounds.min.y,
        bounds.width(),
        bounds.height(),
        2.0,
        Color::new(0.25, 0.28, 0.35, 1.0),
    );

    for body in world.bodies() {
        let color = Color::new(body.color[0], body.color[1], body.color[2], body.color[3]);
        let outline = Color::new(
            (body.color[0] * 0.55).max(0.0),
            (body.color[1] * 0.55).max(0.0),
            (body.color[2] * 0.55).max(0.0),
            1.0,
        );
        draw_circle(body.position.x, body.position.y, body.radius, color);
        draw_circle_lines(body.position.x, body.position.y, body.radius, 1.5, outline);
    }

    if let Some(start) = drag_start {
        draw_line(start.x, start.y, mouse.x, mouse.y, 3.0, Color::new(0.95, 0.80, 0.35, 0.9));
        draw_circle_lines(start.x, start.y, 6.0, 2.0, Color::new(0.95, 0.80, 0.35, 0.9));
    }

    draw_text("drag to fling a circle", 18.0, 28.0, 22.0, HUD);
    draw_text(
        &format!("bodies: {}", world.bodies().len()),
        18.0,
        54.0,
        20.0,
        HUD,
    );
    draw_text(
        &format!("fps: {:.0}", get_fps()),
        bounds.max.x - 120.0,
        28.0,
        20.0,
        HUD,
    );
    if paused {
        draw_text(
            "PAUSED (space)",
            bounds.max.x * 0.5 - 90.0,
            bounds.max.y * 0.5,
            32.0,
            Color::new(0.95, 0.80, 0.35, 1.0),
        );
    }
}

fn draw_grid(bounds: crate::physics::Bounds) {
    let step = 64.0;
    let mut x = bounds.min.x;
    while x < bounds.max.x {
        draw_line(x, bounds.min.y, x, bounds.max.y, 1.0, GRID);
        x += step;
    }
    let mut y = bounds.min.y;
    while y < bounds.max.y {
        draw_line(bounds.min.x, y, bounds.max.x, y, 1.0, GRID);
        y += step;
    }
}
