//! What the page hands over: the circuit's json (tracks/monaco.json) flattened into one array of f64.
//!
//! Layout (`apex-monaco.js` writes it, in this order; a missing number is NaN):
//!
//! ```text
//! roadHalfWidth, fineStep, level, rockHeight
//! places: sainteDevote, casino, tabac, piscine, piscineOut, rascasse, chicane, tunnelIn, tunnelOut
//! waypoints: count, then x, z, height, half width left, half width right
//! fine:      count (0: none), then the same five numbers
//! water:     count, then x, z       rock outline: count, then x, z
//! jetties:   count, then from x, from z, to x, to z, half width
//! quays:     count, then x, z
//! checkpoints: count, then gx, gz, gy
//! finish:    1 then gx, gz, gy (or 0)
//! grid:      1 then count, then x, z, y, tx, tz per slot (or 0)
//! pit:       1 then side, outer, lane from, lane to, full first, full last,
//!            teams: count, then r, g, b      garages: count, then from, to, team   (or 0)
//! ```

use super::maths::{Col, V2};

/// The named places of the circuit, as waypoint indices (absent: `None`).
#[derive(Default, Clone, Copy)]
pub struct Places {
    pub sainte_devote: Option<f64>,
    pub casino: Option<f64>,
    pub tabac: Option<f64>,
    pub piscine: Option<f64>,
    pub piscine_out: Option<f64>,
    pub rascasse: Option<f64>,
    pub chicane: Option<f64>,
    pub tunnel_in: Option<f64>,
    pub tunnel_out: Option<f64>,
}

pub struct Jetty {
    pub from: V2,
    pub to: V2,
    pub half: f64,
}

pub struct Pit {
    pub side: f64,
    pub outer: f64,
    pub lane: [f64; 2],
    pub full_first: f64,
    pub full_last: f64,
    pub teams: Vec<Col>,
    /// from, to (metres along the boxes), team
    pub garages: Vec<[f64; 3]>,
}

pub struct Data {
    pub road_half_width: f64,
    pub fine_step: f64,
    pub level: f64,
    pub rock_height: f64,
    pub places: Places,
    /// x, z, height, half width left, half width right
    pub waypoints: Vec<[f64; 5]>,
    /// the same at full resolution; empty when the circuit has none
    pub fine: Vec<[f64; 5]>,
    pub water: Vec<V2>,
    pub rock_outline: Vec<V2>,
    pub jetties: Vec<Jetty>,
    pub quays: Vec<V2>,
    pub checkpoints: Vec<[f64; 3]>,
    pub finish: Option<[f64; 3]>,
    /// x, z, y, tx, tz per slot of the starting grid
    pub grid: Option<Vec<[f64; 5]>>,
    pub pit: Option<Pit>,
}

struct Reader<'a> {
    values: &'a [f64],
    at: usize,
}

impl Reader<'_> {
    fn next(&mut self) -> Option<f64> {
        let v = *self.values.get(self.at)?;
        self.at += 1;
        Some(v)
    }

    fn count(&mut self) -> Option<usize> {
        let v = self.next()?;
        // a sane count: the rest of the array cannot hold more numbers than it has left
        if v.is_nan() || v < 0.0 || v > (self.values.len() - self.at) as f64 {
            return None;
        }
        Some(v as usize)
    }

    fn array<const N: usize>(&mut self) -> Option<[f64; N]> {
        let mut out = [0.0; N];
        for o in out.iter_mut() {
            *o = self.next()?;
        }
        Some(out)
    }

    fn list<const N: usize>(&mut self) -> Option<Vec<[f64; N]>> {
        let n = self.count()?;
        (0..n).map(|_| self.array::<N>()).collect()
    }

    fn place(&mut self) -> Option<Option<f64>> {
        let v = self.next()?;
        Some(if v.is_nan() { None } else { Some(v) })
    }
}

impl Data {
    /// Reads the flattened circuit; `None` if the array is too short or inconsistent.
    pub fn parse(values: &[f64]) -> Option<Data> {
        let mut r = Reader { values, at: 0 };
        let [road_half_width, fine_step, level, rock_height] = r.array::<4>()?;
        let places = Places {
            sainte_devote: r.place()?,
            casino: r.place()?,
            tabac: r.place()?,
            piscine: r.place()?,
            piscine_out: r.place()?,
            rascasse: r.place()?,
            chicane: r.place()?,
            tunnel_in: r.place()?,
            tunnel_out: r.place()?,
        };
        let waypoints = r.list::<5>()?;
        let fine = r.list::<5>()?;
        let water = r.list::<2>()?;
        let rock_outline = r.list::<2>()?;
        let jetties = r
            .list::<5>()?
            .into_iter()
            .map(|j| Jetty {
                from: [j[0], j[1]],
                to: [j[2], j[3]],
                half: j[4],
            })
            .collect();
        let quays = r.list::<2>()?;
        let checkpoints = r.list::<3>()?;
        let finish = if r.next()? != 0.0 { Some(r.array::<3>()?) } else { None };
        let grid = if r.next()? != 0.0 { Some(r.list::<5>()?) } else { None };
        let pit = if r.next()? != 0.0 {
            let [side, outer, lane0, lane1, full_first, full_last] = r.array::<6>()?;
            let teams = r.list::<3>()?;
            let garages = r.list::<3>()?;
            Some(Pit {
                side,
                outer,
                lane: [lane0, lane1],
                full_first,
                full_last,
                teams,
                garages,
            })
        } else {
            None
        };
        // a circuit needs a road, a coast and some quays
        if waypoints.len() < 4 || water.len() < 3 || rock_outline.len() < 3 || quays.len() < 2 {
            return None;
        }
        Some(Data {
            road_half_width,
            fine_step,
            level,
            rock_height,
            places,
            waypoints,
            fine,
            water,
            rock_outline,
            jetties,
            quays,
            checkpoints,
            finish,
            grid,
            pit,
        })
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A small closed circuit with a coast, a rock and two quays, in the layout above.
    pub fn sample() -> Vec<f64> {
        let nan = f64::NAN;
        let mut v = vec![7.5, nan, 1.0, 55.0];
        v.extend([nan; 9]); // no named place
                            // waypoints: a square of 400 m, one every 100 m
        let mut wp = Vec::new();
        for k in 0..16 {
            let a = f64::from(k) / 16.0 * std::f64::consts::TAU;
            wp.extend([a.cos() * 200.0, a.sin() * 200.0, f64::from(k % 4), nan, nan]);
        }
        v.push(16.0);
        v.extend(wp);
        v.push(0.0); // no fine line
        let water: [f64; 8] = [-1500.0, 300.0, 1500.0, 300.0, 1500.0, 1800.0, -1500.0, 1800.0];
        v.push(4.0);
        v.extend(water);
        let rock: [f64; 6] = [100.0, 500.0, 300.0, 500.0, 200.0, 650.0];
        v.push(3.0);
        v.extend(rock);
        v.extend([1.0, 100.0, 300.0, 200.0, 420.0, 8.0]); // one jetty
        v.push(3.0);
        v.extend([-300.0, 300.0, 0.0, 300.0, 300.0, 300.0]); // quays
        v.push(0.0); // no checkpoint
        v.extend([0.0, 0.0]); // no finish, no grid
                              // a pit lane: side, outer, lane from, to, full first, last (in fine points: 4 per waypoint), 2 teams, 1 garage
        v.extend([1.0, 1.0, 19.5, 50.0, 62.0, 54.0, 58.0]);
        v.extend([2.0, 0.78, 0.08, 0.08, 0.1, 0.2, 0.6]);
        v.extend([1.0, 3.0, 10.0, 0.0]);
        v
    }

    #[test]
    fn parses_the_sample() {
        let d = Data::parse(&sample()).expect("sample");
        assert_eq!(d.waypoints.len(), 16);
        assert!(d.fine.is_empty());
        assert_eq!(d.jetties.len(), 1);
        assert!(d.pit.is_some() && d.grid.is_none() && d.finish.is_none());
        assert_eq!(d.pit.as_ref().map(|p| (p.teams.len(), p.garages.len())), Some((2, 1)));
        assert!(d.places.casino.is_none());
    }

    #[test]
    fn rejects_truncated_input() {
        let v = sample();
        for cut in [0, 5, 20, 100, v.len() - 1] {
            assert!(Data::parse(&v[..cut]).is_none(), "cut at {cut}");
        }
    }
}
