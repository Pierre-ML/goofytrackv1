//! Buildings: the styles of the reference town and the block itself. Port of `Buildings()` in apex-monaco.js.

use super::maths::{hypot, max, min, or1, shade, smooth, Col, V2, V3};
use super::mesh::UP;
use super::palette as C;
use super::scene::{Base, Ctx};

/// Storey height, metres.
pub const FLOOR: f64 = 3.1;

#[derive(Clone, Copy, PartialEq)]
pub enum Windows {
    /// columns of windows over the whole height, wall-coloured slabs across them
    Grid,
    /// horizontal bands
    Bands,
    /// small windows, shutters
    Classic,
}

/// How a block looks.
#[derive(Clone, Copy)]
pub struct Style {
    pub wall: Col,
    pub windows: Windows,
    pub crown: bool,
    pub frame: bool,
    pub dark: bool,
    pub shutters: bool,
    pub tiled: bool,
    pub pool: bool,
    pub ac: bool,
    pub roof: Col,
}

impl Style {
    /// A plain style: nothing but walls and windows.
    pub fn plain(wall: Col, windows: Windows, roof: Col) -> Style {
        Style {
            wall,
            windows,
            crown: false,
            frame: false,
            dark: false,
            shutters: false,
            tiled: false,
            pool: false,
            ac: false,
            roof,
        }
    }
}

/// A block's size and style, by district.
pub struct Choice {
    pub style: Style,
    pub floors: i32,
    pub tower: bool,
}

/// The direction away from the centre of a four-cornered footprint, at its side `i`.
pub fn outward(corners: &[V2; 4], i: usize) -> V3 {
    let a = corners[i];
    let b = corners[(i + 1) % 4];
    let cx = (corners[0][0] + corners[2][0]) / 2.0;
    let cz = (corners[0][1] + corners[2][1]) / 2.0;
    let mx = (a[0] + b[0]) / 2.0 - cx;
    let mz = (a[1] + b[1]) / 2.0 - cz;
    let l = or1(hypot(mx, mz));
    [mx / l, 0.0, mz / l]
}

impl Ctx<'_> {
    fn pick(&mut self, list: &[Col]) -> Col {
        let i = (self.rnd() * list.len() as f64).floor() as usize;
        list[i]
    }

    // the styles of the reference town: white towers with a grid of blue windows and dark crowns, pink and cream
    // blocks with window bands and roof pools, yellow towers, old houses with shutters and tiles

    pub fn style_tower(&mut self) -> Style {
        let wall = self.pick(&[C::WHITE, C::WHITE, C::ICE, C::CREAM]);
        Style {
            crown: true,
            ac: true,
            ..Style::plain(wall, Windows::Grid, C::CROWN_ROOF)
        }
    }

    pub fn style_yellow_tower(&mut self) -> Style {
        let wall = self.pick(&[C::YELLOW, C::LEMON]);
        let ac = self.rnd() < 0.5;
        Style {
            frame: true,
            ac,
            ..Style::plain(wall, Windows::Grid, C::LEMON)
        }
    }

    pub fn style_pink_block(&mut self) -> Style {
        let wall = self.pick(&[C::PINK, C::SALMON, C::SAND, C::CREAM]);
        let dark = self.rnd() < 0.5;
        let pool = self.rnd() < 0.5;
        Style {
            dark,
            pool,
            ac: true,
            ..Style::plain(wall, Windows::Bands, C::ROOF)
        }
    }

    pub fn style_white_block(&mut self) -> Style {
        let wall = self.pick(&[C::WHITE, C::CREAM, C::ICE]);
        let pool = self.rnd() < 0.4;
        Style {
            pool,
            ac: true,
            ..Style::plain(wall, Windows::Grid, C::ROOF)
        }
    }

    pub fn style_old(&mut self) -> Style {
        let wall = self.pick(&[C::CREAM, C::OCHRE, C::PINK, C::SAND, C::LEMON, C::SALMON]);
        let shutters = self.rnd() < 0.7;
        let tiled = self.rnd() < 0.75;
        Style {
            shutters,
            tiled,
            ..Style::plain(wall, Windows::Classic, C::ROOF)
        }
    }

    /// Style and size by district: the Rock keeps its old houses; towers grow with the distance from the sea.
    pub fn choose(&mut self, x: f64, z: f64, near_road: bool) -> Choice {
        let shore = self.geo.land(x, z);
        if self.geo.rock_sd(x, z) > -8.0 {
            let style = self.style_old();
            return Choice {
                style,
                floors: 3 + (self.rnd() * 2.0).floor() as i32,
                tower: false,
            };
        }
        let high = smooth(90.0, 420.0, shore);
        let r = self.rnd();
        if r < 0.10 + 0.40 * high && !near_road {
            let style = if self.rnd() < 0.3 {
                self.style_yellow_tower()
            } else {
                self.style_tower()
            };
            return Choice {
                style,
                floors: 12 + (self.rnd() * (8.0 + 14.0 * high)).floor() as i32,
                tower: true,
            };
        }
        if r < 0.15 + 0.4 * high {
            let style = if self.rnd() < 0.5 {
                self.style_white_block()
            } else {
                self.style_yellow_tower()
            };
            return Choice {
                style,
                floors: 7 + (self.rnd() * 7.0).floor() as i32,
                tower: false,
            };
        }
        if r < 0.65 {
            let style = self.style_pink_block();
            return Choice {
                style,
                floors: 4 + (self.rnd() * 5.0).floor() as i32,
                tower: false,
            };
        }
        if r < 0.85 {
            let style = self.style_white_block();
            return Choice {
                style,
                floors: 4 + (self.rnd() * 6.0).floor() as i32,
                tower: false,
            };
        }
        let style = self.style_old();
        Choice {
            style,
            floors: 3 + (self.rnd() * 4.0).floor() as i32,
            tower: false,
        }
    }

    /// A block: walls, windows, then a flat roof (crown, penthouse, pool, air conditioning) or a hipped tiled roof.
    /// `shop_front` is the side that gets shop windows and an awning (-1: none).
    pub fn building(&mut self, corners: &[V2; 4], base: Base, floors: i32, style: &Style, shop_front: i32) {
        let y0 = base.lo - 3.0;
        let ground = base.hi;
        let top = ground + floors as f64 * FLOOR + 0.8;
        for i in 0..4 {
            let a = corners[i];
            let b = corners[(i + 1) % 4];
            let out = outward(corners, i);
            let len = hypot(b[0] - a[0], b[1] - a[1]);
            let wall_col = shade(style.wall, if i % 2 == 1 { 0.95 } else { 1.0 });
            self.b.quad(
                [a[0], y0, a[1]],
                [b[0], y0, b[1]],
                [b[0], top, b[1]],
                [a[0], top, a[1]],
                wall_col,
                out,
            );
            let ex = (b[0] - a[0]) / len;
            let ez = (b[1] - a[1]) / len;
            let at = |t: f64, y: f64, off: f64| -> V3 { [a[0] + ex * t + out[0] * off, y, a[1] + ez * t + out[2] * off] };
            let mut first = 0;
            if shop_front == i as i32 {
                // shop windows and an awning on the street side
                self.b.quad(
                    at(0.6, ground + 0.2, 0.1),
                    at(len - 0.6, ground + 0.2, 0.1),
                    at(len - 0.6, ground + 2.6, 0.1),
                    at(0.6, ground + 2.6, 0.1),
                    C::WINDOW_DARK,
                    out,
                );
                let o = 1.7;
                let p0 = at(0.3, ground + 3.0, 0.0);
                let p1 = at(len - 0.3, ground + 3.0, 0.0);
                let awning = self.pick(&[C::PIT_RED, C::WINDOW, C::BRIDGE_GREEN, C::WHITE]);
                self.b.quad(
                    p0,
                    p1,
                    [p1[0] + out[0] * o, ground + 2.5, p1[2] + out[2] * o],
                    [p0[0] + out[0] * o, ground + 2.5, p0[2] + out[2] * o],
                    awning,
                    [out[0], 1.0, out[2]],
                );
                first = 1;
            }
            if len < 3.5 {
                continue;
            }
            let win = if style.dark { C::WINDOW_DARK } else { C::WINDOW };
            let face = |this: &mut Self, t0: f64, t1: f64, ya: f64, yb: f64, col: Col, off: f64| {
                this.b
                    .quad(at(t0, ya, off), at(t1, ya, off), at(t1, yb, off), at(t0, yb, off), col, out);
            };
            match style.windows {
                Windows::Grid => {
                    // window columns over the whole height, then wall-coloured floor slabs across them
                    let count = max(1.0, ((len - 1.0) / 2.7).floor());
                    let w = 1.55;
                    let gap = (len - count * w) / (count + 1.0);
                    let y_low = ground + first as f64 * FLOOR + 0.8;
                    let y_high = top - 1.4;
                    if y_high - y_low < 1.0 {
                        continue;
                    }
                    for k in 0..count as usize {
                        let t = gap + k as f64 * (w + gap);
                        face(self, t, t + w, y_low, y_high, win, 0.12);
                    }
                    let slab = if style.frame { C::FRAME } else { wall_col };
                    for f in first..floors - 1 {
                        let f = f as f64;
                        face(
                            self,
                            0.0,
                            len,
                            ground + f * FLOOR + 2.6,
                            ground + (f + 1.0) * FLOOR + 0.8,
                            slab,
                            0.24,
                        );
                    }
                }
                Windows::Bands => {
                    for f in first..floors {
                        let f = f as f64;
                        face(self, 0.7, len - 0.7, ground + f * FLOOR + 0.9, ground + f * FLOOR + 2.5, win, 0.12);
                    }
                }
                Windows::Classic => {
                    let count = max(1.0, ((len - 1.5) / 3.3).floor());
                    let w = 1.2;
                    let gap = (len - count * w) / (count + 1.0);
                    for f in first..floors {
                        let fy = ground + f as f64 * FLOOR + 0.9;
                        for k in 0..count as usize {
                            let t = gap + k as f64 * (w + gap);
                            face(self, t, t + w, fy, fy + 1.7, C::WINDOW_DARK, 0.08);
                            if style.shutters {
                                face(self, t - 0.55, t - 0.05, fy, fy + 1.7, C::SHUTTER, 0.1);
                                face(self, t + w + 0.05, t + w + 0.55, fy, fy + 1.7, C::SHUTTER, 0.1);
                            }
                        }
                    }
                }
            }
        }
        let cx = (corners[0][0] + corners[2][0]) / 2.0;
        let cz = (corners[0][1] + corners[2][1]) / 2.0;
        let inset = |k: f64| -> Vec<V2> { corners.iter().map(|c| [cx + (c[0] - cx) * k, cz + (c[1] - cz) * k]).collect() };
        let at_y = |y: f64| -> [V3; 4] { [0, 1, 2, 3].map(|i| [corners[i][0], y, corners[i][1]]) };
        if style.tiled {
            // hipped roof
            let r = at_y(top);
            let l01 = hypot(corners[1][0] - corners[0][0], corners[1][1] - corners[0][1]);
            let l12 = hypot(corners[2][0] - corners[1][0], corners[2][1] - corners[1][1]);
            let rise = min(l01, l12) * 0.3;
            let ridge_half = max(0.0, (max(l01, l12) - min(l01, l12)) / 2.0);
            let (ax, az) = if l01 >= l12 {
                ((corners[1][0] - corners[0][0]) / l01, (corners[1][1] - corners[0][1]) / l01)
            } else {
                ((corners[2][0] - corners[1][0]) / l12, (corners[2][1] - corners[1][1]) / l12)
            };
            let ra = [cx - ax * ridge_half, top + rise, cz - az * ridge_half];
            let rb = [cx + ax * ridge_half, top + rise, cz + az * ridge_half];
            let closer = |p: V3, u: V3, v: V3| {
                if hypot(p[0] - u[0], p[2] - u[2]) < hypot(p[0] - v[0], p[2] - v[2]) {
                    u
                } else {
                    v
                }
            };
            for i in 0..4 {
                let a = r[i];
                let b = r[(i + 1) % 4];
                let out = outward(corners, i);
                let along_ridge = ((b[0] - a[0]) * ax + (b[2] - a[2]) * az).abs() > 0.5;
                let k = (i % 2) as f64;
                if along_ridge && ridge_half > 0.01 {
                    self.b.quad(
                        a,
                        b,
                        closer(b, ra, rb),
                        closer(a, ra, rb),
                        shade(C::TILES, 0.92 + 0.08 * k),
                        [out[0], 1.0, out[2]],
                    );
                } else {
                    let mid = closer([(a[0] + b[0]) / 2.0, 0.0, (a[2] + b[2]) / 2.0], ra, rb);
                    self.b.tri3(a, b, mid, shade(C::TILES, 0.86 + 0.08 * k), [out[0], 1.0, out[2]]);
                }
            }
            return;
        }
        if style.crown {
            // a dark band round the top, a brown roof, a stair house
            self.prism(&inset(1.02), top - 1.6, top + 0.6, C::CROWN, Some(C::CROWN), None);
            self.prism(&inset(0.78), top + 0.6, top + 1.6, C::CROWN_ROOF, Some(C::CROWN_ROOF), None);
            self.prism(&inset(0.38), top + 1.6, top + 4.0, C::CROWN, Some(C::CROWN_ROOF), None);
            return;
        }
        let r = at_y(top);
        self.b.quad(r[0], r[1], r[2], r[3], style.roof, UP);
        self.prism(&inset(1.0), top, top + 0.7, shade(style.wall, 0.9), None, None); // parapet
        if style.pool {
            let p = inset(0.45);
            self.b.quad(
                [p[0][0], top + 0.08, p[0][1]],
                [p[1][0], top + 0.08, p[1][1]],
                [p[2][0], top + 0.08, p[2][1]],
                [p[3][0], top + 0.08, p[3][1]],
                C::POOL,
                UP,
            );
        }
        if style.ac {
            let mut k = 0.0;
            // the bound is worked out again at each turn, so the generator is called at each turn too
            while k < 2.0 + (self.rnd() * 3.0).floor() {
                let px = cx + (corners[0][0] - cx) * (self.rnd() - 0.5) * 1.2 + (corners[1][0] - cx) * (self.rnd() - 0.5) * 0.5;
                let pz = cz + (corners[0][1] - cz) * (self.rnd() - 0.5) * 1.2 + (corners[1][1] - cz) * (self.rnd() - 0.5) * 0.5;
                self.block(&super::scene::rect(px, pz, 1.0, 0.0, 0.9, 0.7), top, top + 1.2, C::AC);
                k += 1.0;
            }
        }
        if floors > 6 && self.rnd() < 0.6 {
            self.prism(&inset(0.3), top, top + 3.0, shade(style.wall, 0.92), Some(style.roof), None);
        }
    }
}
