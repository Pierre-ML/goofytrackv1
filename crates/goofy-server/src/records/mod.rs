// The leaderboards of the game: the tracks shipped with the mod (Killer Loop, Monaco GP...) and, since 2.29, the
// official tracks too. The game sends every record here, never to PolyTrack's server. The requests speak the same
// format as PolyTrack's server, so the game's own leaderboard screen shows them unchanged:
//
//   GET  /leaderboard?trackId=&skip=&amount=&userTokenHash=     a page of the board, and the player's own entry
//   GET  /leaderboardUserEntry?trackId=&userTokenHash=          the player's own entry, or null
//   GET  /recordings?ids=1,2                                    runs to replay (ghosts, "Watch")
//   POST /leaderboard   userToken, userTokenHash, nickname, countryCode, carStyle, trackId, frames, recording, [input=pad]
//   POST /invalidRecord userToken, userTokenHash, trackId, nickname, frames, build   a ghost that no longer replays
//   POST /carStyle      userToken, userTokenHash, trackId, frames, carStyle          (builds up to 2.28)
//   GET  /carStyles?trackId=&users=hash1,hash2                                        { hash: [frames, carStyle] }
//
// Only the game's tracks and the mod's circuits have a board (known): a record on another track is refused. Coins
// for a personal best, the best place on the profile cards and the podium badges only count the mod's own circuits.
//
// One entry per player and track: their best time. A player is known by the hash of their PolyTrack token; a
// record is only accepted with a secret derived from the token itself: the first record of a player ties the two.
//
// Kept as the JS server kept them (records.json or the gist "GoofyTrack records"), as plain JSON values so that
// every field written by either server survives.
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use crate::http::{Form, Out};
use crate::js::{self, Obj};
use crate::store::{self, Timer};

#[cfg(test)]
mod tests;

const MAX_FRAMES: f64 = 6e6; // the game's own limit is 100 minutes
const MAX_RECORDING: usize = 10000; // characters, as in the game
const MAX_ENTRIES_PER_TRACK: usize = 1000;
const MAX_STYLES: usize = 50000; // cars of official records kept, all tracks together
const MAX_STYLE_USERS: usize = 100; // players asked about at once
const FIRST_ID: f64 = 8e15; // far above the official record ids: the game tells them apart by value
pub const GIST_FILE: &str = "goofytrack-records.json";
pub const GIST_DESCRIPTION: &str = "GoofyTrack records";
const INVALID_REPORTS: usize = 2;

pub fn sha256(text: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(text.as_bytes()))
}
pub fn hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
pub fn country(s: &str) -> bool {
    s.len() == 2 && s.bytes().all(|b| b.is_ascii_alphabetic())
}

// "Anonymous": the name the game gives a new profile (refused since 2.24)
fn anonymous(nickname: Option<&Value>) -> bool {
    let n = match nickname {
        None | Some(Value::Null) => String::new(),
        v => js::to_string(v),
    };
    js::trim(&n).to_lowercase() == "anonymous"
}

// Records the team takes off the boards, by name and time in ms: PURGED_RECORDS="Julio:13985,...". By default those of
// an old account named Julio that no longer exists (Killer Loop 13.985, Monaco GP 1:48.884, Montbeliard 34.299), and
// Julio's Monaco GP 52.898, set before 2.19 put the car on the road at the start (it dropped from 0.35 m then): its
// ghost no longer replays, and its player will set a new one.
fn purged_records() -> Vec<(String, f64)> {
    let list = std::env::var("PURGED_RECORDS").unwrap_or_else(|_| "Julio:13985,Julio:108884,Julio:34299,Julio:52898".into());
    list.split(',')
        .filter(|s| !s.is_empty())
        .filter_map(|item| {
            let k = item.rfind(':');
            let (name, frames) = match k {
                Some(k) => (&item[..k], &item[k + 1..]),
                // lastIndexOf -1: slice(0, -1) and slice(0)
                None => (&item[..item.char_indices().last().map_or(0, |(i, _)| i)], item),
            };
            let nickname = js::trim(name).to_lowercase();
            let frames = js::str_to_number(frames);
            (!nickname.is_empty() && frames.is_finite()).then_some((nickname, frames))
        })
        .collect()
}

pub struct Records {
    pub data: Value,
    style_count: usize,
    pub ready: bool,
    pub timer: Timer,
    pub file: PathBuf,
    pub gist_id: Option<String>,
    pub gist: bool,
    known: Option<HashSet<String>>,
    mod_tracks: HashSet<String>,
    purged: Vec<(String, f64)>,
}

// what a POST answered, and the personal best on a circuit of the mod to pay (economy.rs), if any
pub struct Posted {
    pub status: u16,
    pub out: Out,
    pub record: Option<String>,
}

fn entries_mut<'a>(data: &'a mut Value, track: &str) -> Option<&'a mut Vec<Value>> {
    js::get_mut(data, "tracks").and_then(|t| js::get_mut(t, track)).and_then(Value::as_array_mut)
}
fn uid(e: &Value) -> Option<&str> {
    js::str_of(js::get(e, "userId"))
}
fn frames(e: &Value) -> f64 {
    js::f64_of(js::get(e, "frames"))
}
fn position_of(entries: &[Value], user: Option<&str>) -> usize {
    user.and_then(|u| entries.iter().position(|e| uid(e) == Some(u))).map_or(0, |i| i + 1)
}
fn user_entry(entries: &[Value], user: Option<&str>) -> Value {
    match user.and_then(|u| entries.iter().position(|e| uid(e) == Some(u))) {
        None => Value::Null,
        Some(i) => Obj::new()
            .set("position", i + 1)
            .opt("frames", js::get(&entries[i], "frames").cloned())
            .opt("id", js::get(&entries[i], "id").cloned())
            .done(),
    }
}
fn is_pad(e: &Value) -> bool {
    js::str_of(js::get(e, "input")) == Some("pad")
}
fn public_entry(e: &Value) -> Value {
    let mut o = Obj::new();
    for k in ["id", "userId", "nickname", "countryCode", "frames", "time", "carStyle"] {
        o = o.opt(k, js::get(e, k).cloned());
    }
    o = o.set("verifiedState", 1); // 1 = Verified: nobody re-simulates the runs here
    if is_pad(e) {
        o = o.set("input", "pad"); // set with a controller (2.31): a mark on the board
    }
    o.done()
}
fn sort_entries(entries: &mut [Value]) {
    entries.sort_by(|a, b| {
        let by = |x: f64| x.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal);
        let d = by(frames(a) - frames(b));
        if d.is_ne() {
            return d;
        }
        let t = js::to_string(js::get(a, "time")).cmp(&js::to_string(js::get(b, "time")));
        if t.is_ne() {
            return t;
        }
        by(js::f64_of(js::get(a, "id")) - js::f64_of(js::get(b, "id")))
    });
}

impl Records {
    pub fn new(gist: bool) -> Records {
        let known = store::string_list(store::static_json("official_tracks.json")).map(|l| l.into_iter().collect());
        if known.is_none() {
            eprintln!("records: official_tracks.json missing: no board accepts records");
        }
        let mod_tracks = store::string_list(store::static_json("mod_tracks.json")).unwrap_or_default().into_iter().collect();
        Records::with_tracks(gist, known, mod_tracks)
    }
    pub fn with_tracks(gist: bool, known: Option<HashSet<String>>, mod_tracks: HashSet<String>) -> Records {
        Records {
            data: json!({ "nextId": FIRST_ID as u64, "tracks": {}, "keys": {}, "styles": {} }),
            style_count: 0,
            ready: false,
            timer: Timer::default(),
            file: store::state_file("RECORDS_FILE", "records.json"),
            gist_id: std::env::var("GIST_ID").ok().filter(|s| !s.is_empty()),
            gist,
            known,
            mod_tracks,
            purged: purged_records(),
        }
    }
    pub fn known_track(&self, id: &str) -> bool {
        self.known.as_ref().is_some_and(|k| k.contains(id))
    }
    pub fn mod_track(&self, id: &str) -> bool {
        self.mod_tracks.contains(id)
    }
    fn tracks(&self) -> &Map<String, Value> {
        static EMPTY: std::sync::LazyLock<Map<String, Value>> = std::sync::LazyLock::new(Map::new);
        js::get(&self.data, "tracks").and_then(Value::as_object).unwrap_or(&EMPTY)
    }
    fn board(&self, track: Option<&str>) -> &[Value] {
        let key = track.unwrap_or("null");
        self.tracks().get(key).and_then(Value::as_array).map_or(&[], Vec::as_slice)
    }
    pub fn snapshot(&self) -> String {
        js::stringify(&self.data)
    }

    // ---------------------------------------------------------------- loading
    // the data read (None: nothing kept yet), cleaned up as the JS server did
    pub fn loaded(&mut self, data: Option<Value>) {
        if let Some(d) = data {
            self.data = d;
        }
        let mut dropped = 0;
        let mut removed = 0;
        let purged = self.purged.clone();
        let is_purged = |e: &Value| {
            let name = match js::get(e, "nickname") {
                None | Some(Value::Null) => String::new(),
                v => js::to_string(v),
            };
            let name = js::trim(&name).to_lowercase();
            purged.iter().any(|(n, f)| *f == frames(e) && *n == name)
        };
        let tracks = js::obj(js::obj(&mut self.data).entry("tracks").or_insert_with(|| json!({})));
        let ids: Vec<String> = tracks.keys().cloned().collect();
        for id in ids {
            let entries = tracks.get(&id).and_then(Value::as_array).cloned().unwrap_or_default();
            let kept: Vec<Value> = entries.iter().filter(|e| !anonymous(js::get(e, "nickname"))).cloned().collect();
            dropped += entries.len() - kept.len();
            for e in kept.iter().filter(|e| is_purged(e)) {
                println!("records: {} {} ms on {id} taken off the board (PURGED_RECORDS)", js::to_string(js::get(e, "nickname")), js::to_string(js::get(e, "frames")));
            }
            let left: Vec<Value> = kept.iter().filter(|e| !is_purged(e)).cloned().collect();
            removed += kept.len() - left.len();
            if left.is_empty() {
                tracks.shift_remove(&id);
            } else {
                tracks.insert(id, Value::Array(left));
            }
        }
        if dropped > 0 {
            println!("records: {dropped} \"Anonymous\" record(s) dropped");
        }
        if dropped > 0 || removed > 0 {
            self.timer.schedule();
        }
        let count: usize = self.tracks().values().map(|t| t.as_array().map_or(0, Vec::len)).sum();
        let root = js::obj(&mut self.data);
        js::nullish_assign(root, "styles", || json!({}));
        self.style_count = js::get(&self.data, "styles").and_then(Value::as_object).map_or(0, |s| s.values().map(|t| t.as_object().map_or(0, Map::len)).sum());
        println!("records: {count} on {} track(s), {} car(s) of official records", self.tracks().len(), self.style_count);
        self.ready = true;
    }

    // ---------------------------------------------------------------- board
    pub fn leaderboard(&self, q: &Form) -> Value {
        let entries = self.board(q.get("trackId"));
        let skip = js::parse_int(q.get("skip"));
        let skip = if skip.is_nan() || skip == 0.0 { 0.0 } else { skip.max(0.0) };
        let amount = js::parse_int(q.get("amount"));
        let amount = if amount.is_nan() || amount == 0.0 { 20.0 } else { amount }.clamp(0.0, 100.0);
        let from = (skip as usize).min(entries.len());
        let to = ((skip + amount) as usize).min(entries.len()).max(from);
        json!({
            "total": entries.len(),
            "entries": entries[from..to].iter().map(public_entry).collect::<Vec<_>>(),
            "userEntry": user_entry(entries, q.get("userTokenHash")),
        })
    }

    pub fn user_entry(&self, q: &Form) -> Value {
        user_entry(self.board(q.get("trackId")), q.get("userTokenHash"))
    }

    pub fn recordings(&self, q: &Form) -> Value {
        let ids = q.get("ids").filter(|s| !s.is_empty()).unwrap_or("");
        let mut by_id: HashMap<u64, &Value> = HashMap::new();
        for entries in self.tracks().values() {
            for e in entries.as_array().into_iter().flatten() {
                by_id.insert((js::f64_of(js::get(e, "id")) + 0.0).to_bits(), e);
            }
        }
        Value::Array(
            ids.split(',')
                .take(50)
                .map(|id| match by_id.get(&(js::str_to_number(id) + 0.0).to_bits()) {
                    Some(e) => {
                        let mut o = Obj::new()
                            .opt("recording", js::get(e, "recording").cloned())
                            .opt("frames", js::get(e, "frames").cloned())
                            .set("verifiedState", 1)
                            .opt("carStyle", js::get(e, "carStyle").cloned());
                        if is_pad(e) {
                            o = o.set("input", "pad");
                        }
                        o.done()
                    }
                    None => Value::Null,
                })
                .collect(),
        )
    }

    // the secret derived from the player's token: the first one sent ties it to their id
    fn signed_by(&mut self, user: &str, secret: &str) -> bool {
        let key = sha256(secret);
        let keys = js::obj(js::obj(&mut self.data).entry("keys").or_insert_with(|| json!({})));
        js::nullish_assign(keys, user, || Value::String(key.clone()));
        js::str_of(keys.get(user)) == Some(key.as_str())
    }

    pub fn submit(&mut self, form: &Form, now: f64) -> Posted {
        let posted = |status, out: &str| Posted { status, out: out.into(), record: None };
        let (track, user, secret) = (form.get("trackId"), form.get("userTokenHash"), form.get("userToken"));
        let frames = js::param_number(form.get("frames"));
        let (recording, car_style) = (form.get("recording"), form.get("carStyle"));
        let nickname = js::slice(js::trim(form.get("nickname").unwrap_or("")), 32);
        let country_code = form.get("countryCode");
        if !hex64(track.unwrap_or("")) || !hex64(user.unwrap_or("")) || !hex64(secret.unwrap_or("")) {
            return posted(400, "bad request");
        }
        let (track, user, secret) = (track.unwrap(), user.unwrap(), secret.unwrap());
        if !js::is_safe_integer(frames) || frames <= 0.0 || frames > MAX_FRAMES {
            return posted(400, "bad frames");
        }
        let Some(recording) = recording.filter(|r| !r.is_empty() && js::len(r) < MAX_RECORDING) else {
            return posted(400, "bad recording");
        };
        let Some(car_style) = car_style.filter(|c| js::len(c) <= 200 && !nickname.is_empty()) else {
            return posted(400, "bad profile");
        };
        if anonymous(Some(&Value::String(nickname.clone()))) {
            return posted(400, "anonymous");
        }
        if country_code.is_some_and(|c| !country(c)) {
            return posted(400, "bad country");
        }
        if !self.known_track(track) {
            return posted(404, "no board for this track");
        }
        if !self.signed_by(user, secret) {
            return posted(403, "wrong token");
        }
        let cc = country_code.filter(|c| !c.is_empty()).map_or(Value::Null, |c| Value::String(c.into()));
        let tracks = js::obj(js::obj(&mut self.data).entry("tracks").or_insert_with(|| json!({})));
        if !tracks.contains_key(track) {
            tracks.insert(track.into(), json!([]));
        }
        let entries = entries_mut(&mut self.data, track).unwrap();
        let previous = position_of(entries, Some(user));
        let old = entries.iter().position(|e| uid(e) == Some(user));
        if let Some(i) = old {
            let e = &mut entries[i];
            if self::frames(e) <= frames {
                // not better: keep the entry and the car it was set with, refresh the name shown on it
                let id = js::get(e, "id").cloned();
                if js::get(e, "nickname") != Some(&Value::String(nickname.clone())) || !js::get(e, "countryCode").is_some_and(|c| js::strict_eq(c, &cc)) {
                    let m = js::obj(e);
                    m.insert("nickname".into(), Value::String(nickname));
                    m.insert("countryCode".into(), cc);
                    self.timer.schedule();
                }
                let out = Obj::new().opt("uploadId", id).set("previousPosition", previous).set("newPosition", previous).done();
                return Posted { status: 200, out: out.into(), record: None };
            }
        }
        if old.is_none() && entries.len() >= MAX_ENTRIES_PER_TRACK && frames >= self::frames(entries.last().unwrap()) {
            return posted(507, "board full");
        }
        // the build it was set with (2.26): a ghost that fails on the very same build is not the track's fault
        let build = js::slice(form.get("build").unwrap_or(""), 80);
        let next_id = js::f64_of(js::get(&self.data, "nextId"));
        js::obj(&mut self.data).insert("nextId".into(), js::num(next_id + 1.0));
        // the controller it was driven with (2.31): the board shows a mark next to the name
        let pad = form.get("input") == Some("pad");
        let mut entry = json!({
            "id": js::num(next_id), "userId": user, "nickname": nickname, "countryCode": cc, "carStyle": car_style,
            "frames": js::num(frames), "recording": recording, "time": js::iso(now),
            "build": if build.is_empty() { Value::Null } else { Value::String(build) },
        });
        if pad {
            js::obj(&mut entry).insert("input".into(), json!("pad"));
        }
        let entries = entries_mut(&mut self.data, track).unwrap();
        if let Some(i) = old {
            entries.remove(i);
        }
        entries.push(entry);
        sort_entries(entries);
        entries.truncate(MAX_ENTRIES_PER_TRACK);
        let position = position_of(entries, Some(user));
        self.timer.schedule();
        println!("records: {nickname} {} ms on {} (P{position})", js::fmt_number(frames), &track[..8]);
        let out = json!({ "uploadId": js::num(next_id), "previousPosition": previous, "newPosition": position });
        // a personal best on a circuit of the mod: coins (economy.rs)
        let record = self.mod_track(track).then(|| user.to_string());
        Posted { status: 200, out: out.into(), record }
    }

    // A player's game found that the ghost of this record does not reach the finish in its time. Once
    // INVALID_REPORTS players on a build other than the record's have reported it, it is taken off the board.
    pub fn report_invalid(&mut self, form: &Form) -> (u16, Out) {
        let (track, user, secret) = (form.get("trackId").unwrap_or(""), form.get("userTokenHash").unwrap_or(""), form.get("userToken").unwrap_or(""));
        let frames = js::param_number(form.get("frames"));
        let nickname = js::trim(form.get("nickname").unwrap_or("")).to_lowercase();
        let build = js::slice(form.get("build").unwrap_or(""), 80);
        if !hex64(track) || !hex64(user) || !hex64(secret) || !js::is_safe_integer(frames) || nickname.is_empty() {
            return (400, "bad request".into());
        }
        let key = js::get(&self.data, "keys").and_then(|k| js::get(k, user)).filter(|k| !k.is_null());
        if key.is_none() || js::str_of(key) != Some(sha256(secret).as_str()) {
            return (403, "unknown player".into());
        }
        let Some(entries) = entries_mut(&mut self.data, track) else {
            return (200, json!({ "removed": false }).into());
        };
        let found = entries.iter().position(|e| {
            self::frames(e) == frames && {
                let n = js::string_or_empty(js::get(e, "nickname"));
                js::trim(&n).to_lowercase() == nickname
            }
        });
        let Some(i) = found else {
            return (200, json!({ "removed": false }).into());
        };
        let entry = &mut entries[i];
        if js::truthy(js::get(entry, "build")) && !build.is_empty() && js::str_of(js::get(entry, "build")) == Some(build.as_str()) {
            return (200, json!({ "removed": false, "sameBuild": true }).into());
        }
        let mut by: Vec<Value> = js::get(entry, "invalidBy").and_then(Value::as_array).cloned().unwrap_or_default();
        by.push(Value::String(user.into()));
        let mut seen = HashSet::new();
        by.retain(|x| seen.insert(js::stringify(x)));
        let reports = by.len();
        js::obj(entry).insert("invalidBy".into(), Value::Array(by));
        if reports < INVALID_REPORTS {
            self.timer.schedule();
            return (200, json!({ "removed": false, "reports": reports }).into());
        }
        let gone = entries.remove(i);
        if entries.is_empty() {
            js::obj(js::get_mut(&mut self.data, "tracks").unwrap()).shift_remove(track);
        }
        self.timer.schedule();
        println!("records: {} {} ms on {} taken off the board (its ghost no longer replays)", js::to_string(js::get(&gone, "nickname")), js::to_string(js::get(&gone, "frames")), &track[..8]);
        (200, json!({ "removed": true }).into())
    }

    // the car of a player's best run seen on an official board (the first car of a time stays)
    pub fn submit_style(&mut self, form: &Form) -> (u16, Out) {
        let (track, user, secret) = (form.get("trackId"), form.get("userTokenHash"), form.get("userToken"));
        let frames = js::param_number(form.get("frames"));
        if !hex64(track.unwrap_or("")) || !hex64(user.unwrap_or("")) || !hex64(secret.unwrap_or("")) {
            return (400, "bad request".into());
        }
        let (track, user, secret) = (track.unwrap(), user.unwrap(), secret.unwrap());
        if !js::is_safe_integer(frames) || frames <= 0.0 || frames > MAX_FRAMES {
            return (400, "bad frames".into());
        }
        let Some(car) = form.get("carStyle").filter(|c| !c.is_empty() && js::len(c) <= 200) else {
            return (400, "bad car".into());
        };
        if !self.known_track(track) {
            return (404, "no board for this track".into());
        }
        if !self.signed_by(user, secret) {
            return (403, "wrong token".into());
        }
        let styles = js::obj(js::obj(&mut self.data).entry("styles").or_insert_with(|| json!({})));
        let old = styles.get(track).and_then(|c| js::get(c, user)).filter(|o| !o.is_null());
        if let Some(o) = old
            && js::f64_of(o.get(0)) <= frames {
                return (200, json!({ "kept": false }).into());
            }
        if old.is_none() && self.style_count >= MAX_STYLES {
            return (507, "full".into());
        }
        if old.is_none() {
            self.style_count += 1;
        }
        let cars = js::obj(styles.entry(track).or_insert_with(|| json!({})));
        cars.insert(user.into(), json!([js::num(frames), car]));
        self.timer.schedule();
        (200, json!({ "kept": true }).into())
    }

    pub fn styles(&self, q: &Form) -> Value {
        let track = q.get("trackId").unwrap_or("null");
        let cars = js::get(&self.data, "styles").and_then(|s| js::get(s, track));
        let mut out = Map::new();
        for user in q.get("users").filter(|s| !s.is_empty()).unwrap_or("").split(',').take(MAX_STYLE_USERS) {
            if let Some(c) = cars.and_then(|c| js::get(c, user)) {
                out.insert(user.into(), c.clone());
            }
        }
        Value::Object(out)
    }

    // ---------------------------------------------------------------- http
    pub fn route(path: &str) -> bool {
        matches!(path, "/leaderboard" | "/leaderboardUserEntry" | "/recordings" | "/carStyle" | "/carStyles" | "/invalidRecord")
    }

    // a player's best place on the mod's boards: { position, trackId } or null (profile cards)
    pub fn best_of(&self, user: &str, preferred: Option<&str>) -> Option<(usize, String)> {
        let mut best: Option<(usize, String)> = None;
        for (track, entries) in self.tracks() {
            if !self.mod_track(track) {
                continue;
            }
            let position = position_of(entries.as_array().map_or(&[], Vec::as_slice), Some(user));
            if position > 0 && best.as_ref().is_none_or(|(p, _)| position < *p || (position == *p && Some(track.as_str()) == preferred)) {
                best = Some((position, track.clone()));
            }
        }
        best
    }

    // the mod's circuits where a player is on the podium: (trackId, 1..3), first places first
    pub fn podium_of(&self, user: &str) -> Vec<(String, usize)> {
        let mut out: Vec<(String, usize)> = self
            .tracks()
            .iter()
            .filter(|(t, _)| self.mod_track(t))
            .map(|(t, e)| (t.clone(), position_of(e.as_array().map_or(&[], Vec::as_slice), Some(user))))
            .filter(|(_, p)| (1..=3).contains(p))
            .collect();
        out.sort_by_key(|(_, p)| *p);
        out
    }

    pub fn track_count(&self) -> usize {
        self.tracks().len()
    }
}
