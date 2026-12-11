// Time trial tournaments ("tournoi chrono"): a player opens one on a track for a set time (10 minutes to 3 days),
// everybody drives that track whenever they like, and the best time set during that time wins.
//
//   GET  /tournaments?userTokenHash=        { serverTime, tournaments: [...] }: the open ones and those of the last days
//   POST /tournaments/create                userToken, userTokenHash, nickname, countryCode, trackId, trackName, minutes,
//                                           session: a GoofyTrack creator's account session makes it a special tournament
//   POST /tournaments/time                  userToken, userTokenHash, nickname, countryCode, id, frames
//   POST /tournaments/stop                  userToken, userTokenHash, id: the host ends it now
//
// A special tournament that ended pays its players in Goofy Coins (economy.rs): settle() hands each one ended since
// SETTLE_FROM and not paid yet to the accounts.
//
// A player is known by the hash of their PolyTrack token, signed with a secret derived from the token, as for the
// records. Kept in tournaments.json or the gist "GoofyTrack tournaments", as the JS server kept them.
use serde_json::{Value, json};
use std::path::PathBuf;

use crate::http::{Form, Out};
use crate::js::{self, Obj};
use crate::records::{country, hex64, sha256};
use crate::store::{self, Timer};

#[cfg(test)]
mod tests;

const MIN_MINUTES: f64 = 10.0;
const MAX_MINUTES: f64 = 3.0 * 24.0 * 60.0;
const MAX_OPEN: usize = 50; // tournaments open at once, all hosts together
const MAX_OPEN_PER_HOST: usize = 3;
const MAX_ENTRIES: usize = 500; // players per tournament
const MAX_FRAMES: f64 = 6e6;
const GRACE: f64 = 15.0 * 1000.0; // a run finished just before the end may arrive a little after it
const KEEP_DONE: f64 = 7.0 * 24.0 * 3600.0 * 1000.0; // finished tournaments listed this long
const FORGET: f64 = 30.0 * 24.0 * 3600.0 * 1000.0; // and kept this long
const BOARD_SIZE: usize = 50; // entries sent with each tournament
pub const GIST_FILE: &str = "goofytrack-tournaments.json";
pub const GIST_DESCRIPTION: &str = "GoofyTrack tournaments";
fn settle_from() -> f64 {
    js::utc(2026, 11, 5) // the coins came with 2.27: the tournaments ended before pay nothing
}

pub struct Tournaments {
    pub data: Value, // { nextId, list, keys }
    pub ready: bool,
    pub timer: Timer,
    pub file: PathBuf,
    pub gist_id: Option<String>,
}

fn end(x: &Value) -> f64 {
    js::f64_of(js::get(x, "end"))
}
fn list_mut(data: &mut Value) -> &mut Vec<Value> {
    js::arr(js::obj(data), "list")
}
fn list_of(data: &Value) -> &[Value] {
    js::get(data, "list").and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

impl Tournaments {
    pub fn new() -> Tournaments {
        Tournaments {
            data: json!({ "nextId": 1, "list": [], "keys": {} }),
            ready: false,
            timer: Timer::default(),
            file: store::state_file("TOURNAMENTS_FILE", "tournaments.json"),
            gist_id: std::env::var("TOURNAMENTS_GIST_ID").ok().filter(|s| !s.is_empty()),
        }
    }
    pub fn snapshot(&self) -> String {
        js::stringify(&self.data)
    }
    pub fn loaded(&mut self, data: Option<Value>, now: f64) {
        if let Some(d) = data {
            self.data = d;
        }
        let root = js::obj(&mut self.data);
        if !root.get("list").is_some_and(Value::is_array) {
            root.insert("list".into(), json!([]));
        }
        js::nullish_assign(root, "keys", || json!({}));
        println!("tournaments: {} kept ({} open)", list_of(&self.data).len(), self.open(now));
        self.ready = true;
    }
    pub fn open(&self, t: f64) -> usize {
        list_of(&self.data).iter().filter(|x| end(x) > t).count()
    }
    fn prune(&mut self, t: f64) {
        let list = list_mut(&mut self.data);
        let before = list.len();
        list.retain(|x| end(x) > t - FORGET);
        if list.len() != before {
            self.timer.schedule();
        }
    }
    fn signed_by(&mut self, user: &str, secret: &str) -> bool {
        let key = sha256(secret);
        let keys = js::obj(js::obj(&mut self.data).entry("keys").or_insert_with(|| json!({})));
        if keys.get(user).is_none_or(Value::is_null) {
            keys.insert(user.into(), json!(key));
            self.timer.schedule();
        }
        js::get(&self.data, "keys").and_then(|k| js::get(k, user)).and_then(Value::as_str) == Some(key.as_str())
    }
    // the player of a request: { userId, nickname, countryCode }
    fn player(&mut self, form: &Form) -> Result<Value, (u16, Out)> {
        let (user, secret) = (form.get("userTokenHash").unwrap_or(""), form.get("userToken").unwrap_or(""));
        let nickname = js::slice(js::trim(form.get("nickname").unwrap_or("")), 32);
        let cc = form.get("countryCode");
        if !hex64(user) || !hex64(secret) {
            return Err((400, "bad request".into()));
        }
        if cc.is_some_and(|c| !c.is_empty() && !country(c)) {
            return Err((400, "bad country".into()));
        }
        if !self.signed_by(user, secret) {
            return Err((403, "wrong token".into()));
        }
        let cc = cc.filter(|c| !c.is_empty()).map_or(Value::Null, |c| json!(c.to_lowercase()));
        Ok(json!({ "userId": user, "nickname": if nickname.is_empty() { "?".to_string() } else { nickname }, "countryCode": cc }))
    }
    fn find(&self, id: Option<&str>) -> Option<usize> {
        let id = js::param_number(id);
        list_of(&self.data).iter().position(|x| js::f64_of(js::get(x, "id")) == id)
    }

    pub fn public(x: &Value, user: Option<&str>, t: f64) -> Value {
        let done = end(x) <= t;
        let entries = js::get(x, "entries").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
        let position = user.and_then(|u| entries.iter().position(|e| js::str_of(js::get(e, "userId")) == Some(u)));
        let host = js::get(x, "host");
        let hf = |k: &str| host.and_then(|h| js::get(h, k)).cloned();
        let ef = |e: &Value, k: &str| js::get(e, k).cloned();
        let winner = (done && !entries.is_empty()).then(|| {
            let w = &entries[0];
            Obj::new().opt("nickname", ef(w, "nickname")).opt("countryCode", ef(w, "countryCode")).opt("frames", ef(w, "frames")).opt("userId", ef(w, "userId")).done()
        });
        let host_self = matches!((host.and_then(|h| js::get(h, "userId")), user), (Some(Value::String(h)), Some(u)) if h == u);
        Obj::new()
            .opt("id", ef(x, "id"))
            .opt("trackId", ef(x, "trackId"))
            .opt("trackName", ef(x, "trackName"))
            .set("host", Obj::new().opt("nickname", hf("nickname")).opt("countryCode", hf("countryCode")).set("self", host_self).done())
            .set("start", js::iso(js::f64_of(js::get(x, "start"))))
            .set("end", js::iso(end(x)))
            .set("done", done)
            .set("stopped", js::truthy(js::get(x, "stopped")))
            .set("special", js::truthy(js::get(x, "special")))
            .set("total", entries.len())
            .set(
                "entries",
                entries
                    .iter()
                    .take(BOARD_SIZE)
                    .map(|e| Obj::new().opt("nickname", ef(e, "nickname")).opt("countryCode", ef(e, "countryCode")).opt("frames", ef(e, "frames")).done())
                    .collect::<Vec<_>>(),
            )
            .set("self", position.map_or(Value::Null, |p| Obj::new().set("position", p + 1).opt("frames", ef(&entries[p], "frames")).done()))
            .set("winner", winner.unwrap_or(Value::Null))
            .done()
    }

    pub fn list(&mut self, q: &Form, t: f64) -> Value {
        self.prune(t);
        let user = q.get("userTokenHash").filter(|u| hex64(u));
        let mut shown: Vec<&Value> = list_of(&self.data).iter().filter(|x| end(x) > t - KEEP_DONE).collect();
        shown.sort_by(|a, b| {
            let (ao, bo) = (end(a) > t, end(b) > t);
            let d = if ao != bo {
                if ao { -1.0 } else { 1.0 }
            } else if ao {
                end(a) - end(b)
            } else {
                end(b) - end(a)
            };
            d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
        });
        json!({ "serverTime": js::iso(t), "tournaments": shown.iter().map(|x| Self::public(x, user, t)).collect::<Vec<_>>() })
    }

    // creator: whether the session sent is a creator's (accounts.rs), for a special tournament
    pub fn create(&mut self, form: &Form, creator: bool, t: f64) -> (u16, Out) {
        let who = match self.player(form) {
            Ok(w) => w,
            Err(e) => return e,
        };
        let track = form.get("trackId").unwrap_or("");
        let name = js::slice(js::trim(form.get("trackName").unwrap_or("")), 64);
        let minutes = js::param_number(form.get("minutes"));
        if !hex64(track) || name.is_empty() {
            return (400, "bad track".into());
        }
        if !js::is_integer(minutes) || minutes < MIN_MINUTES || minutes > MAX_MINUTES {
            return (400, "bad duration".into());
        }
        let user = js::to_string(js::get(&who, "userId"));
        let running: Vec<&Value> = list_of(&self.data).iter().filter(|x| end(x) > t).collect();
        if running.len() >= MAX_OPEN {
            return (507, "too many tournaments".into());
        }
        if running.iter().filter(|x| js::get(x, "host").and_then(|h| js::get(h, "userId")).and_then(Value::as_str) == Some(user.as_str())).count() >= MAX_OPEN_PER_HOST {
            return (429, "too many tournaments for this host".into());
        }
        let id = js::f64_of(js::get(&self.data, "nextId"));
        js::obj(&mut self.data).insert("nextId".into(), js::num(id + 1.0));
        let nick = js::to_string(js::get(&who, "nickname"));
        let x = json!({
            "id": js::num(id), "trackId": track, "trackName": name, "host": who, "start": js::num(t), "end": js::num(t + minutes * 60000.0),
            "stopped": false, "special": creator, "entries": [],
        });
        let out = Self::public(&x, Some(&user), t);
        list_mut(&mut self.data).push(x);
        self.timer.schedule();
        println!("tournaments: #{}{} by {nick} on {name}, {} min", js::fmt_number(id), if creator { " (special)" } else { "" }, js::fmt_number(minutes));
        (200, out.into())
    }

    pub fn time(&mut self, form: &Form, t: f64) -> (u16, Out) {
        let who = match self.player(form) {
            Ok(w) => w,
            Err(e) => return e,
        };
        let user = js::to_string(js::get(&who, "userId"));
        let Some(i) = self.find(form.get("id")) else {
            return (404, "no such tournament".into());
        };
        let frames = js::param_number(form.get("frames"));
        if !js::is_safe_integer(frames) || frames <= 0.0 || frames > MAX_FRAMES {
            return (400, "bad frames".into());
        }
        let x = &mut list_mut(&mut self.data)[i];
        let start = js::f64_of(js::get(x, "start"));
        let grace = if js::truthy(js::get(x, "stopped")) { 0.0 } else { GRACE };
        if t < start || t > end(x) + grace {
            return (409, "tournament closed".into());
        }
        let entries = js::arr(js::obj(x), "entries");
        let old = entries.iter().position(|e| js::str_of(js::get(e, "userId")) == Some(user.as_str()));
        if let Some(o) = old {
            let e = &mut entries[o];
            if js::f64_of(js::get(e, "frames")) <= frames {
                let (n, c) = (js::get(&who, "nickname").cloned().unwrap(), js::get(&who, "countryCode").cloned().unwrap());
                if js::get(e, "nickname") != Some(&n) || !js::get(e, "countryCode").is_some_and(|x| js::strict_eq(x, &c)) {
                    let m = js::obj(e);
                    m.insert("nickname".into(), n);
                    m.insert("countryCode".into(), c);
                    self.timer.schedule();
                }
                return (200, Self::public(&list_mut(&mut self.data)[i], Some(&user), t).into());
            }
        }
        if old.is_none() && entries.len() >= MAX_ENTRIES && frames >= js::f64_of(entries.last().and_then(|e| js::get(e, "frames"))) {
            return (507, "board full".into());
        }
        if let Some(o) = old {
            entries.remove(o);
        }
        entries.push(Obj::new().spread(&who).set("frames", js::num(frames)).set("time", js::iso(t)).done());
        entries.sort_by(|a, b| {
            let d = js::f64_of(js::get(a, "frames")) - js::f64_of(js::get(b, "frames"));
            d.partial_cmp(&0.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| js::to_string(js::get(a, "time")).cmp(&js::to_string(js::get(b, "time"))))
        });
        entries.truncate(MAX_ENTRIES);
        self.timer.schedule();
        (200, Self::public(&list_mut(&mut self.data)[i], Some(&user), t).into())
    }

    pub fn stop(&mut self, form: &Form, t: f64) -> (u16, Out) {
        let who = match self.player(form) {
            Ok(w) => w,
            Err(e) => return e,
        };
        let user = js::to_string(js::get(&who, "userId"));
        let Some(i) = self.find(form.get("id")) else {
            return (404, "no such tournament".into());
        };
        let x = &mut list_mut(&mut self.data)[i];
        if js::get(x, "host").and_then(|h| js::get(h, "userId")).and_then(Value::as_str) != Some(user.as_str()) {
            return (403, "not the host".into());
        }
        if end(x) > t {
            let m = js::obj(x);
            m.insert("end".into(), js::num(t));
            m.insert("stopped".into(), json!(true));
            let id = js::to_string(m.get("id"));
            self.timer.schedule();
            println!("tournaments: #{id} stopped by its host");
        }
        (200, Self::public(&list_mut(&mut self.data)[i], Some(&user), t).into())
    }

    pub fn route(path: &str) -> bool {
        matches!(path, "/tournaments" | "/tournaments/create" | "/tournaments/time" | "/tournaments/stop")
    }

    // the special tournaments ended and not paid yet: pay(x) pays one, false while it cannot (accounts not loaded)
    pub fn settle(&mut self, t: f64, mut pay: impl FnMut(&Value) -> bool) {
        if !self.ready {
            return;
        }
        let n = list_of(&self.data).len();
        for i in 0..n {
            let x = &list_of(&self.data)[i];
            let entries = js::get(x, "entries").and_then(Value::as_array).map_or(0, Vec::len);
            if !js::truthy(js::get(x, "special")) || js::truthy(js::get(x, "paid")) || end(x) > t - GRACE || end(x) < settle_from() || entries == 0 {
                continue;
            }
            if !pay(x) {
                return;
            }
            js::obj(&mut list_mut(&mut self.data)[i]).insert("paid".into(), json!(true));
            self.timer.schedule();
        }
    }
}

impl Default for Tournaments {
    fn default() -> Self {
        Self::new()
    }
}
