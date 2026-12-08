use super::*;

const MOD: &str = "dd4d3636b347118d57dcb7ea309bb553c4c1e35bf6252d4d77ad705c2cb6fec2";
const GAME: &str = "5803f9e963625804e3de3246d043dc7dde847aa32e991f7f7326b0453f1fa038";

fn h(c: char) -> String {
    c.to_string().repeat(64)
}
fn records() -> Records {
    let mut r = Records::with_tracks(false, Some([MOD, GAME].map(String::from).into()), [MOD.to_string()].into());
    r.loaded(None);
    r
}
fn run(user: char, track: &str, frames: u64, nickname: &str) -> Form {
    Form(
        [
            ("userTokenHash", h(user)),
            ("userToken", h(match user { 'a' => '1', 'b' => '2', _ => '3' })),
            ("nickname", nickname.to_string()),
            ("countryCode", "fr".into()),
            ("carStyle", "car".into()),
            ("trackId", track.to_string()),
            ("frames", frames.to_string()),
            ("recording", "rec".into()),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect(),
    )
}
fn json_of(p: &Posted) -> Value {
    match &p.out {
        Out::Json(v) => v.clone(),
        Out::Text(t) => json!(t),
    }
}

#[test]
fn best_time_first_one_entry_per_player() {
    let mut r = records();
    let p = r.submit(&run('a', MOD, 50000, "A"), 1.0);
    assert_eq!(js::stringify(&json_of(&p)), r#"{"uploadId":8000000000000000,"previousPosition":0,"newPosition":1}"#);
    assert_eq!(p.record.as_deref(), Some(h('a').as_str())); // a circuit of the mod: coins
    r.submit(&run('b', MOD, 40000, "B"), 2.0);
    // slower: kept, the name refreshed
    let p = r.submit(&run('a', MOD, 60000, "A2"), 3.0);
    assert_eq!(js::stringify(&json_of(&p)), r#"{"uploadId":8000000000000000,"previousPosition":2,"newPosition":2}"#);
    assert!(p.record.is_none());
    // better: a new entry, a new id
    let p = r.submit(&run('a', MOD, 30000, "A"), 4.0);
    assert_eq!(js::stringify(&json_of(&p)), r#"{"uploadId":8000000000000002,"previousPosition":2,"newPosition":1}"#);
    let board = r.leaderboard(&Form::parse(&format!("trackId={MOD}&userTokenHash={}", h('b'))));
    assert_eq!(board["total"], 2);
    assert_eq!(board["userEntry"], json!({ "position": 2, "frames": 40000, "id": 8000000000000001u64 }));
    // the official tracks pay nothing here
    assert!(r.submit(&run('a', GAME, 1000, "A"), 5.0).record.is_none());
}

#[test]
fn refused_runs() {
    let mut r = records();
    assert_eq!(r.submit(&run('a', MOD, 0, "A"), 1.0).status, 400);
    assert_eq!(r.submit(&run('a', MOD, 1000, "anonymous"), 1.0).status, 400);
    assert_eq!(r.submit(&run('a', &h('e'), 1000, "A"), 1.0).status, 404);
    r.submit(&run('a', MOD, 1000, "A"), 1.0);
    // the token tied to the hash at the first record
    let mut wrong = run('a', MOD, 900, "A");
    wrong.0[1].1 = h('9');
    assert_eq!(r.submit(&wrong, 1.0).status, 403);
}

#[test]
fn ghosts_reported_twice_go() {
    let mut r = records();
    r.submit(&run('a', MOD, 1000, "A"), 1.0);
    r.submit(&run('b', MOD, 2000, "B"), 1.0);
    r.submit(&run('c', MOD, 3000, "C"), 1.0);
    let report = |u: char, t: char| Form::parse(&format!("trackId={MOD}&userTokenHash={}&userToken={}&nickname=a&frames=1000&build=x", h(u), h(t)));
    assert_eq!(r.report_invalid(&report('b', '2')).1.json(), json!({ "removed": false, "reports": 1 }));
    assert_eq!(r.report_invalid(&report('b', '2')).1.json(), json!({ "removed": false, "reports": 1 }));
    assert_eq!(r.report_invalid(&report('c', '3')).1.json(), json!({ "removed": true }));
    assert_eq!(r.leaderboard(&Form::parse(&format!("trackId={MOD}")))["total"], 2);
    assert_eq!(r.report_invalid(&report('d', '4')).0, 403);
}

#[test]
fn podium_and_best_place_count_the_mod_only() {
    let mut r = records();
    r.submit(&run('a', MOD, 1000, "A"), 1.0);
    r.submit(&run('a', GAME, 1000, "A"), 1.0);
    assert_eq!(r.podium_of(&h('a')), vec![(MOD.to_string(), 1)]);
    assert_eq!(r.best_of(&h('a'), None), Some((1, MOD.to_string())));
    assert_eq!(r.best_of(&h('b'), None), None);
}

#[test]
fn anonymous_and_purged_dropped_on_load() {
    let mut r = Records::with_tracks(false, None, HashSet::new());
    let data = json!({ "nextId": 8000000000000003u64, "tracks": { MOD: [
        { "id": 1, "userId": h('a'), "nickname": "Anonymous", "frames": 5 },
        { "id": 2, "userId": h('b'), "nickname": " julio ", "frames": 13985 },
        { "id": 3, "userId": h('c'), "nickname": "C", "frames": 7 },
    ] }, "keys": {} });
    r.loaded(Some(data));
    assert_eq!(r.tracks()[MOD].as_array().unwrap().len(), 1);
    assert!(r.timer.pending());
    assert_eq!(r.data["styles"], json!({}));
}

#[test]
fn car_styles_keep_the_best_run() {
    let mut r = records();
    let style = |frames: u32, car: &str| Form::parse(&format!("trackId={GAME}&userTokenHash={}&userToken={}&frames={frames}&carStyle={car}", h('a'), h('1')));
    assert_eq!(r.submit_style(&style(2000, "x")).1.json(), json!({ "kept": true }));
    assert_eq!(r.submit_style(&style(3000, "y")).1.json(), json!({ "kept": false }));
    assert_eq!(r.submit_style(&style(1000, "z")).1.json(), json!({ "kept": true }));
    let q = Form::parse(&format!("trackId={GAME}&users={},{}", h('a'), h('b')));
    assert_eq!(js::stringify(&r.styles(&q)), format!(r#"{{"{}":[1000,"z"]}}"#, h('a')));
}

impl Out {
    fn json(self) -> Value {
        match self {
            Out::Json(v) => v,
            Out::Text(t) => json!(t),
        }
    }
}

#[test]
fn pad_input_marks_the_entry() {
    let mut r = records();
    let mut pad = run('a', MOD, 50000, "A");
    pad.0.push(("input".into(), "pad".into()));
    r.submit(&pad, 1.0);
    let mut other = run('b', MOD, 60000, "B");
    other.0.push(("input".into(), "keyboard".into()));
    r.submit(&other, 2.0);
    let board = r.leaderboard(&Form::parse(&format!("trackId={MOD}")));
    let list = js::stringify(&board);
    assert_eq!(list.matches(r#""input":"pad""#).count(), 1);
    assert!(!list.contains("keyboard"));
}
