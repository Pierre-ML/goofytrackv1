//! The mod's calculation logic, compiled to WebAssembly.
//!
//! The ports of `game/mod/apex-collide.js`, `apex-sand.js`, `apex-endurance.js` and `apex-gearbox.js` live here. The
//! module is loaded by `game/mod/apex-logic.js`, in the page and in the physics worker. The results must stay
//! identical to the JavaScript ones, bit for bit (replays and records depend on them): the maths go through
//! [`js`], which calls the engine's own `Math.*` when compiled to wasm.

pub mod js;
pub mod collide;
pub mod sand;
pub mod endurance;
pub mod gearbox;
pub mod scenery;
