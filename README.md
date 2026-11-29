# physics2d

A from-scratch 2D rigid-body physics engine in Rust, with a macroquad demo.
Phase 1: circles, walls, impulse-based collision response, friction, and a
slingshot sandbox.

## Why this shape

- `src/physics/` has **zero graphics dependencies**. It is a pure library:
  `World::step(dt)` in, bodies out.
- `src/render.rs` is the only file (besides `main.rs`) that imports macroquad.
- Swapping macroquad for `wgpu` later means replacing `render.rs` and the
  draw call in `main.rs`. The engine and its tests do not change.

## Run

This machine already has rustup plus the `stable-x86_64-pc-windows-gnu`
toolchain and WinLibs (there are no MSVC build tools installed, so the GNU
toolchain is pinned in `rust-toolchain.toml`). Open a **new** terminal so PATH
is current, then:

```powershell
cd rust\physics2d
cargo run --release
```

First build downloads macroquad, so give it a minute. The release binary lands
at `target\release\physics2d.exe`.

## Controls

- **Drag + release** — slingshot a new circle
- **R** — reset the scene
- **Space** — pause
- **Esc** — quit

## What phase 1 actually does

- Fixed timestep (120 Hz) with an accumulator; no variable-dt physics.
- Semi-implicit Euler integration.
- Circle-vs-circle collision detection, normal impulse with restitution,
  Coulomb-ish friction, and position correction (Baumgarte-style slop).
- Circle-vs-world-bounds collisions.
- Restitution threshold so resting bodies stop jittering.
- 6 solver iterations per step for stability.

O(n²) broad phase on purpose — it is fine at a few hundred bodies and is the
first thing to replace in phase 3.

## Tests

```powershell
cargo test
```

The tests cover gravity integration, separation after overlap, momentum
conservation in an elastic head-on collision, and wall containment.

## Roadmap

- [x] Phase 1 — circles, walls, impulses, slingshot demo
- [ ] Phase 2 — convex polygons, rotation, SAT, contact manifolds
- [ ] Phase 3 — broad phase (sweep & prune), sleeping, joints
- [ ] Phase 4 — WASM build + browser demo, then a wgpu renderer
- [ ] Phase 5 — soft bodies (XPBD rope/cloth), destruction demo

## Design notes

- Mass uses a constant density (`π r² · 0.005`), so bigger circles are heavier.
- Position correction runs before the velocity check, so deep overlaps resolve
  even when bodies are already separating.
- `Body::color` is plain `[f32; 4]` rather than a macroquad `Color`, which keeps
  the physics crate renderer-agnostic.
