// The HTTP side of the accounts: the routes of accounts.js, in the same order, with the same answers. The scrypt
// hashes are worked out away from the lock (the JS did them on its thread pool), then the account is looked at again.
use axum::body::Body;
use axum::http::Method;
use axum::response::Response;
use serde_json::{Value, json};
use std::sync::Arc;

use super::{Ctx, NAME, Res, Session, WRAP, err, random_hex, same_hex, scrypt};
use crate::Shared;
use crate::accounts::Accounts;
use crate::http::{self, Req};
use crate::js;
use crate::records::hex64;

const ZEROS32: &str = "00000000000000000000000000000000";

async fn hash(auth: String, salt: String) -> String {
    tokio::task::spawn_blocking(move || scrypt(&auth, &salt)).await.unwrap_or_default()
}
fn field(body: &Value, k: &str) -> String {
    js::string_or_empty(js::get(body, k))
}
fn name_of(body: &Value) -> String {
    js::trim(&field(body, "name")).to_string()
}
// JSON.parse of the body: null when it does not parse or is too big
fn read_json(req: &Req) -> Option<Value> {
    req.body_text().and_then(|t| js::parse(&t)).filter(|b| b.is_object() || b.is_array())
}
fn server_error() -> Res {
    eprintln!("accounts: a hash of another length");
    err(500, "server error")
}

pub async fn handle(sh: &Arc<Shared>, req: &Req) -> Option<Response> {
    if !req.path.starts_with("/account/") {
        return None;
    }
    if req.method == Method::OPTIONS {
        // the game asks before sending JSON or a session
        let headers = [
            ("Access-Control-Allow-Methods", "GET, POST, PUT"),
            ("Access-Control-Allow-Headers", "Content-Type, Authorization"),
            ("Access-Control-Max-Age", "86400"),
        ];
        return Some(http::response(204, &headers, Body::empty()));
    }
    if !sh.lock().accounts.ready {
        return Some(http::json(503, &[], &json!({ "error": "accounts not loaded yet" })));
    }
    let (status, out) = route(sh, req).await;
    Some(http::json(status, &[], &out))
}

async fn route(sh: &Arc<Shared>, req: &Req) -> Res {
    let m = req.method.as_str();
    let path = req.path.as_str();
    let now = js::now;
    if m == "POST" && matches!(path, "/account/register" | "/account/login" | "/account/recover" | "/account/reset" | "/account/keyname") {
        let Some(body) = read_json(req) else { return err(400, "bad request") };
        let forwarded = req.header("x-forwarded-for").filter(|s| !s.is_empty()).map(str::to_string);
        let address = js::trim(forwarded.unwrap_or_else(|| req.addr.ip().to_string()).split(',').next().unwrap_or("")).to_string();
        return match path {
            "/account/keyname" => sh.lock().accounts.key_name(&body),
            "/account/recover" => match recovery_of(sh, &body).await {
                Err(e) => e,
                Ok(key) => {
                    let app = sh.lock();
                    let wrap = app.accounts.get(&key).and_then(|a| js::get(a, "recovery")).and_then(|r| js::get(r, "wrap")).cloned();
                    (200, js::Obj::new().opt("wrap", wrap).done())
                }
            },
            "/account/reset" => reset(sh, &body).await,
            "/account/register" => register(sh, &body, &address).await,
            _ => login(sh, &body).await,
        };
    }
    let session = sh.lock().accounts.session_of(req.header("authorization"));
    if m == "GET" && path == "/account/player" {
        let mut app = sh.lock();
        let crate::App { accounts, records, signaling, .. } = &mut *app;
        let open = |c: &str| signaling.has(c);
        return accounts.get_player(&req.query, session.as_ref(), &Ctx { records, room_open: &open }, now());
    }
    if m == "GET" && path == "/account/rankings" {
        return sh.lock().accounts.get_rankings(&req.query, session.as_ref(), now());
    }
    const ROUTES: [&str; 20] = [
        "GET /account/save", "PUT /account/save", "POST /account/logout", "POST /account/presence", "GET /account/friends", "POST /account/friends",
        "POST /account/password", "POST /account/recovery", "POST /account/unlock",
        "GET /account/economy", "POST /account/chest", "POST /account/bundle", "POST /account/craft", "POST /account/scrap", "POST /account/race",
        "POST /account/finish", "POST /account/starter", "POST /account/coins", "GET /account/market", "POST /account/market",
    ];
    let route = format!("{m} {path}");
    if !ROUTES.contains(&route.as_str()) {
        return err(404, "not found");
    }
    let Some(s) = session else { return err(401, "not logged in") };
    {
        let mut app = sh.lock();
        let crate::App { accounts, records, signaling, .. } = &mut *app;
        let open = |c: &str| signaling.has(c);
        let ctx = Ctx { records, room_open: &open };
        match route.as_str() {
            "GET /account/save" => return accounts.get_save(&s, req.query.get("have")),
            "POST /account/logout" => return accounts.logout(&s),
            "GET /account/friends" => return accounts.get_friends(&s, &ctx, now()),
            "GET /account/economy" => return accounts.economy_state(&s, now()),
            "GET /account/market" => return accounts.market_view(&s, now()),
            _ => {}
        }
    }
    let Some(body) = read_json(req) else { return err(400, "bad request") };
    match route.as_str() {
        "POST /account/password" => return change_password(sh, &s, &body).await,
        "POST /account/recovery" => return set_recovery(sh, &s, &body).await,
        _ => {}
    }
    let mut app = sh.lock();
    let crate::App { accounts, records, signaling, .. } = &mut *app;
    let open = |c: &str| signaling.has(c);
    let ctx = Ctx { records, room_open: &open };
    match route.as_str() {
        "POST /account/presence" => accounts.update_presence(&s, &body, &ctx, now()),
        "POST /account/friends" => accounts.friend_action(&s, &body),
        "POST /account/unlock" => accounts.give_unlock(&s, &body, now()),
        "POST /account/coins" => accounts.give_coins(&s, &body, now()),
        "POST /account/market" => accounts.market_post(&s, &body, now()),
        "POST /account/race" => accounts.race(&s, &body, now()),
        "PUT /account/save" => accounts.put_save(&s, &body, now()),
        _ => accounts.coins(path, &s, &body, now()).unwrap_or_else(|| err(404, "not found")),
    }
}

async fn register(sh: &Arc<Shared>, body: &Value, address: &str) -> Res {
    let name = name_of(body);
    let auth = field(body, "auth");
    if !NAME.is_match(&name) || !hex64(&auth) {
        return err(400, "bad request");
    }
    if name.to_lowercase() == "anonymous" {
        return err(400, "anonymous"); // the game's name for a new profile (2.24)
    }
    let key = super::key_of(&name);
    {
        let mut app = sh.lock();
        let a = &mut app.accounts;
        if a.registrations.over(address, js::now()) {
            return err(429, "too many accounts");
        }
        if a.has(&key) || Accounts::removed_or_renamed(&key) {
            return err(409, "name taken"); // a removed one would go at the next start
        }
        if a.full() {
            return err(507, "too many accounts");
        }
        a.registrations.hit(address, js::now());
    }
    let salt = random_hex(16);
    let hash = hash(auth, salt.clone()).await;
    let mut app = sh.lock();
    if app.accounts.has(&key) {
        return err(409, "name taken"); // made meanwhile
    }
    app.accounts.create(&name, &key, salt, hash, js::now())
}

async fn login(sh: &Arc<Shared>, body: &Value) -> Res {
    let name = name_of(body);
    let auth = field(body, "auth");
    if !NAME.is_match(&name) || !hex64(&auth) {
        return err(400, "bad request");
    }
    let (key, salt) = {
        let app = sh.lock();
        let key = app.accounts.key_for(&name);
        if app.accounts.failed_logins.over(&key, js::now()) {
            return err(429, "too many attempts");
        }
        let salt = app.accounts.get(&key).map_or(ZEROS32.to_string(), |a| js::to_string(js::get(a, "salt")));
        (key, salt)
    };
    // same answer, and about the same time, for an unknown name and a wrong password
    let hash = hash(auth, salt).await;
    let mut app = sh.lock();
    let known = app.accounts.get(&key).map(|a| js::to_string(js::get(a, "hash")));
    let ok = match known {
        None => false,
        Some(h) => match same_hex(&hash, &h) {
            None => return server_error(),
            Some(ok) => ok,
        },
    };
    if !ok {
        app.accounts.failed_logins.hit(&key, js::now());
        return err(403, "wrong name or password");
    }
    app.accounts.logged_in(&key)
}

async fn change_password(sh: &Arc<Shared>, s: &Session, body: &Value) -> Res {
    let (auth, new_auth, wrap) = (field(body, "auth"), field(body, "newAuth"), field(body, "wrap"));
    if !hex64(&auth) || !hex64(&new_auth) || !WRAP.is_match(&wrap) {
        return err(400, "bad request");
    }
    let (salt, known) = {
        let app = sh.lock();
        if app.accounts.failed_logins.over(&s.key, js::now()) {
            return err(429, "too many attempts");
        }
        let a = app.accounts.get(&s.key).unwrap();
        (js::to_string(js::get(a, "salt")), js::to_string(js::get(a, "hash")))
    };
    match same_hex(&hash(auth, salt).await, &known) {
        None => return server_error(),
        Some(false) => {
            sh.lock().accounts.failed_logins.hit(&s.key, js::now());
            return err(403, "wrong password");
        }
        Some(true) => {}
    }
    let salt = random_hex(16);
    let hashed = hash(new_auth, salt.clone()).await;
    let mut app = sh.lock();
    app.accounts.set_password(&s.key, salt, hashed, &wrap);
    app.accounts.changed(&s.key);
    let name = js::to_string(app.accounts.get(&s.key).and_then(|a| js::get(a, "name")));
    println!("accounts: {name} changed their password");
    (200, json!({}))
}

async fn set_recovery(sh: &Arc<Shared>, s: &Session, body: &Value) -> Res {
    let (auth, wrap) = (field(body, "recoveryAuth"), field(body, "wrap"));
    if !hex64(&auth) || !WRAP.is_match(&wrap) {
        return err(400, "bad request");
    }
    let salt = random_hex(16);
    let hashed = hash(auth, salt.clone()).await;
    sh.lock().accounts.set_recovery(&s.key, salt, hashed, &wrap, js::now())
}

// the recovery code of that account, checked: same answer for an unknown name, no code, a wrong code
async fn recovery_of(sh: &Arc<Shared>, body: &Value) -> Result<String, Res> {
    let name = name_of(body);
    let auth = field(body, "recoveryAuth");
    if !NAME.is_match(&name) || !hex64(&auth) {
        return Err(err(400, "bad request"));
    }
    let (key, r) = {
        let app = sh.lock();
        let key = app.accounts.key_for(&name);
        let r = app.accounts.get(&key).and_then(|a| js::get(a, "recovery")).filter(|r| js::truthy(Some(r))).cloned();
        if app.accounts.failed_recoveries.over(&key, js::now()) {
            return Err(err(429, "too many attempts"));
        }
        (key, r)
    };
    let salt = r.as_ref().map_or(ZEROS32.to_string(), |r| js::to_string(js::get(r, "salt")));
    let known = r.as_ref().map_or("0".repeat(64), |r| js::to_string(js::get(r, "hash")));
    let ok = match same_hex(&hash(auth, salt).await, &known) {
        None => return Err(server_error()),
        Some(ok) => ok,
    };
    if !ok || r.is_none() {
        sh.lock().accounts.failed_recoveries.hit(&key, js::now());
        return Err(err(403, "wrong name or code"));
    }
    Ok(key)
}

async fn reset(sh: &Arc<Shared>, body: &Value) -> Res {
    let (auth, wrap) = (field(body, "auth"), field(body, "wrap"));
    if !hex64(&auth) || !WRAP.is_match(&wrap) {
        return err(400, "bad request");
    }
    let key = match recovery_of(sh, body).await {
        Ok(k) => k,
        Err(e) => return e,
    };
    let salt = random_hex(16);
    let hashed = hash(auth, salt.clone()).await;
    let mut app = sh.lock();
    if !app.accounts.has(&key) {
        return err(403, "wrong name or code");
    }
    app.accounts.set_password(&key, salt, hashed, &wrap);
    app.accounts.log_everyone_out(&key);
    let name = js::to_string(app.accounts.get(&key).and_then(|a| js::get(a, "name")));
    println!("accounts: {name} reset their password with their recovery code");
    app.accounts.logged_in(&key)
}
