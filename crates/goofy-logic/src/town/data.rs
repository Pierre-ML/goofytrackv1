//! The circuit's json (tracks/<circuit>.json), as apex-town.js reads it, handed over by JavaScript as one flat array of
//! numbers. The layout (every count first, flags are 0 or 1, a string is its length then its char codes, a polygon
//! its number of points then x and z of each):
//!
//! ```text
//! town: string
//! fine: count, then per row: length, the numbers of the row
//! north: flag, x, z
//! buildings: count, then per building: kind (0 none, 1 stand, 2 worship, 3 station, 4 other), levels, height, polygon
//! streets: count, then per street: flag line, [polygon], flag area, [polygon], width
//! water: count, then per water: flag line, [polygon], flag area, [polygon], width, flag y, [y]
//! rails, parks, woods: count, then a polygon each
//! landmarks: count, then per landmark: name: string, kind (0 polygon, 1 point), polygon or x and z
//! relief: flag, then x0, z0, step, cols, rows, scale, startHeight, origin x and z, cos, sin, count of heights, heights
//! terrain: flag, then x0, z0, step, cols, rows, border, count of heights, heights
//! spins: count, then the polygon of each area
//! sand: count, then index, left, right
//! checkpoints: count, then gx, gz; finish: gx, gz
//! grid: flag, then first, gap, side, slots
//! pit: flag, then side, inner, outer, front, count of full, the indices, flag garages, [count, from, to, team],
//!      flag teams, [count, r, g, b]
//! ```

use super::maths::{Col, P2};

/// A cross-section of the road: x, z, height, left and right half widths, and (Forest Speedway) the faces of the barriers.
#[derive(Clone, Copy)]
pub struct Fine {
    pub p: [f64; 7],
    /// the length of the JavaScript row (5 or 7)
    pub len: usize,
}

pub struct Building {
    pub p: Vec<P2>,
    /// 0 none, 1 stand, 2 worship, 3 station, 4 any other
    pub kind: u8,
    pub levels: f64,
    pub height: f64,
}

pub struct Street {
    pub line: Option<Vec<P2>>,
    pub area: Option<Vec<P2>>,
    pub width: f64,
}

pub struct Water {
    pub line: Option<Vec<P2>>,
    pub area: Option<Vec<P2>>,
    pub width: f64,
    pub y: Option<f64>,
}

pub enum Mark {
    Poly(Vec<P2>),
    At(P2),
}

pub struct Relief {
    pub x0: f64,
    pub z0: f64,
    pub step: f64,
    pub cols: f64,
    pub rows: f64,
    pub scale: f64,
    pub start_height: f64,
    pub origin: P2,
    pub cos: f64,
    pub sin: f64,
    pub h: Vec<f64>,
}

pub struct Terrain {
    pub x0: f64,
    pub z0: f64,
    pub step: f64,
    pub cols: f64,
    pub rows: f64,
    pub border: f64,
    pub h: Vec<f64>,
}

pub struct Grid {
    pub first: f64,
    pub gap: f64,
    pub side: f64,
    pub slots: f64,
}

pub struct Pit {
    pub side: f64,
    pub inner: f64,
    pub outer: f64,
    pub front: f64,
    pub full: Vec<usize>,
    /// [from, to, team]
    pub garages: Option<Vec<[f64; 3]>>,
    pub teams: Option<Vec<Col>>,
}

pub struct Data {
    pub town: String,
    pub fine: Vec<Fine>,
    pub north: Option<P2>,
    pub buildings: Vec<Building>,
    pub streets: Vec<Street>,
    pub water: Vec<Water>,
    pub rails: Vec<Vec<P2>>,
    pub parks: Vec<Vec<P2>>,
    pub woods: Vec<Vec<P2>>,
    pub landmarks: Vec<(String, Mark)>,
    pub relief: Option<Relief>,
    pub terrain: Option<Terrain>,
    pub spins: Vec<Vec<P2>>,
    pub sand: Vec<[f64; 3]>,
    pub checkpoints: Vec<P2>,
    pub finish: P2,
    pub grid: Option<Grid>,
    pub pit: Option<Pit>,
}

impl Data {
    /// The landmark of a name, if the map has it.
    pub fn landmark(&self, name: &str) -> Option<&Mark> {
        self.landmarks.iter().find(|(k, _)| k == name).map(|(_, m)| m)
    }
}

struct Reader<'a> {
    a: &'a [f64],
    pos: usize,
    short: bool,
}

impl Reader<'_> {
    fn num(&mut self) -> f64 {
        match self.a.get(self.pos) {
            Some(&v) => {
                self.pos += 1;
                v
            }
            None => {
                self.short = true;
                0.0
            }
        }
    }

    /// A count: what is left of the input bounds it, so that a wrong one cannot ask for a huge allocation.
    fn count(&mut self) -> usize {
        let v = self.num();
        if v >= 0.0 && v <= (self.a.len() - self.pos.min(self.a.len())) as f64 {
            v as usize
        } else {
            self.short = true;
            0
        }
    }

    fn flag(&mut self) -> bool {
        self.num() != 0.0
    }

    fn string(&mut self) -> String {
        let n = self.count();
        (0..n).map(|_| char::from_u32(self.num() as u32).unwrap_or('?')).collect()
    }

    fn point(&mut self) -> P2 {
        let x = self.num();
        let z = self.num();
        [x, z]
    }

    fn poly(&mut self) -> Vec<P2> {
        let n = self.count();
        (0..n).map(|_| self.point()).collect()
    }

    fn polys(&mut self) -> Vec<Vec<P2>> {
        let n = self.count();
        (0..n).map(|_| self.poly()).collect()
    }

    fn numbers(&mut self) -> Vec<f64> {
        let n = self.count();
        (0..n).map(|_| self.num()).collect()
    }

    fn opt_poly(&mut self) -> Option<Vec<P2>> {
        if self.flag() {
            Some(self.poly())
        } else {
            None
        }
    }
}

/// Reads the flat array; `None` if it is shorter than its own counts say.
pub fn decode(a: &[f64]) -> Option<Data> {
    let mut r = Reader { a, pos: 0, short: false };
    let town = r.string();
    let n = r.count();
    let mut fine = Vec::with_capacity(n);
    for _ in 0..n {
        let len = r.count().min(7);
        let mut p = [f64::NAN; 7];
        for v in p.iter_mut().take(len) {
            *v = r.num();
        }
        fine.push(Fine { p, len });
    }
    let north = if r.flag() { Some(r.point()) } else { None };
    let n = r.count();
    let mut buildings = Vec::with_capacity(n);
    for _ in 0..n {
        let kind = r.num() as u8;
        let levels = r.num();
        let height = r.num();
        buildings.push(Building { p: r.poly(), kind, levels, height });
    }
    let n = r.count();
    let mut streets = Vec::with_capacity(n);
    for _ in 0..n {
        let line = r.opt_poly();
        let area = r.opt_poly();
        streets.push(Street { line, area, width: r.num() });
    }
    let n = r.count();
    let mut water = Vec::with_capacity(n);
    for _ in 0..n {
        let line = r.opt_poly();
        let area = r.opt_poly();
        let width = r.num();
        let y = if r.flag() { Some(r.num()) } else { None };
        water.push(Water { line, area, width, y });
    }
    let rails = r.polys();
    let parks = r.polys();
    let woods = r.polys();
    let n = r.count();
    let mut landmarks = Vec::with_capacity(n);
    for _ in 0..n {
        let name = r.string();
        let mark = if r.num() == 0.0 { Mark::Poly(r.poly()) } else { Mark::At(r.point()) };
        landmarks.push((name, mark));
    }
    let relief = if r.flag() {
        let (x0, z0, step, cols, rows) = (r.num(), r.num(), r.num(), r.num(), r.num());
        let (scale, start_height) = (r.num(), r.num());
        let origin = r.point();
        let (cos, sin) = (r.num(), r.num());
        Some(Relief { x0, z0, step, cols, rows, scale, start_height, origin, cos, sin, h: r.numbers() })
    } else {
        None
    };
    let terrain = if r.flag() {
        let (x0, z0, step, cols, rows, border) = (r.num(), r.num(), r.num(), r.num(), r.num(), r.num());
        Some(Terrain { x0, z0, step, cols, rows, border, h: r.numbers() })
    } else {
        None
    };
    let spins = r.polys();
    let n = r.count();
    let sand = (0..n).map(|_| [r.num(), r.num(), r.num()]).collect();
    let n = r.count();
    let checkpoints = (0..n).map(|_| r.point()).collect();
    let finish = r.point();
    let grid = if r.flag() {
        let (first, gap, side, slots) = (r.num(), r.num(), r.num(), r.num());
        Some(Grid { first, gap, side, slots })
    } else {
        None
    };
    let pit = if r.flag() {
        let (side, inner, outer, front) = (r.num(), r.num(), r.num(), r.num());
        let full = r.numbers().into_iter().map(|v| v as usize).collect();
        let garages = if r.flag() {
            let n = r.count();
            Some((0..n).map(|_| [r.num(), r.num(), r.num()]).collect())
        } else {
            None
        };
        let teams = if r.flag() {
            let n = r.count();
            Some((0..n).map(|_| [r.num(), r.num(), r.num()]).collect())
        } else {
            None
        };
        Some(Pit { side, inner, outer, front, full, garages, teams })
    } else {
        None
    };
    if r.short {
        return None;
    }
    Some(Data { town, fine, north, buildings, streets, water, rails, parks, woods, landmarks, relief, terrain, spins, sand, checkpoints, finish, grid, pit })
}
