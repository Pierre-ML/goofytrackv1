//! The mod's calculation logic, compiled to WebAssembly.
//!
//! The ports of `game/mod/apex-collide.js`, `apex-sand.js`, `apex-endurance.js` and `apex-gearbox.js` live here, with
//! the calculations of the scenery: the mountains of `apex-scenery.js`, the towns of the map circuits of
//! `apex-town.js` and the principality of `apex-monaco.js` (the JavaScript only turns their arrays into three.js
//! meshes). The module is loaded by `game/mod/apex-logic.js`, in the page and in the workers. The results must stay
//! identical to the JavaScript ones, bit for bit (replays and records depend on them): the maths go through
//! [`js`], which calls the engine's own `Math.*` when compiled to wasm.

pub mod js;
#[cfg(not(target_arch = "wasm32"))]
pub mod v8;
pub mod collide;
pub mod sand;
pub mod endurance;
pub mod gearbox;
pub mod scenery;
pub mod town;
pub mod monaco;
#[cfg(not(target_arch = "wasm32"))]
pub mod natif;
