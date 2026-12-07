//! Reduces an OpenStreetMap extract to what a circuit and its surroundings are built from (tools/town_osm.js):
//! maps/<circuit>_osm.json (the lap on real streets, building footprints, streets, water, railway, parks, woods).
//!
//!   goofy-circuits osm <circuit> [map.json] [--save map.json]
//!
//! <circuit> is a key of `circuits.rs`, which says where the lap goes. map.json is the extract itself, not kept in
//! the repository (several MB), from https://api.openstreetmap.org/api/0.6/map.json?bbox=<west,south,east,north>
//! (the API refuses more than 50,000 nodes at once: a town centre is fetched in a few tiles, merged into one
//! file). Without map.json, the tiles round the circuit are downloaded and merged here (`--save` keeps the merged
//! extract). Map data (c) OpenStreetMap contributors, Open Database Licence (openstreetmap.org/copyright).
//!
//! Everything is in metres, x to the east and z to the south of the circuit's origin.

use crate::circuits::{self, Cfg};
use crate::js::{self, fix, hypot2, n, nums, obj, s, to_fixed};
use crate::paths::{self, Dirs};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;
use std::path::Path;

const DRIVE: [&str; 9] = ["primary", "secondary", "tertiary", "residential", "unclassified", "living_street", "primary_link", "secondary_link", "tertiary_link"];

fn street_width(highway: &str) -> Option<f64> {
    Some(match highway {
        "primary" => 9.0,
        "secondary" => 8.0,
        "tertiary" => 7.0,
        "residential" => 5.5,
        "unclassified" => 5.5,
        "living_street" => 5.0,
        "pedestrian" => 5.0,
        "primary_link" => 6.0,
        "secondary_link" => 6.0,
        "tertiary_link" => 6.0,
        "busway" => 6.0,
        "raceway" => 11.0,
        _ => return None,
    })
}

struct Node {
    id: i64,
    lon: f64,
    lat: f64,
    p: [f64; 2],
}

struct Way {
    id: i64,
    nodes: Vec<i64>,
    tags: Map<String, Value>,
}

fn tag<'a>(tags: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    tags.get(key).and_then(|v| v.as_str())
}

fn is_tag(tags: &Map<String, Value>, key: &str, value: &str) -> bool {
    tag(tags, key) == Some(value)
}

/// The tag as JavaScript's truthiness sees it: present and not empty.
fn has(tags: &Map<String, Value>, key: &str) -> bool {
    tag(tags, key).is_some_and(|v| !v.is_empty())
}

fn round(p: &[[f64; 2]]) -> Vec<[f64; 2]> {
    p.iter().map(|q| [fix(q[0], 1), fix(q[1], 1)]).collect()
}

fn ring(p: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut r = round(p);
    if r.len() > 1 && r[0][0] == r[r.len() - 1][0] && r[0][1] == r[r.len() - 1][1] {
        r.pop();
    }
    r
}

fn area(p: &[[f64; 2]]) -> f64 {
    let mut sum = 0.0;
    for (i, q) in p.iter().enumerate() {
        let r = p[(i + 1) % p.len()];
        sum = sum + q[0] * r[1] - r[0] * q[1];
    }
    (sum / 2.0).abs()
}

fn pts_json(p: &[[f64; 2]]) -> Value {
    Value::Array(p.iter().map(|q| nums(q)).collect())
}

struct Edge {
    to: i64,
    way: usize,
}

/// Insertion-ordered adjacency (a JavaScript `Map` iterates its keys in the order they were added).
#[derive(Default)]
struct Edges {
    order: Vec<i64>,
    list: HashMap<i64, Vec<Edge>>,
}

impl Edges {
    fn link(&mut self, a: i64, b: i64, way: usize) {
        if !self.list.contains_key(&a) {
            self.order.push(a);
            self.list.insert(a, Vec::new());
        }
        self.list.get_mut(&a).unwrap().push(Edge { to: b, way });
    }
}

/// The source of a circuit's lap: what `osm` makes from an extract (a parsed OSM JSON).
pub struct Reduced {
    pub json: Value,
    pub log: Vec<String>,
}

/// Reduces `osm` (the extract: `{ "elements": [...] }`) for the circuit; `line` is the circuit's surveyed line
/// (its `lonLat`) when it has one.
pub fn reduce(cfg: &Cfg, osm: &Value, line: Option<&[[f64; 2]]>) -> Result<Reduced> {
    let origin = cfg.origin;
    let walk = cfg.walk;
    let mut drive: HashSet<&str> = DRIVE.iter().copied().collect();
    if walk {
        drive.insert("pedestrian");
        drive.insert("busway");
    }
    let landmark_of = |name: Option<&str>| -> Option<&'static str> { name.and_then(|nm| cfg.landmarks.iter().find(|(k, _)| *k == nm).map(|(_, v)| *v)) };
    let water_width = |name: Option<&str>| -> f64 {
        match name.and_then(|nm| cfg.water_widths.iter().find(|(k, _)| *k == nm).map(|(_, v)| *v)) {
            Some(w) if w != 0.0 => w,
            _ => 6.0,
        }
    };
    let mut log = Vec::new();

    let elements = osm["elements"].as_array().ok_or_else(|| anyhow!("the map has no `elements`"))?;
    let xy = |lon: f64, lat: f64| -> [f64; 2] {
        [(lon - origin[0]) * PI / 180.0 * 6371000.0 * js::cos(origin[1] * PI / 180.0), -(lat - origin[1]) * PI / 180.0 * 6371000.0]
    };
    let mut nodes: HashMap<i64, Node> = HashMap::new();
    let mut ways: Vec<Way> = Vec::new();
    let mut relations: Vec<&Value> = Vec::new();
    for e in elements {
        match e["type"].as_str() {
            Some("node") => {
                let id = e["id"].as_i64().unwrap_or(0);
                let (lon, lat) = (js::f(&e["lon"]), js::f(&e["lat"]));
                nodes.insert(id, Node { id, lon, lat, p: xy(lon, lat) });
            }
            Some("way") => ways.push(Way {
                id: e["id"].as_i64().unwrap_or(0),
                nodes: e["nodes"].as_array().map(|a| a.iter().filter_map(|x| x.as_i64()).collect()).unwrap_or_default(),
                tags: e["tags"].as_object().cloned().unwrap_or_default(),
            }),
            Some("relation") => relations.push(e),
            _ => {}
        }
    }
    let way_by_id: HashMap<i64, usize> = ways.iter().enumerate().map(|(i, w)| (w.id, i)).collect();
    let points = |w: &Way| -> Vec<[f64; 2]> { w.nodes.iter().filter_map(|id| nodes.get(id)).map(|nd| nd.p).collect() };

    // ------------------------------------------------------------------ the lap
    let mut edges = Edges::default();
    for (wi, w) in ways.iter().enumerate() {
        if !tag(&w.tags, "highway").is_some_and(|h| drive.contains(h)) {
            continue;
        }
        for i in 1..w.nodes.len() {
            let (Some(a), Some(b)) = (nodes.get(&w.nodes[i - 1]), nodes.get(&w.nodes[i])) else { continue };
            edges.link(a.id, b.id, wi);
            edges.link(b.id, a.id, wi);
        }
    }
    let nearest = |x: f64, z: f64| -> Option<i64> {
        let (mut best, mut d) = (None, f64::INFINITY);
        for id in &edges.order {
            let p = nodes[id].p;
            let q = hypot2(p[0] - x, p[1] - z);
            if q < d {
                d = q;
                best = Some(*id);
            }
        }
        best
    };
    let shortest = |from: i64, to: i64, banned: &HashSet<i64>| -> Option<Vec<(i64, usize)>> {
        let mut dist: HashMap<i64, f64> = HashMap::new();
        dist.insert(from, 0.0);
        let mut prev: HashMap<i64, (i64, usize)> = HashMap::new();
        let mut queue: Vec<i64> = vec![from];
        let mut done: HashSet<i64> = HashSet::new();
        while !queue.is_empty() {
            queue.sort_by(|a, b| (dist[a] - dist[b]).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)); // stable, like Array.prototype.sort
            let u = queue.remove(0);
            if !done.insert(u) {
                continue;
            }
            if u == to {
                break;
            }
            if let Some(list) = edges.list.get(&u) {
                for e in list {
                    if banned.contains(&e.to) && e.to != to {
                        continue;
                    }
                    let (a, b) = (nodes[&u].p, nodes[&e.to].p);
                    let highway = tag(&ways[e.way].tags, "highway").unwrap_or("");
                    let boulevard = highway.contains("primary") || highway.contains("secondary") || highway.contains("tertiary");
                    let cost = hypot2(a[0] - b[0], a[1] - b[1]) * if boulevard { 1.0 } else { 1.6 }; // boulevards rather than alleys
                    let better = match dist.get(&e.to) {
                        None => true,
                        Some(&d) => dist[&u] + cost < d,
                    };
                    if better {
                        dist.insert(e.to, dist[&u] + cost);
                        prev.insert(e.to, (u, e.way));
                        queue.push(e.to);
                    }
                }
            }
        }
        if !prev.contains_key(&to) {
            return None;
        }
        let mut steps = Vec::new();
        let mut v = to;
        while v != from {
            let (u, w) = prev[&v];
            steps.push((v, w));
            v = u;
        }
        steps.reverse();
        Some(steps)
    };
    // The lap goes through the points of cfg.via in turn (the shortest way on the main streets from each to the
    // next, never twice through the same crossing) and starts nearest to cfg.start. A circuit with a surveyed
    // line of its own (cfg.line) has no cfg.via: only its surroundings are taken from the map.
    let mut lap: Vec<i64> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut lap_length = 0.0;
    if let Some(via_pts) = cfg.via {
        let start = cfg.start.unwrap_or([0.0, 0.0]);
        let via: Vec<i64> = via_pts.iter().map(|p| nearest(p[0], p[1]).ok_or_else(|| anyhow!("The map has no street"))).collect::<Result<_>>()?;
        let mut lap_steps: Vec<(i64, usize)> = Vec::new();
        let mut used: HashSet<i64> = HashSet::new();
        for i in 0..via.len() {
            // the way back to the first point may have to run along crossings the lap left by: checked below
            let next = via[(i + 1) % via.len()];
            let steps = match shortest(via[i], next, &used) {
                Some(st) => st,
                None => shortest(via[i], next, &HashSet::new()).ok_or_else(|| anyhow!("No way from point {} of VIA to the next", i))?,
            };
            for st in steps {
                used.insert(st.0);
                lap_steps.push(st);
            }
            used.remove(&via[0]);
        }
        lap = lap_steps.iter().map(|st| st.0).collect();
        // Where the way back meets the way out before the first point, the lap is closed there: the stretch run
        // twice (out to the first point and back) is dropped.
        loop {
            let mut cut: Option<(usize, usize)> = None;
            for i in 0..lap.len() {
                for j in (i + 1..lap.len()).rev() {
                    if lap[i] == lap[j] && cut.is_none_or(|c| j - i > c.1 - c.0) {
                        cut = Some((i, j));
                    }
                }
            }
            match cut {
                None => break,
                Some((a, b)) => lap = lap[a..b].to_vec(),
            }
        }
        if lap.len() < 20 {
            bail!("The lap runs twice through the same streets: move the points of VIA");
        }
        let dist_to_start = |id: i64| hypot2(nodes[&id].p[0] - start[0], nodes[&id].p[1] - start[1]);
        let mut first = 0;
        for (i, id) in lap.iter().enumerate() {
            if dist_to_start(*id) < dist_to_start(lap[first]) {
                first = i;
            }
        }
        lap.rotate_left(first);
        let on_lap: HashSet<i64> = lap.iter().copied().collect();
        for (id, w) in &lap_steps {
            if let Some(nm) = tag(&ways[*w].tags, "name") {
                if on_lap.contains(id) && !nm.is_empty() && !names.iter().any(|x| x == nm) {
                    names.push(nm.to_string());
                }
            }
        }
        for (i, id) in lap.iter().enumerate() {
            let m = nodes[&lap[(i + 1) % lap.len()]].p;
            let p = nodes[id].p;
            lap_length += hypot2(m[0] - p[0], m[1] - p[1]);
        }
    }

    // ------------------------------------------------------------------ the town
    // Only what lies within cfg.reach of the lap is kept
    let lap_points: Vec<[f64; 2]> = {
        let pts: Vec<[f64; 2]> = match (cfg.line, line) {
            (Some(_), Some(l)) => l.iter().map(|p| xy(p[0], p[1])).collect(),
            (Some(f), None) => bail!("{f}: the circuit's line is needed"),
            _ => lap.iter().map(|id| nodes[id].p).collect(),
        };
        let mut out = Vec::new();
        for (i, a) in pts.iter().enumerate() {
            let b = pts[(i + 1) % pts.len()];
            let nn = js::max(1.0, (hypot2(b[0] - a[0], b[1] - a[1]) / 25.0).ceil()) as usize;
            for k in 0..nn {
                out.push([a[0] + (b[0] - a[0]) * k as f64 / nn as f64, a[1] + (b[1] - a[1]) * k as f64 / nn as f64]);
            }
        }
        out
    };
    let within = |p: &[[f64; 2]]| -> bool {
        let Some(reach) = cfg.reach else { return true };
        let r2 = reach * reach;
        for q in p {
            for l in &lap_points {
                if (q[0] - l[0]) * (q[0] - l[0]) + (q[1] - l[1]) * (q[1] - l[1]) < r2 {
                    return true;
                }
            }
        }
        false
    };
    let mut buildings: Vec<Value> = Vec::new();
    let mut streets: Vec<Value> = Vec::new();
    let mut water: Vec<Value> = Vec::new();
    let mut rails: Vec<Value> = Vec::new();
    let mut parks: Vec<Value> = Vec::new();
    let mut woods: Vec<Value> = Vec::new();
    let mut landmarks: Map<String, Value> = Map::new();
    let mut multipolygon_outers: HashSet<i64> = HashSet::new();
    for r in &relations {
        let tags = r["tags"].as_object().cloned().unwrap_or_default();
        let wanted = is_tag(&tags, "type", "multipolygon")
            && (has(&tags, "building")
                || is_tag(&tags, "natural", "water")
                || is_tag(&tags, "leisure", "park")
                || is_tag(&tags, "landuse", "forest")
                || is_tag(&tags, "natural", "wood"));
        if !wanted {
            continue;
        }
        for m in r["members"].as_array().into_iter().flatten() {
            if m["type"].as_str() == Some("way") && m["role"].as_str() == Some("outer") {
                let Some(&wi) = m["ref"].as_i64().and_then(|id| way_by_id.get(&id)) else { continue };
                let w = &ways[wi];
                let p = ring(&points(w));
                if p.len() < 3 || !within(&p) {
                    continue;
                }
                multipolygon_outers.insert(w.id);
                if has(&tags, "building") {
                    let mut b = Map::new();
                    b.insert("p".into(), pts_json(&p));
                    let levels = js::to_number(tag(&tags, "building:levels").unwrap_or("undefined"));
                    if levels != 0.0 && !levels.is_nan() {
                        b.insert("levels".into(), n(levels));
                    }
                    if let Some(nm) = tag(&tags, "name") {
                        b.insert("name".into(), s(nm));
                    }
                    buildings.push(Value::Object(b));
                    if let Some(l) = landmark_of(tag(&tags, "name")) {
                        landmarks.insert(l.to_string(), pts_json(&p));
                    }
                } else if is_tag(&tags, "natural", "water") {
                    water.push(obj(vec![("area", pts_json(&p))]));
                } else if is_tag(&tags, "leisure", "park") {
                    parks.push(pts_json(&p));
                } else {
                    woods.push(pts_json(&p));
                }
            }
        }
    }
    for w in &ways {
        let t = &w.tags;
        let p = points(w);
        if p.len() < 2 || multipolygon_outers.contains(&w.id) || !within(&p) {
            continue;
        }
        if has(t, "building") {
            let r = ring(&p);
            if r.len() < 3 || area(&r) < 12.0 {
                continue;
            }
            let mut b = Map::new();
            b.insert("p".into(), pts_json(&r));
            let levels = js::to_number(tag(t, "building:levels").unwrap_or("undefined"));
            if levels > 0.0 {
                b.insert("levels".into(), n(levels));
            }
            let height = js::parse_float(tag(t, "height").unwrap_or("undefined"));
            if height > 0.0 {
                b.insert("height".into(), n(height));
            }
            let building = tag(t, "building").unwrap_or("");
            if building == "grandstand" || building == "stadium" {
                b.insert("kind".into(), s("stand"));
            }
            if is_tag(t, "amenity", "place_of_worship") {
                b.insert("kind".into(), s("worship"));
            } else if building == "train_station" || is_tag(t, "railway", "station") {
                b.insert("kind".into(), s("station"));
            }
            buildings.push(Value::Object(b));
            if let Some(l) = landmark_of(tag(t, "name")) {
                landmarks.insert(l.to_string(), pts_json(&r));
            }
        } else if is_tag(t, "natural", "water") {
            water.push(obj(vec![("area", pts_json(&ring(&p)))]));
        } else if matches!(tag(t, "waterway"), Some("river" | "canal" | "stream")) {
            if !is_tag(t, "tunnel", "yes") && !is_tag(t, "tunnel", "culvert") {
                water.push(obj(vec![("line", pts_json(&round(&p))), ("width", n(water_width(tag(t, "name"))))]));
            }
        } else if is_tag(t, "railway", "rail") {
            rails.push(pts_json(&round(&p)));
        } else if is_tag(t, "landuse", "forest") || is_tag(t, "natural", "wood") {
            (if cfg.woods { &mut woods } else { &mut parks }).push(pts_json(&ring(&p)));
        } else if is_tag(t, "leisure", "park") || is_tag(t, "leisure", "garden") || is_tag(t, "landuse", "grass") {
            parks.push(pts_json(&ring(&p)));
        } else if let Some(width) = tag(t, "highway").and_then(street_width).filter(|_| !is_tag(t, "tunnel", "yes")) {
            if is_tag(t, "highway", "pedestrian") && is_tag(t, "area", "yes") {
                streets.push(obj(vec![("area", pts_json(&ring(&p)))]));
            } else {
                let lanes = js::to_number(tag(t, "lanes").unwrap_or("undefined"));
                streets.push(obj(vec![("line", pts_json(&round(&p))), ("width", n(width + if lanes > 2.0 { 3.0 } else { 0.0 }))]));
            }
        }
    }
    // landmarks mapped as points only (the station): the nearest building
    for e in elements {
        if e["type"].as_str() != Some("node") {
            continue;
        }
        let Some(tags) = e["tags"].as_object() else { continue };
        if let Some(l) = landmark_of(tag(tags, "name")) {
            if !landmarks.contains_key(l) {
                let p = nodes[&e["id"].as_i64().unwrap_or(0)].p;
                landmarks.insert(l.to_string(), obj(vec![("at", nums(&p.map(|v| fix(v, 1))))]));
            }
        }
    }

    let lap_json: Vec<Value> = lap.iter().map(|id| nums(&[fix(nodes[id].lon, 6), fix(nodes[id].lat, 6)])).collect();
    if cfg.via.is_some() {
        log.push(format!("Lap {} m through {}", js::num(js::math_round(lap_length)), names.join(", ")));
    }
    log.push(format!(
        "{} buildings, {} streets, {} waters, {} rails, {} parks, {} woods; landmarks: {}",
        buildings.len(),
        streets.len(),
        water.len(),
        rails.len(),
        parks.len(),
        woods.len(),
        landmarks.keys().cloned().collect::<Vec<_>>().join(", ")
    ));
    let json = obj(vec![
        ("source", s("Map data © OpenStreetMap contributors, Open Database Licence (openstreetmap.org/copyright). Reduced by tools/town_osm.js.")),
        ("origin", nums(&origin)),
        ("lap", Value::Array(lap_json)),
        ("lapStreets", Value::Array(names.iter().map(|x| s(x)).collect())),
        ("buildings", Value::Array(buildings)),
        ("streets", Value::Array(streets)),
        ("water", Value::Array(water)),
        ("rails", Value::Array(rails)),
        ("parks", Value::Array(parks)),
        ("woods", Value::Array(woods)),
        ("landmarks", Value::Object(landmarks)),
    ]);
    Ok(Reduced { json, log })
}

// ------------------------------------------------------------------ the download

const API: &str = "https://api.openstreetmap.org/api/0.6/map.json";

/// The box round a circuit: its lap (via points or surveyed line), and its reach (or 600 m) round it.
fn bbox_of(cfg: &Cfg, line: Option<&[[f64; 2]]>) -> Result<[f64; 4]> {
    let m_lat = PI / 180.0 * 6371000.0;
    let m_lon = m_lat * js::cos(cfg.origin[1] * PI / 180.0);
    let pts: Vec<[f64; 2]> = match (cfg.via, line) {
        (Some(v), _) => v.iter().map(|p| [cfg.origin[0] + p[0] / m_lon, cfg.origin[1] - p[1] / m_lat]).collect(),
        (None, Some(l)) => l.to_vec(),
        _ => bail!("no lap to download a map for"),
    };
    let margin = cfg.reach.unwrap_or(600.0) + 150.0;
    let (mut w, mut s_, mut e, mut n_) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in &pts {
        w = js::min(w, p[0]);
        e = js::max(e, p[0]);
        s_ = js::min(s_, p[1]);
        n_ = js::max(n_, p[1]);
    }
    Ok([w - margin / m_lon, s_ - margin / m_lat, e + margin / m_lon, n_ + margin / m_lat])
}

fn fetch_tile(client: &reqwest::blocking::Client, b: [f64; 4], elements: &mut Vec<Value>, seen: &mut HashSet<(String, i64)>, depth: usize) -> Result<()> {
    let url = format!("{API}?bbox={:.5},{:.5},{:.5},{:.5}", b[0], b[1], b[2], b[3]);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let res = client.get(&url).send().with_context(|| format!("cannot reach {url}"))?;
    let status = res.status();
    if status.as_u16() == 400 && depth < 4 {
        // too many nodes for the API: four smaller tiles
        let (mx, my) = ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0);
        for t in [[b[0], b[1], mx, my], [mx, b[1], b[2], my], [b[0], my, mx, b[3]], [mx, my, b[2], b[3]]] {
            fetch_tile(client, t, elements, seen, depth + 1)?;
        }
        return Ok(());
    }
    if !status.is_success() {
        bail!("OpenStreetMap answers {status} for {url}");
    }
    let body: Value = serde_json::from_slice(&res.bytes()?).context("the answer of OpenStreetMap is not JSON")?;
    for e in body["elements"].as_array().into_iter().flatten() {
        let key = (e["type"].as_str().unwrap_or("").to_string(), e["id"].as_i64().unwrap_or(0));
        if seen.insert(key) {
            elements.push(e.clone());
        }
    }
    println!("tile {:.4},{:.4},{:.4},{:.4}: {} elements so far", b[0], b[1], b[2], b[3], elements.len());
    Ok(())
}

/// Downloads the tiles round the circuit and merges them into one extract.
pub fn download(cfg: &Cfg, line: Option<&[[f64; 2]]>) -> Result<Value> {
    let [w, s_, e, n_] = bbox_of(cfg, line)?;
    let client = reqwest::blocking::Client::builder().user_agent("goofy-circuits osm").build()?;
    let (dx, dy) = (0.006, 0.004);
    let (cols, rows) = (((e - w) / dx).ceil() as usize, ((n_ - s_) / dy).ceil() as usize);
    let mut elements = Vec::new();
    let mut seen = HashSet::new();
    for i in 0..cols {
        for j in 0..rows {
            let b = [w + i as f64 * dx, s_ + j as f64 * dy, js::min(w + (i + 1) as f64 * dx, e), js::min(s_ + (j + 1) as f64 * dy, n_)];
            fetch_tile(&client, b, &mut elements, &mut seen, 0)?;
        }
    }
    Ok(obj(vec![("version", s("0.6")), ("elements", Value::Array(elements))]))
}

/// `osm <circuit> [map.json] [--save file]`
pub fn run(key: &str, map: Option<&Path>, save: Option<&Path>, dirs: &Dirs) -> Result<()> {
    let cfg = circuits::get(key).filter(|c| !c.stunt).ok_or_else(|| anyhow!("Usage: goofy-circuits osm <circuit> [map.json]   ({})", circuits::keys().join(", ")))?;
    let line: Option<Vec<[f64; 2]>> = match cfg.line {
        Some(file) => Some(crate::circuit::pts2(&paths::read_json(&dirs.map_in(file))?["lonLat"])),
        None => None,
    };
    let osm = match map {
        Some(file) => paths::read_json(file)?,
        None => download(cfg, line.as_deref())?,
    };
    if let (Some(file), None) = (save, map) {
        paths::write(file, js::stringify(&osm))?;
    }
    let reduced = reduce(cfg, &osm, line.as_deref())?;
    for l in &reduced.log {
        println!("{l}");
    }
    let target = dirs.map_out(&format!("{key}_osm.json"));
    let text = js::stringify(&reduced.json);
    paths::write(&target, &text)?;
    println!("Written {} ({} KB)", target.display(), js::num(js::math_round(text.len() as f64 / 1024.0)));
    let _ = to_fixed(0.0, 0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn extract() -> Value {
        serde_json::from_str(
            r#"{"elements":[
            {"type":"node","id":1,"lat":47.0000,"lon":6.0000},
            {"type":"node","id":2,"lat":47.0000,"lon":6.0010},
            {"type":"node","id":3,"lat":47.0010,"lon":6.0010},
            {"type":"node","id":4,"lat":47.0010,"lon":6.0000},
            {"type":"way","id":10,"nodes":[1,2,3,4,1],"tags":{"building":"yes","building:levels":"3","name":"Hall"}},
            {"type":"way","id":11,"nodes":[1,2],"tags":{"highway":"residential","lanes":"4"}},
            {"type":"way","id":12,"nodes":[2,3],"tags":{"waterway":"river","name":"Doubs"}},
            {"type":"way","id":13,"nodes":[3,4],"tags":{"railway":"rail"}},
            {"type":"way","id":14,"nodes":[1,2,3,4,1],"tags":{"leisure":"park"}}
            ]}"#,
        )
        .unwrap()
    }

    fn cfg() -> Cfg {
        let mut c = circuits::get("montbeliard").unwrap().clone();
        c.via = None;
        c.line = None;
        c.reach = None;
        c.landmarks = &[("Hall", "hall")];
        c
    }

    #[test]
    fn reduces_an_extract_without_network() {
        let r = reduce(&cfg(), &extract(), None).unwrap();
        let j = &r.json;
        assert_eq!(j["buildings"].as_array().unwrap().len(), 1);
        assert_eq!(j["buildings"][0]["levels"].as_f64(), Some(3.0));
        assert_eq!(j["buildings"][0]["p"].as_array().unwrap().len(), 4); // the closing point is dropped
        assert_eq!(j["streets"][0]["width"].as_f64(), Some(8.5)); // 5.5 + 3 for more than two lanes
        assert_eq!(j["water"][0]["width"].as_f64(), Some(6.0));
        assert_eq!(j["rails"].as_array().unwrap().len(), 1);
        assert_eq!(j["parks"].as_array().unwrap().len(), 1);
        assert!(j["landmarks"]["hall"].is_array());
    }

    #[test]
    fn area_and_ring() {
        let sq = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        assert_eq!(area(&sq), 100.0);
        assert_eq!(ring(&[[0.04, 0.0], [1.0, 1.0], [0.0, 0.0]]).len(), 2);
    }
}
