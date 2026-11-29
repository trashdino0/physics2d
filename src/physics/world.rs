use super::body::Body;
use super::math::Vec2;

/// Positional correction keeps a tiny overlap so contacts stay warm.
const SLOP: f32 = 0.05;
const CORRECTION_PERCENT: f32 = 0.8;
/// Below this approach speed, treat collisions as inelastic. Prevents jitter.
const RESTITUTION_THRESHOLD: f32 = 20.0;
const SOLVER_ITERATIONS: usize = 6;

#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub min: Vec2,
    pub max: Vec2,
}

impl Bounds {
    pub fn new(min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> Self {
        Self {
            min: Vec2::new(min_x, min_y),
            max: Vec2::new(max_x, max_y),
        }
    }

    pub fn width(&self) -> f32 {
        self.max.x - self.min.x
    }

    pub fn height(&self) -> f32 {
        self.max.y - self.min.y
    }
}

pub struct World {
    bodies: Vec<Body>,
    gravity: Vec2,
    bounds: Bounds,
}

impl World {
    pub fn new(bounds: Bounds) -> Self {
        Self {
            bodies: Vec::new(),
            gravity: Vec2::new(0.0, 1200.0),
            bounds,
        }
    }

    pub fn bodies(&self) -> &[Body] {
        &self.bodies
    }

    pub fn bounds(&self) -> Bounds {
        self.bounds
    }

    pub fn set_bounds(&mut self, bounds: Bounds) {
        self.bounds = bounds;
    }

    #[allow(dead_code)]
    pub fn set_gravity(&mut self, gravity: Vec2) {
        self.gravity = gravity;
    }

    pub fn add_body(&mut self, body: Body) -> usize {
        self.bodies.push(body);
        self.bodies.len() - 1
    }

    pub fn clear(&mut self) {
        self.bodies.clear();
    }

    /// Advance the simulation by one fixed timestep.
    pub fn step(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }

        // 1. Integrate velocity (gravity).
        for body in &mut self.bodies {
            if !body.is_static() {
                body.velocity += self.gravity * dt;
            }
        }

        // 2. Integrate position.
        for body in &mut self.bodies {
            if !body.is_static() {
                body.position += body.velocity * dt;
            }
        }

        // 3. Solve contacts. Multiple iterations keep stacks from sinking.
        for _ in 0..SOLVER_ITERATIONS {
            self.solve_bounds();
            self.solve_contacts();
        }
    }

    fn solve_bounds(&mut self) {
        let bounds = self.bounds;
        for body in &mut self.bodies {
            if body.is_static() {
                continue;
            }

            if body.position.x - body.radius < bounds.min.x {
                body.position.x = bounds.min.x + body.radius;
                if body.velocity.x < 0.0 {
                    body.velocity.x = -body.velocity.x * body.restitution;
                    body.velocity.y *= 1.0 - body.friction;
                }
            }

            if body.position.x + body.radius > bounds.max.x {
                body.position.x = bounds.max.x - body.radius;
                if body.velocity.x > 0.0 {
                    body.velocity.x = -body.velocity.x * body.restitution;
                    body.velocity.y *= 1.0 - body.friction;
                }
            }

            if body.position.y - body.radius < bounds.min.y {
                body.position.y = bounds.min.y + body.radius;
                if body.velocity.y < 0.0 {
                    body.velocity.y = -body.velocity.y * body.restitution;
                    body.velocity.x *= 1.0 - body.friction;
                }
            }

            if body.position.y + body.radius > bounds.max.y {
                body.position.y = bounds.max.y - body.radius;
                if body.velocity.y > 0.0 {
                    let impact = body.velocity.y;
                    body.velocity.y = if impact > RESTITUTION_THRESHOLD {
                        -impact * body.restitution
                    } else {
                        0.0
                    };
                    body.velocity.x *= 1.0 - body.friction;
                }
            }
        }
    }

    fn solve_contacts(&mut self) {
        let count = self.bodies.len();
        for i in 0..count {
            for j in (i + 1)..count {
                let (a, b) = two_mut(&mut self.bodies, i, j);
                resolve_circle_pair(a, b);
            }
        }
    }
}

fn resolve_circle_pair(a: &mut Body, b: &mut Body) {
    if a.inv_mass + b.inv_mass == 0.0 {
        return;
    }

    let delta = b.position - a.position;
    let radius_sum = a.radius + b.radius;
    let dist_sq = delta.length_squared();
    if dist_sq >= radius_sum * radius_sum || dist_sq <= 1e-8 {
        return;
    }

    let distance = dist_sq.sqrt();
    let normal = delta / distance;
    let penetration = radius_sum - distance;

    // Positional correction.
    let inv_sum = a.inv_mass + b.inv_mass;
    let correction = normal * ((penetration - SLOP).max(0.0) / inv_sum * CORRECTION_PERCENT);
    a.position -= correction * a.inv_mass;
    b.position += correction * b.inv_mass;

    // Normal impulse.
    let relative_velocity = b.velocity - a.velocity;
    let velocity_along_normal = relative_velocity.dot(normal);
    if velocity_along_normal > 0.0 {
        return;
    }

    let restitution = if -velocity_along_normal < RESTITUTION_THRESHOLD {
        0.0
    } else {
        a.restitution.min(b.restitution)
    };

    let impulse_magnitude = -(1.0 + restitution) * velocity_along_normal / inv_sum;
    if impulse_magnitude <= 0.0 {
        return;
    }
    let impulse = normal * impulse_magnitude;
    a.velocity -= impulse * a.inv_mass;
    b.velocity += impulse * b.inv_mass;

    // Tangential (friction) impulse.
    let relative_velocity = b.velocity - a.velocity;
    let tangent_velocity = relative_velocity - normal * relative_velocity.dot(normal);
    let tangent_speed = tangent_velocity.length();
    if tangent_speed > 1e-6 {
        let tangent = tangent_velocity / tangent_speed;
        let tangential_impulse = -relative_velocity.dot(tangent) / inv_sum;
        let friction = (a.friction + b.friction) * 0.5;
        let limit = impulse_magnitude * friction;
        let clamped = tangential_impulse.clamp(-limit, limit);
        let friction_impulse = tangent * clamped;
        a.velocity -= friction_impulse * a.inv_mass;
        b.velocity += friction_impulse * b.inv_mass;
    }
}

/// Mutable access to two distinct elements without cloning.
fn two_mut<T>(slice: &mut [T], i: usize, j: usize) -> (&mut T, &mut T) {
    debug_assert!(i < j);
    let (left, right) = slice.split_at_mut(j);
    (&mut left[i], &mut right[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_world() -> World {
        World::new(Bounds::new(-10_000.0, -10_000.0, 10_000.0, 10_000.0))
    }

    #[test]
    fn gravity_integrates_velocity() {
        let mut world = open_world();
        world.set_gravity(Vec2::new(0.0, 100.0));
        let id = world.add_body(Body::circle(0.0, 0.0, 10.0));

        for _ in 0..120 {
            world.step(1.0 / 120.0);
        }

        let velocity = world.bodies()[id].velocity.y;
        assert!((velocity - 100.0).abs() < 0.5, "velocity was {velocity}");
    }

    #[test]
    fn overlapping_circles_separate() {
        let mut world = open_world();
        world.set_gravity(Vec2::ZERO);

        let mut a = Body::circle(0.0, 0.0, 10.0);
        a.velocity = Vec2::new(10.0, 0.0);
        a.restitution = 1.0;
        a.friction = 0.0;

        let mut b = Body::circle(19.0, 0.0, 10.0);
        b.velocity = Vec2::new(-10.0, 0.0);
        b.restitution = 1.0;
        b.friction = 0.0;

        world.add_body(a);
        world.add_body(b);
        world.step(1.0 / 120.0);

        let bodies = world.bodies();
        let distance = (bodies[1].position - bodies[0].position).length();
        assert!(distance > 19.5, "distance after resolve was {distance}");
        assert!(
            bodies[0].velocity.x <= 0.0 && bodies[1].velocity.x >= 0.0,
            "velocities did not separate: {:?} {:?}",
            bodies[0].velocity,
            bodies[1].velocity
        );
    }

    #[test]
    fn momentum_is_conserved_in_head_on_elastic_collision() {
        let mut world = open_world();
        world.set_gravity(Vec2::ZERO);

        let mut a = Body::circle(0.0, 0.0, 10.0);
        a.velocity = Vec2::new(50.0, 0.0);
        a.restitution = 1.0;
        a.friction = 0.0;

        let mut b = Body::circle(19.0, 0.0, 10.0);
        b.velocity = Vec2::new(-50.0, 0.0);
        b.restitution = 1.0;
        b.friction = 0.0;

        let mass = a.mass;
        world.add_body(a);
        world.add_body(b);
        world.step(1.0 / 240.0);

        let bodies = world.bodies();
        let momentum = bodies[0].velocity.x * mass + bodies[1].velocity.x * mass;
        assert!(momentum.abs() < 1.0, "momentum drifted to {momentum}");
    }

    #[test]
    fn bounds_keep_circle_inside() {
        let mut world = World::new(Bounds::new(0.0, 0.0, 100.0, 100.0));
        world.set_gravity(Vec2::ZERO);

        let mut body = Body::circle(10.0, 50.0, 10.0);
        body.velocity = Vec2::new(-500.0, 0.0);
        body.restitution = 1.0;
        world.add_body(body);

        world.step(1.0 / 60.0);

        let body = &world.bodies()[0];
        assert!(body.position.x >= 10.0 - 0.01, "x was {}", body.position.x);
        assert!(body.velocity.x >= 0.0, "vx was {}", body.velocity.x);
    }
}
