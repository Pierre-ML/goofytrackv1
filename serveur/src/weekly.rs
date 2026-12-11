// Track of the Week: one of the official tracks (the game's, the community ones listed with them and the mod's
// circuits), drawn at random each week, the same for every player. Stands in for the PolyTrack server's.
//
//   GET  /trackOfTheWeek       { serverTime, current: { trackId, endTime } | null }
//
// The game knows the tracks themselves (name, author, thumbnail, track file): only the id comes from here.
// official_tracks.json is the list of their ids, written by the build. The weeks start on Monday 00:00 UTC;
// each round of weeks goes through every track once, in an order shuffled for that round. The generator and the
// shuffle are the JS server's, bit for bit: both servers draw the same track every week.
use serde_json::{Value, json};
use std::collections::BTreeSet;

use crate::{js, store};

const WEEK: f64 = 7.0 * 24.0 * 3600.0 * 1000.0;
const SEED: i32 = 0x60f1;
fn first_week() -> f64 {
    js::utc(2026, 9, 19) // a Monday: week 0
}

// mulberry32: a small seeded generator, so every server restart draws the same tracks
struct Mulberry32(i32);
impl Mulberry32 {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let s = self.0;
        let mut t = (s ^ ((s as u32) >> 15) as i32).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ ((t as u32) >> 7) as i32).wrapping_mul(61 | t)) ^ t;
        f64::from((t ^ ((t as u32) >> 14) as i32) as u32) / 4294967296.0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Week {
    pub track_id: String,
    pub end_time: String,
}
impl Week {
    pub fn to_json(&self) -> Value {
        json!({ "trackId": self.track_id, "endTime": self.end_time })
    }
}

pub struct Weekly {
    tracks: Vec<String>,
}

impl Weekly {
    pub fn load() -> Weekly {
        Weekly::new(store::string_list(store::static_json("official_tracks.json")).unwrap_or_default())
    }
    // the tracks, without duplicates, sorted (by UTF-16 code units, as JS sorts: the ids are ASCII)
    pub fn new(tracks: Vec<String>) -> Weekly {
        Weekly { tracks: tracks.into_iter().collect::<BTreeSet<_>>().into_iter().collect() }
    }
    pub fn tracks(&self) -> usize {
        self.tracks.len()
    }

    fn shuffled(&self, round: i64) -> Vec<&str> {
        let mut order: Vec<&str> = self.tracks.iter().map(String::as_str).collect();
        let mut next = Mulberry32((i64::from(SEED) + round) as i32);
        for i in (1..order.len()).rev() {
            let j = (next.next() * (i + 1) as f64).floor() as usize;
            order.swap(i, j);
        }
        order
    }
    fn order_of(&self, round: i64) -> Vec<&str> {
        let mut order = self.shuffled(round);
        // never the same track two weeks in a row, from one round to the next
        if order.len() > 2 && order[0] == self.shuffled(round - 1)[order.len() - 1] {
            order.swap(0, 1);
        }
        order
    }

    pub fn current(&self, now: f64) -> Option<Week> {
        if self.tracks.is_empty() {
            return None;
        }
        let n = self.tracks.len() as f64;
        let week = ((now - first_week()) / WEEK).floor();
        let round = (week / n).floor();
        let index = (week - round * n) as usize;
        Some(Week {
            track_id: self.order_of(round as i64)[index].to_string(),
            end_time: js::iso(first_week() + (week + 1.0) * WEEK),
        })
    }

    pub fn body(&self, now: f64) -> Value {
        json!({ "serverTime": js::iso(now), "current": self.current(now).map(|w| w.to_json()) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mulberry32_matches_js() {
        // the first draws of weekly.js's generator for SEED, and for SEED - 5
        let mut r = Mulberry32(SEED);
        assert_eq!([r.next(), r.next(), r.next()], [0.4426425264682621, 0.6894146783743054, 0.8525508069433272]);
        assert_eq!(Mulberry32(SEED - 5).next(), 0.7524616890586913);
    }

    #[test]
    fn same_weeks_as_js() {
        // weekly.js on the ids 0..9 (hex, 64 characters): the last digit of the week's track, by week
        let w = Weekly::new((0..10).map(|i| format!("{i:064x}")).collect());
        for (k, last) in [(0, '0'), (3, '1'), (9, '4'), (10, '3'), (25, '3'), (77, '6')] {
            let id = w.current(first_week() + (k as f64 + 0.5) * WEEK).unwrap().track_id;
            assert_eq!(id.chars().last(), Some(last), "week {k}");
        }
    }

    #[test]
    fn every_track_once_per_round() {
        let tracks: Vec<String> = (0..10).map(|i| format!("{i:064x}")).collect();
        let w = Weekly::new(tracks.clone());
        let mut seen: Vec<String> = (0..10).map(|k| w.current(first_week() + (k as f64 + 0.5) * WEEK).unwrap().track_id).collect();
        seen.sort();
        assert_eq!(seen, tracks);
        // never twice in a row across rounds
        for k in 0..60 {
            let a = w.current(first_week() + (k as f64 + 0.5) * WEEK).unwrap();
            let b = w.current(first_week() + (k as f64 + 1.5) * WEEK).unwrap();
            assert_ne!(a.track_id, b.track_id);
        }
        assert_eq!(w.current(first_week() + 1.0).unwrap().end_time, "2026-10-26T00:00:00.000Z");
    }

    #[test]
    fn no_tracks_no_week() {
        assert_eq!(Weekly::new(vec![]).current(js::now()), None);
    }
}
