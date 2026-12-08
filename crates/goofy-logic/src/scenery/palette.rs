//! The colours of each environment, and what grows in it.

use super::noise::to_linear;

/// Red, green, blue.
pub type Rgb = [f64; 3];

/// The game's environments (the mod adds the Riviera). The numbers are the ones `apex-scenery.js` passes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Environment {
    Summer,
    Winter,
    Desert,
    Riviera,
}

impl Environment {
    /// 0 summer, 1 winter, 2 desert, 3 Riviera; anything else is taken for summer.
    pub fn from_index(index: i32) -> Self {
        match index {
            1 => Environment::Winter,
            2 => Environment::Desert,
            3 => Environment::Riviera,
            _ => Environment::Summer,
        }
    }
}

/// The Riviera's own colours (the Mediterranean coast).
pub struct RivieraColors {
    pub sea: Rgb,
    pub sand: Rgb,
    pub pine: [Rgb; 2],
    pub cypress: Rgb,
    pub trunk: Rgb,
    pub walls: [Rgb; 5],
    pub tiles: Rgb,
    pub window: Rgb,
    pub hull: Rgb,
    pub deck: Rgb,
    pub frond: Rgb,
}

/// What stands on the foothills.
pub enum Props {
    /// Pine forests: three tiers of foliage on a trunk.
    Forest { foliage: [Rgb; 3], trunk: Rgb },
    /// Boulders.
    Boulders { boulder: Rgb },
    /// Villages, umbrella pines, cypresses, palm trees and yachts.
    Riviera(Box<RivieraColors>),
}

/// Display (sRGB) colours of an environment. The plain's own colour is the game's ground colour: slopes blend into it.
pub struct Palette {
    /// Share of the ground colour kept where the grass is patchy.
    pub patch: f64,
    pub rock: Rgb,
    pub high: Rgb,
    pub snow: Rgb,
    /// Bands of rock by altitude (desert, Riviera).
    pub strata: Option<[Rgb; 3]>,
    pub props: Props,
}

impl Palette {
    pub fn of(environment: Environment) -> Self {
        match environment {
            Environment::Summer => Palette {
                patch: 0.82,
                rock: [0.47, 0.45, 0.40],
                high: [0.60, 0.59, 0.56],
                snow: [0.93, 0.95, 0.98],
                strata: None,
                props: Props::Forest { foliage: [[0.13, 0.33, 0.18], [0.16, 0.38, 0.20], [0.20, 0.43, 0.22]], trunk: [0.30, 0.21, 0.14] },
            },
            Environment::Winter => Palette {
                patch: 0.94,
                rock: [0.40, 0.45, 0.55],
                high: [0.86, 0.90, 0.96],
                snow: [0.96, 0.98, 1.0],
                strata: None,
                props: Props::Forest { foliage: [[0.16, 0.30, 0.27], [0.19, 0.34, 0.30], [0.93, 0.96, 1.0]], trunk: [0.26, 0.20, 0.17] },
            },
            Environment::Desert => Palette {
                patch: 0.92,
                rock: [0.70, 0.41, 0.26],
                high: [0.84, 0.62, 0.42],
                snow: [0.92, 0.78, 0.58],
                strata: Some([[0.74, 0.44, 0.27], [0.62, 0.34, 0.22], [0.80, 0.52, 0.32]]),
                props: Props::Boulders { boulder: [0.66, 0.44, 0.30] },
            },
            Environment::Riviera => Palette {
                patch: 0.88,
                rock: [0.58, 0.55, 0.49],
                high: [0.55, 0.53, 0.47],
                snow: [0.62, 0.60, 0.54],
                strata: Some([[0.60, 0.48, 0.36], [0.53, 0.42, 0.32], [0.64, 0.54, 0.42]]),
                props: Props::Riviera(Box::new(RivieraColors {
                    sea: [0.26, 0.48, 0.64],
                    sand: [0.74, 0.67, 0.52],
                    pine: [[0.20, 0.32, 0.16], [0.24, 0.36, 0.17]],
                    cypress: [0.13, 0.24, 0.13],
                    trunk: [0.42, 0.31, 0.22],
                    walls: [[0.97, 0.92, 0.80], [0.95, 0.80, 0.70], [0.96, 0.88, 0.62], [0.99, 0.97, 0.93], [0.90, 0.72, 0.52]],
                    tiles: [0.78, 0.40, 0.26],
                    window: [0.25, 0.40, 0.62],
                    hull: [0.97, 0.97, 0.97],
                    deck: [0.80, 0.66, 0.48],
                    frond: [0.34, 0.55, 0.25],
                })),
            },
        }
    }
}

/// Display colours to vertex colours: the material multiplies them by its own colour (the ground's), so each one is
/// divided by it after the conversion to linear.
#[derive(Clone, Copy)]
pub struct Tint {
    base: Rgb,
}

impl Tint {
    /// `base`: the material's colour (linear).
    pub fn new(base: Rgb) -> Self {
        Tint { base }
    }

    /// The vertex colour that shows `c` on the material.
    pub fn apply(&self, c: Rgb) -> Rgb {
        [to_linear(c[0]) / self.base[0], to_linear(c[1]) / self.base[1], to_linear(c[2]) / self.base[2]]
    }

    /// The vertex colour of the ground itself.
    pub fn ground() -> Rgb {
        [1.0, 1.0, 1.0]
    }
}
