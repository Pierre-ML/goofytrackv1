//! Fetches the real heights of a circuit and of the land around it: maps/<circuit>_heights.json (tools/heights.js).
//!
//!   goofy-circuits circuit <circuit> --points      writes the lap's points (maps/<circuit>_points.json)
//!   goofy-circuits heights <circuit> [margin] [step]   asks for their heights, and for a grid of the land
//!                                                  around the lap (margin and step in metres, 700 and 100)
//!
//! Heights come from the EU-DEM 25 m model of Copernicus, through the public API of opentopodata.org
//! (100 points per request, one request a second). They are kept as metres above the lap's lowest point.
//! EU-DEM is a surface model: in a forest it follows the treetops here and there, which shows as bumps of a
//! few metres; the lap's profile is smoothed over about 150 m, and `circuit` smooths it again.

use crate::js::{self, fix, n, nums, obj, s};
use crate::paths::{self, Dirs};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::Value;
use std::f64::consts::PI;

/// What the elevation service gives back for a list of points.
type Elevations = Vec<Option<f64>>;

const DATASET: &str = "eudem25m";
const API: &str = "https://api.opentopodata.org/v1/";

/// The `locations` query of a request: `lat,lon|lat,lon|...` with six decimals (JavaScript `toFixed(6)`).
pub fn locations(points: &[[f64; 2]]) -> String {
    points.iter().map(|p| format!("{},{}", js::to_fixed(p[1], 6), js::to_fixed(p[0], 6))).collect::<Vec<_>>().join("|")
}

/// The elevations of an answer of the service (`null` where the model has no data). `Err` when the status is not OK.
pub fn parse_response(body: &Value) -> Result<Vec<Option<f64>>> {
    if body["status"].as_str() != Some("OK") {
        bail!("{}", body["error"].as_str().unwrap_or("the service does not say OK"));
    }
    let results = body["results"].as_array().ok_or_else(|| anyhow!("the answer has no `results`"))?;
    Ok(results.iter().map(|r| r["elevation"].as_f64()).collect())
}

/// A moving average over 11 points (150 m) on the closed lap, twice.
pub fn smooth(raw: &[f64]) -> Vec<f64> {
    let mut h = raw.to_vec();
    let len = h.len() as i64;
    for _ in 0..2 {
        let prev = h.clone();
        for (i, v) in h.iter_mut().enumerate() {
            let mut sum = 0.0;
            for o in -5..=5i64 {
                sum += prev[((i as i64 + o + len) % len) as usize];
            }
            *v = sum / 11.0;
        }
    }
    h
}

/// The file of the heights, from the lap `lap` (lon/lat) round `origin`, and a function that gives the
/// elevations of a list of points (lon/lat). Returns the JSON text and the line to print.
pub fn build(
    origin: [f64; 2],
    lap: &[[f64; 2]],
    margin: f64,
    step: f64,
    elevations: &mut dyn FnMut(&[[f64; 2]]) -> Result<Elevations>,
) -> Result<(String, String)> {
    let m_lat = PI / 180.0 * 6371000.0;
    let m_lon = m_lat * js::cos(origin[1] * PI / 180.0);
    let to_metres = |p: &[f64; 2]| [(p[0] - origin[0]) * m_lon, -(p[1] - origin[1]) * m_lat];
    let to_lon_lat = |x: f64, z: f64| [origin[0] + x / m_lon, origin[1] - z / m_lat];

    let raw: Vec<f64> = elevations(lap)?.into_iter().map(|v| v.unwrap_or(f64::NAN)).collect();
    let h = smooth(&raw);
    let base = h.iter().copied().fold(f64::INFINITY, js::min);
    let top = h.iter().copied().fold(f64::NEG_INFINITY, js::max);
    // the land: a square grid round the lap
    let m: Vec<[f64; 2]> = lap.iter().map(to_metres).collect();
    let (min_x, max_x) = m.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (js::min(a.0, p[0]), js::max(a.1, p[0])));
    let (min_z, max_z) = m.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (js::min(a.0, p[1]), js::max(a.1, p[1])));
    let x0 = ((min_x - margin) / step).floor() * step;
    let z0 = ((min_z - margin) / step).floor() * step;
    let cols = ((max_x + margin - x0) / step).ceil() as usize + 1;
    let rows = ((max_z + margin - z0) / step).ceil() as usize + 1;
    let mut cells = Vec::with_capacity(cols * rows);
    for i in 0..cols {
        for j in 0..rows {
            cells.push(to_lon_lat(x0 + i as f64 * step, z0 + j as f64 * step));
        }
    }
    let land = elevations(&cells)?;
    let out = obj(vec![
        ("source", s("Heights: EU-DEM v1.1, produced using Copernicus data and information funded by the European Union; fetched from opentopodata.org by tools/heights.js.")),
        ("base", n(fix(base, 1))),
        ("lap", Value::Array(h.iter().map(|v| n(fix(v - base, 2))).collect())),
        (
            "grid",
            obj(vec![
                ("x0", n(x0)),
                ("z0", n(z0)),
                ("step", n(step)),
                ("cols", n(cols as f64)),
                ("rows", n(rows as f64)),
                ("h", nums(&land.iter().map(|v| fix(v.unwrap_or(base) - base, 1)).collect::<Vec<_>>())), // h[i * rows + j]
            ]),
        ),
    ]);
    let line = format!(
        "Lap from {} m to {} m above sea level; land grid {} x {} every {} m",
        js::to_fixed(base, 0),
        js::to_fixed(top, 0),
        cols,
        rows,
        js::num(step)
    );
    Ok((js::stringify(&out), line))
}

/// Asks opentopodata.org, 100 points at a time, one request a second, four tries each.
fn fetch(points: &[[f64; 2]]) -> Result<Vec<Option<f64>>> {
    let client = reqwest::blocking::Client::builder().user_agent("GoofyTrack goofy-circuits heights").build()?;
    let mut out = Vec::with_capacity(points.len());
    for chunk in points.chunks(100) {
        let url = format!("{API}{DATASET}?locations={}", locations(chunk));
        let mut got = None;
        for _ in 0..4 {
            std::thread::sleep(std::time::Duration::from_millis(1100));
            let res = client.get(&url).send().context("cannot reach opentopodata.org")?;
            let status = res.status();
            match res.bytes().map_err(anyhow::Error::from).and_then(|b| Ok(serde_json::from_slice::<Value>(&b)?)).and_then(|b| parse_response(&b)) {
                Ok(v) if v.len() == chunk.len() => {
                    got = Some(v);
                    break;
                }
                Ok(_) => println!("retry {status}: wrong number of results"),
                Err(e) => println!("retry {status} {e}"),
            }
        }
        out.extend(got.ok_or_else(|| anyhow!("The height service does not answer"))?);
        print!("\r{}/{} heights", out.len(), points.len());
    }
    println!();
    Ok(out)
}

/// `heights <circuit> [margin] [step]`
pub fn run(key: &str, margin: Option<f64>, step: Option<f64>, dirs: &Dirs) -> Result<()> {
    let file = dirs.map_in(&format!("{key}_points.json"));
    if !file.exists() {
        bail!("Usage: goofy-circuits circuit {key} --points, then goofy-circuits heights {key} [margin] [step]");
    }
    let pts = paths::read_json(&file)?;
    let origin = crate::circuit::pts2(&Value::Array(vec![pts["origin"].clone()]))[0];
    let lap = crate::circuit::pts2(&pts["lap"]);
    let (text, line) = build(origin, &lap, margin.filter(|m| *m != 0.0).unwrap_or(700.0), step.filter(|m| *m != 0.0).unwrap_or(100.0), &mut |p| fetch(p))?;
    paths::write(&dirs.map_out(&format!("{key}_heights.json")), text)?;
    println!("{line}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locations_are_lat_lon_with_six_decimals() {
        assert_eq!(locations(&[[6.8, 47.5], [-1.25, 2.0]]), "47.500000,6.800000|2.000000,-1.250000");
    }

    #[test]
    fn parses_the_answer() {
        let ok: Value = serde_json::from_str(r#"{"status":"OK","results":[{"elevation":312.5},{"elevation":null},{"elevation":7}]}"#).unwrap();
        assert_eq!(parse_response(&ok).unwrap(), vec![Some(312.5), None, Some(7.0)]);
        let bad: Value = serde_json::from_str(r#"{"status":"INVALID_REQUEST","error":"Too many"}"#).unwrap();
        assert_eq!(parse_response(&bad).unwrap_err().to_string(), "Too many");
    }

    #[test]
    fn smooths_a_closed_lap() {
        let flat = smooth(&[5.0; 20]);
        assert!(flat.iter().all(|v| (v - 5.0).abs() < 1e-12));
        let mut spike = vec![0.0; 22];
        spike[0] = 11.0;
        let s = smooth(&spike);
        assert!((s[21] - 11.0 * 10.0 / 121.0).abs() < 1e-12);
        assert!((s.iter().sum::<f64>() - 11.0).abs() < 1e-9);
    }

    #[test]
    fn builds_the_file_without_network() {
        let origin = [6.0, 47.0];
        let lap: Vec<[f64; 2]> = (0..12).map(|i| [6.0 + i as f64 * 1e-4, 47.0 + (i % 3) as f64 * 1e-4]).collect();
        let mut calls = 0;
        let mut flat = |p: &[[f64; 2]]| -> Result<Vec<Option<f64>>> {
            calls += 1;
            Ok(p.iter().enumerate().map(|(i, _)| if i == 0 && calls == 2 { None } else { Some(100.0 + calls as f64) }).collect())
        };
        let (text, line) = build(origin, &lap, 200.0, 100.0, &mut flat).unwrap();
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["base"].as_f64(), Some(101.0));
        assert_eq!(v["lap"].as_array().unwrap().len(), 12);
        let g = &v["grid"];
        let (cols, rows) = (g["cols"].as_u64().unwrap(), g["rows"].as_u64().unwrap());
        assert_eq!(g["h"].as_array().unwrap().len() as u64, cols * rows);
        assert_eq!(g["h"][0].as_f64(), Some(0.0)); // no data: the lap's lowest point
        assert_eq!(g["h"][1].as_f64(), Some(1.0));
        assert!(line.starts_with("Lap from 101 m to 101 m"));
    }
}
