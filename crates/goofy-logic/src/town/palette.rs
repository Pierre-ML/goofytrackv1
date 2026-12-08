//! The colours of apex-town.js (display sRGB).

use super::maths::Col;

pub const FLOOR: Col = [0.60, 0.58, 0.54];
pub const STREET: Col = [0.40, 0.40, 0.42];
pub const SQUARE: Col = [0.78, 0.74, 0.67];
pub const PARK: Col = [0.44, 0.59, 0.33];
pub const MEADOW: Col = [0.47, 0.60, 0.35];
pub const WOOD_FLOOR: Col = [0.24, 0.38, 0.22];
pub const WATER: Col = [0.30, 0.47, 0.55];
pub const RAIL: Col = [0.42, 0.38, 0.35];
pub const FOREST: [Col; 3] = [[0.20, 0.36, 0.20], [0.24, 0.41, 0.22], [0.17, 0.32, 0.19]];
pub const FLAT_ROOF: Col = [0.52, 0.52, 0.53];
pub const SLATE: Col = [0.30, 0.32, 0.37];
pub const COPPER: Col = [0.42, 0.56, 0.50];
pub const WINDOW: Col = [0.22, 0.29, 0.40];
pub const GLASS: Col = [0.16, 0.20, 0.26];
pub const STONE: Col = [0.80, 0.70, 0.54];
pub const PALE_STONE: Col = [0.84, 0.79, 0.66];
pub const PINK_STONE: Col = [0.76, 0.56, 0.49];
pub const VOSGES: Col = [0.62, 0.43, 0.39];
pub const CASTLE: Col = [0.86, 0.82, 0.72];
pub const CASTLE_ROOF: Col = [0.44, 0.26, 0.21];
pub const WHITE: Col = [0.72, 0.73, 0.75];
pub const IRON: Col = [0.50, 0.57, 0.57];
pub const ROCK: Col = [0.62, 0.59, 0.54];
pub const ROCK_DARK: Col = [0.52, 0.50, 0.46];
pub const SNOW: Col = [0.93, 0.95, 0.98];
pub const SCREE: Col = [0.58, 0.56, 0.52];
pub const TRUNK: Col = [0.42, 0.32, 0.24];
pub const LEAVES: [Col; 4] = [[0.27, 0.47, 0.24], [0.33, 0.54, 0.27], [0.39, 0.58, 0.29], [0.24, 0.42, 0.24]];
pub const START_LINE: Col = [0.92, 0.92, 0.92];
pub const CHECKPOINT: Col = [0.95, 0.72, 0.10];
pub const BLACK: Col = [0.07, 0.07, 0.08];
pub const STAND_FRAME: Col = [0.58, 0.60, 0.63];
pub const SEATS: [Col; 2] = [[0.70, 0.16, 0.16], [0.80, 0.22, 0.20]];
/// The glazed tiles of Burgundy: green, ochre, black and red, laid in bands.
pub const GLAZED: [Col; 4] = [[0.20, 0.42, 0.26], [0.84, 0.66, 0.22], [0.12, 0.12, 0.13], [0.62, 0.22, 0.16]];

// detailed fronts (the towns whose style has `rich`)
pub const PANE: Col = [0.25, 0.34, 0.47];
pub const DOOR: Col = [0.30, 0.22, 0.17];
pub const IRONWORK: Col = [0.13, 0.13, 0.14];
pub const ZINC: Col = [0.55, 0.57, 0.60];
pub const CHIMNEY: Col = [0.66, 0.42, 0.34];
pub const LAMP: Col = [0.20, 0.22, 0.22];
pub const LAMP_GLASS: Col = [0.95, 0.92, 0.78];
pub const SHUTTERS: [Col; 5] = [[0.45, 0.55, 0.62], [0.42, 0.52, 0.40], [0.74, 0.72, 0.66], [0.50, 0.30, 0.24], [0.36, 0.42, 0.50]];
pub const SIGNS: [Col; 5] = [[0.55, 0.12, 0.12], [0.15, 0.30, 0.22], [0.14, 0.20, 0.34], [0.80, 0.62, 0.20], [0.30, 0.30, 0.32]];
pub const AWNINGS: [Col; 5] = [[0.62, 0.16, 0.14], [0.18, 0.40, 0.26], [0.85, 0.85, 0.82], [0.20, 0.30, 0.50], [0.75, 0.55, 0.20]];

/// Sheds, shops and modern blocks, anywhere.
pub const PLAIN: [Col; 3] = [[0.74, 0.73, 0.70], [0.68, 0.69, 0.70], [0.78, 0.76, 0.70]];
