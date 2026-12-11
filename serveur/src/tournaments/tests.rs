use super::*;

const T: f64 = 1_800_000_000_000.0;
const TRACK: &str = "dd4d3636b347118d57dcb7ea309bb553c4c1e35bf6252d4d77ad705c2cb6fec2";

fn h(c: char) -> String {
    c.to_string().repeat(64)
}
fn form(user: char, more: &str) -> Form {
    let token = match user { 'a' => '1', 'b' => '2', _ => '3' };
    Form::parse(&format!("userTokenHash={}&userToken={}&nickname=P{user}&countryCode=FR&{more}", h(user), h(token)))
}
fn tournaments() -> Tournaments {
    let mut t = Tournaments::new();
    t.loaded(None, T);
    t
}
fn json(out: Out) -> Value {
    match out {
        Out::Json(v) => v,
        Out::Text(s) => Value::String(s),
    }
}

#[test]
fn best_time_wins() {
    let mut t = tournaments();
    let (s, out) = t.create(&form('a', &format!("trackId={TRACK}&trackName=%20Loop%20&minutes=20")), false, T);
    assert_eq!(s, 200);
    let out = json(out);
    assert_eq!(out["trackName"], "Loop");
    assert_eq!(out["host"], json!({ "nickname": "Pa", "countryCode": "fr", "self": true }));
    assert_eq!(out["end"], js::iso(T + 20.0 * 60000.0));
    t.time(&form('b', "id=1&frames=5000"), T + 1.0);
    t.time(&form('c', "id=1&frames=4000"), T + 2.0);
    let (_, out) = t.time(&form('b', "id=1&frames=6000"), T + 3.0); // slower: kept
    assert_eq!(json(out)["self"], json!({ "position": 2, "frames": 5000 }));
    // after the end (and its grace), closed; the winner shown
    assert_eq!(t.time(&form('b', "id=1&frames=1000"), T + 20.0 * 60000.0 + GRACE + 1.0).0, 409);
    let list = t.list(&Form::default(), T + 21.0 * 60000.0);
    let x = &list["tournaments"][0];
    assert_eq!(x["done"], true);
    assert_eq!(x["winner"]["userId"], h('c'));
    assert_eq!(x["entries"][0], json!({ "nickname": "Pc", "countryCode": "fr", "frames": 4000 }));
}

#[test]
fn only_the_host_stops_and_limits() {
    let mut t = tournaments();
    for _ in 0..3 {
        assert_eq!(t.create(&form('a', &format!("trackId={TRACK}&trackName=L&minutes=10")), false, T).0, 200);
    }
    assert_eq!(t.create(&form('a', &format!("trackId={TRACK}&trackName=L&minutes=10")), false, T).0, 429);
    assert_eq!(t.create(&form('b', &format!("trackId={TRACK}&trackName=L&minutes=9")), false, T).0, 400);
    assert_eq!(t.stop(&form('b', "id=1"), T).0, 403);
    let (s, out) = t.stop(&form('a', "id=1"), T + 1000.0);
    assert_eq!(s, 200);
    assert_eq!(json(out)["stopped"], true);
    // stopped: no grace
    assert_eq!(t.time(&form('b', "id=1&frames=10"), T + 1001.0).0, 409);
    assert_eq!(t.time(&form('b', "id=9&frames=10"), T).0, 404);
}

#[test]
fn special_ones_paid_once_after_the_grace() {
    let mut t = tournaments();
    let at = js::utc(2026, 11, 6);
    t.create(&form('a', &format!("trackId={TRACK}&trackName=L&minutes=10")), true, at);
    t.time(&form('b', "id=1&frames=10"), at + 1.0);
    let mut paid = 0;
    t.settle(at + 10.0 * 60000.0, |_| { paid += 1; true });
    assert_eq!(paid, 0); // within the grace
    t.settle(at + 10.0 * 60000.0 + GRACE + 1.0, |_| { paid += 1; true });
    t.settle(at + 11.0 * 60000.0 + GRACE, |_| { paid += 1; true });
    assert_eq!(paid, 1);
    assert_eq!(t.data["list"][0]["paid"], true);
}

#[test]
fn forgotten_after_thirty_days() {
    let mut t = tournaments();
    t.create(&form('a', &format!("trackId={TRACK}&trackName=L&minutes=10")), false, T);
    assert_eq!(t.list(&Form::default(), T + 8.0 * 86_400_000.0)["tournaments"], json!([]));
    assert_eq!(list_of(&t.data).len(), 1);
    t.list(&Form::default(), T + 31.0 * 86_400_000.0);
    assert_eq!(list_of(&t.data).len(), 0);
}
