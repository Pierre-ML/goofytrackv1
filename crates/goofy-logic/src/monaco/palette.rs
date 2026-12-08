//! The colours of the principality (display sRGB; the mesh builder turns them into linear RGB).

use super::maths::Col;

pub const SEA: Col = [0.33, 0.56, 0.71];
pub const PAVEMENT: Col = [0.66, 0.66, 0.66];
pub const SIDEWALK: Col = [0.76, 0.75, 0.72];
pub const PLAZA: Col = [0.80, 0.77, 0.71];
pub const TOWN: Col = [0.72, 0.70, 0.66];
pub const QUAY: Col = [0.80, 0.76, 0.68];
pub const QUAY_WALL: Col = [0.62, 0.59, 0.55];
pub const RETAINING: Col = [0.70, 0.66, 0.59];
pub const LAWN: Col = [0.45, 0.58, 0.33];
pub const GRASS: Col = [0.49, 0.60, 0.35];
pub const MEADOW: Col = [0.42, 0.54, 0.31];
pub const CLIFF: Col = [0.72, 0.60, 0.48];
pub const CLIFF_DARK: Col = [0.63, 0.52, 0.42];
pub const ROCK: Col = [0.58, 0.56, 0.53];
pub const ROCK_DARK: Col = [0.50, 0.48, 0.46];
pub const SUMMIT: Col = [0.63, 0.62, 0.58];
pub const ASPHALT: Col = [0.33, 0.33, 0.34];

pub const WHITE: Col = [0.95, 0.95, 0.94];
pub const CREAM: Col = [0.97, 0.93, 0.84];
pub const PINK: Col = [0.96, 0.80, 0.73];
pub const SALMON: Col = [0.93, 0.70, 0.60];
pub const YELLOW: Col = [0.97, 0.84, 0.42];
pub const LEMON: Col = [0.96, 0.91, 0.62];
pub const ICE: Col = [0.82, 0.87, 0.93];
pub const SAND: Col = [0.91, 0.82, 0.67];
pub const OCHRE: Col = [0.92, 0.72, 0.45];

pub const WINDOW: Col = [0.27, 0.45, 0.72];
pub const WINDOW_DARK: Col = [0.19, 0.29, 0.50];
pub const FRAME: Col = [0.97, 0.97, 0.97];
pub const SHUTTER: Col = [0.30, 0.50, 0.40];
pub const ROOF: Col = [0.74, 0.74, 0.73];
pub const CROWN: Col = [0.29, 0.21, 0.17];
pub const CROWN_ROOF: Col = [0.55, 0.41, 0.31];
pub const POOL: Col = [0.38, 0.72, 0.92];
pub const TILES: Col = [0.78, 0.40, 0.26];
pub const AC: Col = [0.62, 0.66, 0.70];
pub const CASINO: Col = [0.93, 0.83, 0.58];
pub const CASINO_TRIM: Col = [0.98, 0.95, 0.85];
pub const CASINO_ROOF: Col = [0.50, 0.66, 0.80];
pub const GOLD: Col = [0.85, 0.68, 0.30];
pub const STAND_FRAME: Col = [0.60, 0.62, 0.65];
pub const SEATS: [Col; 2] = [[0.17, 0.33, 0.76], [0.22, 0.40, 0.86]];
pub const PIT_RED: Col = [0.84, 0.22, 0.18];
pub const BRIDGE_GREEN: Col = [0.20, 0.62, 0.25];
pub const HULL: Col = [0.97, 0.97, 0.97];
pub const DECK: Col = [0.82, 0.68, 0.50];
pub const STRIPE: Col = [0.16, 0.26, 0.50];
pub const GLASS_DARK: Col = [0.30, 0.33, 0.38];
pub const PONTOON: Col = [0.80, 0.70, 0.55];
pub const TRUNK: Col = [0.50, 0.38, 0.27];
pub const FROND: [Col; 2] = [[0.32, 0.52, 0.25], [0.38, 0.57, 0.28]];
pub const LEAVES: [Col; 4] = [[0.30, 0.50, 0.25], [0.35, 0.56, 0.28], [0.42, 0.59, 0.30], [0.26, 0.44, 0.23]];
pub const BOULDER: [Col; 3] = [[0.87, 0.71, 0.60], [0.80, 0.64, 0.53], [0.91, 0.77, 0.66]];
pub const LAMP: Col = [1.0, 0.93, 0.72];
pub const TUNNEL: Col = [0.46, 0.46, 0.48];
pub const FENCE: Col = [0.56, 0.58, 0.61];
pub const PALACE: Col = [0.94, 0.84, 0.66];
pub const CATHEDRAL: Col = [0.93, 0.90, 0.82];
pub const LIGHT: Col = [0.95, 0.30, 0.25];

/// The paint on the road.
pub const LINE_START: Col = [0.96, 0.96, 0.96];
pub const LINE_CHECKPOINT: Col = [0.89, 0.75, 0.13];
