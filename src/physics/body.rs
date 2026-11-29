use super::math::Vec2;

pub const DEFAULT_RESTITUTION: f32 = 0.35;
pub const DEFAULT_FRICTION: f32 = 0.25;
const DENSITY: f32 = 0.005;

/// A rigid body. Phase 1 only supports circles (translation-only), but the
/// struct is shaped so rotation and polygons can be added without breaking
/// the renderer or the world loop.
#[derive(Clone, Debug)]
pub struct Body {
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f32,
    // Public data even though the demo doesn't read it yet.
    #[allow(dead_code)]
    pub mass: f32,
    pub inv_mass: f32,
    pub restitution: f32,
    pub friction: f32,
    /// Render-only tint, kept as plain data so the physics module stays
    /// independent of any graphics crate.
    pub color: [f32; 4],
}

impl Body {
    pub fn circle(x: f32, y: f32, radius: f32) -> Self {
        let mass = std::f32::consts::PI * radius * radius * DENSITY;
        let inv_mass = if mass > 0.0 { 1.0 / mass } else { 0.0 };
        Self {
            position: Vec2::new(x, y),
            velocity: Vec2::ZERO,
            radius,
            mass,
            inv_mass,
            restitution: DEFAULT_RESTITUTION,
            friction: DEFAULT_FRICTION,
            color: [0.85, 0.85, 0.9, 1.0],
        }
    }

    pub fn is_static(&self) -> bool {
        self.inv_mass == 0.0
    }
}
