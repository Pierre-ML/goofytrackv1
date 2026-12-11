// GoofyTrack server: the matchmaking of the rooms (signaling.rs), the leaderboards (records/), the accounts and their
// encrypted saves (accounts/), the Goofy Coins (economy/) and the Marché (market/), the Track of the Week (weekly.rs)
// and the time trial tournaments (tournaments/). The Rust port of the former sources/server/server.js: the same routes, the
// same JSON, the same files and gists, so the game sees no difference.
//
//   GET  /iceServers           STUN / TURN servers the players use to reach each other
//   WS   /multiplayer/host     WS /multiplayer/join     GET /rooms?mod=<build>        (signaling.rs)
//   GET  /health               wakes the server up (free hosts put it to sleep when idle)
//   /leaderboard, /leaderboardUserEntry, /recordings, /carStyle, /carStyles, /invalidRecord     (records/)
//   /account/...               (accounts/)       /trackOfTheWeek (weekly.rs)       /tournaments... (tournaments/)
//
//   PORT=8787 goofy-server
//   ICE_SERVERS='[{"urls":"turn:...","username":"...","credential":"..."}]' adds TURN servers (optional)
//   GITHUB_TOKEN=...           keeps the records, the accounts and the tournaments in secret gists of that account
//                              (otherwise in records.json, accounts.json and tournaments.json, in GOOFY_DATA_DIR or
//                              the current folder; RECORDS_FILE, ACCOUNTS_FILE, TOURNAMENTS_FILE name them one by one)
//   UNLOCKS, RESERVED_IDS, REMOVED_ACCOUNTS, RENAMED_ACCOUNTS, CREATOR_IDS, VIP_IDS, NICKNAMES (accounts/config.rs),
//   PURGED_RECORDS (records/), GIST_ID, ACCOUNTS_GIST_ID, TOURNAMENTS_GIST_ID: as for the JS server
use axum::Router;
use axum::body::Body;
use axum::extract::ws::WebSocketUpgrade;
use axum::extract::ws::rejection::WebSocketUpgradeRejection;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::Method;
use axum::response::Response;
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

mod accounts;
mod economy;
mod http;
mod js;
mod market;
mod records;
mod signaling;
mod store;
mod tournaments;
mod weekly;

use accounts::Accounts;
use http::{Form, Out, Req};
use records::Records;
use signaling::Signaling;
use store::{Github, Save, Saver};
use tournaments::Tournaments;
use weekly::Weekly;

pub struct App {
    pub records: Records,
    pub accounts: Accounts,
    pub tournaments: Tournaments,
    pub weekly: Arc<Weekly>,
    pub signaling: Signaling,
}

pub struct Shared {
    app: Mutex<App>,
    pub ice: Value,
    github: Option<Github>,
    savers: [Saver; 3], // records, accounts, tournaments
}

impl Shared {
    pub fn lock(&self) -> MutexGuard<'_, App> {
        self.app.lock().unwrap_or_else(|e| e.into_inner())
    }
}

// STUN servers, then ICE_SERVERS
fn ice_servers() -> Value {
    let mut list = vec![
        json!({ "urls": ["stun:stun.l.google.com:19302", "stun:stun1.l.google.com:19302"] }),
        json!({ "urls": "stun:stun.cloudflare.com:3478" }),
    ];
    let extra = std::env::var("ICE_SERVERS").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "[]".into());
    match js::parse(&extra) {
        Some(Value::Array(more)) => list.extend(more),
        _ => {
            eprintln!("ICE_SERVERS is not a JSON array");
            std::process::exit(1);
        }
    }
    Value::Array(list)
}

#[tokio::main]
async fn main() {
    let port = js::str_to_number(&std::env::var("PORT").unwrap_or_default());
    let port = if port.is_finite() && port > 0.0 && port < 65536.0 { port as u16 } else { 8787 };
    let github = Github::from_env();
    let gist = github.is_some();
    let weekly = Arc::new(Weekly::load());
    let app = App {
        records: Records::new(gist),
        accounts: Accounts::new(weekly.clone(), gist),
        tournaments: Tournaments::new(),
        weekly,
        signaling: Signaling::default(),
    };
    let savers = [Saver::spawn(github.clone()), Saver::spawn(github.clone()), Saver::spawn(github.clone())];
    let sh = Arc::new(Shared { app: Mutex::new(app), ice: ice_servers(), github, savers });

    let router = Router::new().fallback(handle).with_state(sh.clone());
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await.unwrap_or_else(|e| {
        eprintln!("cannot listen on port {port}: {e}");
        std::process::exit(1);
    });
    // also on IPv6 where it is a socket of its own (Windows); Linux takes both on the first one
    if let Ok(v6) = tokio::net::TcpListener::bind(("::", port)).await {
        let r = router.clone().into_make_service_with_connect_info::<SocketAddr>();
        tokio::spawn(async move { axum::serve(v6, r).await });
    }
    println!("GoofyTrack server listening on port {port}");

    // rooms work right away; the records come up as soon as they are read (from the gist, a few seconds)
    for which in 0..3 {
        let sh = sh.clone();
        tokio::spawn(async move {
            let name = ["records", "accounts", "tournaments"][which];
            loop {
                let done = match which {
                    0 => load_records(&sh).await,
                    1 => load_accounts(&sh).await,
                    _ => load_tournaments(&sh).await,
                };
                match done {
                    Ok(()) => break,
                    Err(e) => {
                        eprintln!("{name}: load failed, retrying in 30 s: {e}");
                        tokio::time::sleep(Duration::from_secs(30)).await;
                    }
                }
            }
        });
    }
    // the saves, 5 s after a change
    {
        let sh = sh.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(250)).await;
                save_due(&sh, false);
            }
        });
    }
    // the special tournaments ended: their players paid
    {
        let sh = sh.clone();
        tokio::spawn(async move {
            let mut every = tokio::time::interval_at(tokio::time::Instant::now() + Duration::from_secs(60), Duration::from_secs(60));
            loop {
                every.tick().await;
                let mut app = sh.lock();
                let App { tournaments, accounts, .. } = &mut *app;
                let now = js::now();
                tournaments.settle(now, |x| accounts.tournament_ended(x, now));
            }
        });
    }
    // a restart (new deploy) must not lose the last record or save waiting to be written
    {
        let sh = sh.clone();
        tokio::spawn(async move {
            stopped().await;
            save_due(&sh, true);
            for s in &sh.savers {
                s.flushed().await;
            }
            std::process::exit(0);
        });
    }
    let service = router.into_make_service_with_connect_info::<SocketAddr>();
    if let Err(e) = axum::serve(listener, service).await {
        eprintln!("server: {e}");
    }
}

async fn stopped() {
    #[cfg(unix)]
    {
        if let Ok(mut term) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            tokio::select! {
                _ = term.recv() => {}
                _ = tokio::signal::ctrl_c() => {}
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

// ---------------------------------------------------------------- storage
// the saves whose time has come (all those pending when `all`): written one after the other, module by module
fn save_due(sh: &Arc<Shared>, all: bool) {
    let mut app = sh.lock();
    let ready = |t: &store::Timer| if all { t.pending() } else { t.due() };
    if ready(&app.records.timer) {
        app.records.timer.clear();
        let r = &app.records;
        let content = r.snapshot();
        let save = if r.gist { r.gist_id.clone().map(|id| Save::Gist { id, files: vec![(records::GIST_FILE.into(), Some(content))] }) } else { Some(Save::File { path: r.file.clone(), content }) };
        let sh2 = sh.clone();
        let failed: store::OnFail = Box::new(move |e| {
            eprintln!("records: save failed {e}");
            sh2.lock().records.timer.schedule();
        });
        match save {
            Some(s) => sh.savers[0].save(s, failed),
            None => failed("no gist yet".into()),
        }
    }
    if ready(&app.accounts.timer) {
        if let Some((save, keys)) = app.accounts.take_save() {
            let sh2 = sh.clone();
            sh.savers[1].save(
                save,
                Box::new(move |e| {
                    eprintln!("accounts: save failed {e}");
                    sh2.lock().accounts.save_failed(keys);
                }),
            );
        } else {
            eprintln!("accounts: save failed no gist yet");
            app.accounts.timer.schedule();
        }
    }
    if ready(&app.tournaments.timer) {
        app.tournaments.timer.clear();
        let t = &app.tournaments;
        let content = t.snapshot();
        let save = if sh.github.is_some() { t.gist_id.clone().map(|id| Save::Gist { id, files: vec![(tournaments::GIST_FILE.into(), Some(content))] }) } else { Some(Save::File { path: t.file.clone(), content }) };
        let sh2 = sh.clone();
        let failed: store::OnFail = Box::new(move |e| {
            eprintln!("tournaments: save failed {e}");
            sh2.lock().tournaments.timer.schedule();
        });
        match save {
            Some(s) => sh.savers[2].save(s, failed),
            None => failed("no gist yet".into()),
        }
    }
}

fn warn_render(what: &str, lost: &str) {
    if std::env::var_os("RENDER").is_some() {
        eprintln!("{what}: WARNING no GITHUB_TOKEN on Render: {lost} lost on every restart (every sleep)");
    }
}
fn parse_or(text: &str, what: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|e| format!("{what}: {e}"))
}

async fn load_records(sh: &Arc<Shared>) -> Result<(), String> {
    let data = if let Some(gh) = &sh.github {
        let known = sh.lock().records.gist_id.clone();
        let id = match known {
            Some(id) => id,
            None => {
                let content = sh.lock().records.snapshot();
                let files = json!({ records::GIST_FILE: { "content": content } });
                let id = gh.find_or_make(records::GIST_DESCRIPTION, Some(records::GIST_FILE), files, "records").await?;
                sh.lock().records.gist_id = Some(id.clone());
                id
            }
        };
        let file = gh.files(&id).await?.into_iter().find(|(n, _)| n == records::GIST_FILE);
        let data = file.map(|(_, c)| parse_or(&c, "records")).transpose()?;
        println!("records: loaded from gist {id}");
        data
    } else {
        let file = sh.lock().records.file.clone();
        let data = if file.exists() {
            let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
            let d = parse_or(&text, "records")?;
            println!("records: loaded from {}", file.display());
            Some(d)
        } else {
            println!("records: none yet, will be saved to {} (set GITHUB_TOKEN to keep them in a gist)", file.display());
            None
        };
        warn_render("records", "the records are");
        data
    };
    sh.lock().records.loaded(data);
    Ok(())
}

async fn load_accounts(sh: &Arc<Shared>) -> Result<(), String> {
    let mut list = vec![];
    if let Some(gh) = &sh.github {
        let known = sh.lock().accounts.gist_id.clone();
        let id = match known {
            Some(id) => id,
            None => {
                let files = json!({ "README.md": { "content": "GoofyTrack accounts: one encrypted save per player." } });
                let id = gh.find_or_make(accounts::GIST_DESCRIPTION, None, files, "accounts").await?;
                sh.lock().accounts.gist_id = Some(id.clone());
                id
            }
        };
        for (name, content) in gh.files(&id).await? {
            if name.starts_with("account-") {
                list.push(parse_or(&content, "accounts")?);
            }
        }
        println!("accounts: loaded from gist {id}");
    } else {
        let file = sh.lock().accounts.file.clone();
        if file.exists() {
            let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
            match parse_or(&text, "accounts")? {
                Value::Array(l) => list = l,
                _ => return Err("accounts: not a list".into()),
            }
            println!("accounts: loaded from {}", file.display());
        } else {
            println!("accounts: none yet, will be saved to {} (set GITHUB_TOKEN to keep them in a gist)", file.display());
        }
        warn_render("accounts", "the accounts and their saves are");
    }
    sh.lock().accounts.loaded(list);
    Ok(())
}

async fn load_tournaments(sh: &Arc<Shared>) -> Result<(), String> {
    let data = if let Some(gh) = &sh.github {
        let known = sh.lock().tournaments.gist_id.clone();
        let id = match known {
            Some(id) => id,
            None => {
                let content = sh.lock().tournaments.snapshot();
                let files = json!({ tournaments::GIST_FILE: { "content": content } });
                let id = gh.find_or_make(tournaments::GIST_DESCRIPTION, Some(tournaments::GIST_FILE), files, "tournaments").await?;
                sh.lock().tournaments.gist_id = Some(id.clone());
                id
            }
        };
        let file = gh.files(&id).await?.into_iter().find(|(n, _)| n == tournaments::GIST_FILE);
        file.map(|(_, c)| parse_or(&c, "tournaments")).transpose()?
    } else {
        let file = sh.lock().tournaments.file.clone();
        if file.exists() { Some(parse_or(&std::fs::read_to_string(&file).map_err(|e| e.to_string())?, "tournaments")?) } else { None }
    };
    sh.lock().tournaments.loaded(data, js::now());
    Ok(())
}

// ---------------------------------------------------------------- http
const MAX_BODY: usize = accounts::MAX_BLOB + 1024;

async fn handle(
    State(sh): State<Arc<Shared>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    ws: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
    req: Request,
) -> Response {
    let target = req.uri().path_and_query().map_or("/", |p| p.as_str()).to_string();
    let Some((path, query)) = http::parse_target(&target) else {
        return http::response(400, &[], Body::empty());
    };
    if let Ok(ws) = ws {
        let build = query.get("mod").filter(|b| !b.is_empty()).unwrap_or("none").to_string();
        let ws = ws.max_message_size(signaling::MAX_PAYLOAD).max_frame_size(signaling::MAX_PAYLOAD);
        let sh = sh.clone();
        match path.as_str() {
            "/multiplayer/host" => {
                let account = query.get("account").map(str::to_string);
                return ws.on_upgrade(move |socket| signaling::host(sh, socket, build, account));
            }
            "/multiplayer/join" => return ws.on_upgrade(move |socket| signaling::join(sh, socket, build)),
            _ => {}
        }
    }
    let method = req.method().clone();
    let headers = req.headers().clone();
    let body = axum::body::to_bytes(req.into_body(), MAX_BODY + 1).await.ok().filter(|b| b.len() <= MAX_BODY).map(|b| b.to_vec());
    let req = Req { method, path, query, headers, body, addr };
    dispatch(&sh, req).await
}

async fn dispatch(sh: &Arc<Shared>, req: Req) -> Response {
    let no_store = [("Cache-Control", "no-store")];
    let now = js::now();
    match req.path.as_str() {
        "/iceServers" => return http::json(200, &[], &sh.ice),
        "/health" | "/" => {
            let app = sh.lock();
            let (r, a) = (&app.records, &app.accounts);
            let kept = if sh.github.is_some() { "kept in gists" } else { "in local files, lost on restart unless the disk is persistent" };
            let records = if r.ready { format!("on {} track(s)", r.track_count()) } else { "loading".into() };
            let accounts = if a.ready { format!("{} account(s)", a.len()) } else { "accounts loading".into() };
            let text = format!("GoofyTrack server: {} room(s) open, records {records}, {accounts} ({kept})\n", app.signaling.len());
            return http::text(200, &[], &text);
        }
        "/rooms" => {
            let build = req.query.get("mod").filter(|b| !b.is_empty()).unwrap_or("none");
            return http::json(200, &no_store, &sh.lock().signaling.rooms_of(build));
        }
        "/trackOfTheWeek" => return http::json(200, &no_store, &sh.lock().weekly.body(now)),
        _ => {}
    }
    if Tournaments::route(&req.path) {
        return tournaments_http(sh, &req, now);
    }
    if Records::route(&req.path) {
        return records_http(sh, &req, now);
    }
    if let Some(res) = accounts::routes::handle(sh, &req).await {
        return res;
    }
    http::response(404, &[], Body::empty())
}

fn form_of(req: &Req, limit: usize) -> Option<Form> {
    req.body.as_ref().filter(|b| b.len() <= limit).map(|b| Form::parse(&String::from_utf8_lossy(b)))
}

fn records_http(sh: &Arc<Shared>, req: &Req, now: f64) -> Response {
    let mut app = sh.lock();
    if !app.records.ready {
        return http::text(503, &[], "records not loaded yet");
    }
    let path = req.path.as_str();
    let q = &req.query;
    if req.method == Method::GET && path != "/carStyle" && path != "/invalidRecord" {
        let r = &app.records;
        let body = match path {
            "/leaderboard" => r.leaderboard(q),
            "/leaderboardUserEntry" => r.user_entry(q),
            "/carStyles" => r.styles(q),
            _ => r.recordings(q),
        };
        return http::json(200, &[], &body);
    }
    if req.method == Method::POST && matches!(path, "/leaderboard" | "/carStyle" | "/invalidRecord") {
        let Some(form) = form_of(req, 64 * 1024) else { return http::too_big() };
        let (status, out) = match path {
            "/leaderboard" => {
                let posted = app.records.submit(&form, now);
                // a personal best on a circuit of the mod: coins (economy/)
                if let Some(user) = posted.record {
                    app.accounts.record_set(&user, now);
                }
                (posted.status, posted.out)
            }
            "/carStyle" => app.records.submit_style(&form),
            _ => app.records.report_invalid(&form),
        };
        return http::reply(status, &[], out);
    }
    http::text(405, &[], "method not allowed")
}

fn tournaments_http(sh: &Arc<Shared>, req: &Req, now: f64) -> Response {
    let no_store = [("Cache-Control", "no-store")];
    let mut app = sh.lock();
    if !app.tournaments.ready {
        return http::text(503, &no_store, "tournaments not loaded yet");
    }
    let path = req.path.as_str();
    if req.method == Method::GET && path == "/tournaments" {
        return http::json(200, &no_store, &app.tournaments.list(&req.query, now));
    }
    if req.method == Method::POST && path != "/tournaments" {
        let Some(form) = form_of(req, 16 * 1024) else { return http::too_big() };
        let (status, out): (u16, Out) = match path {
            "/tournaments/create" => {
                let creator = app.accounts.creator_of(form.get("session")).is_some();
                app.tournaments.create(&form, creator, now)
            }
            "/tournaments/time" => app.tournaments.time(&form, now),
            _ => app.tournaments.stop(&form, now),
        };
        return http::reply(status, &no_store, out);
    }
    http::text(405, &no_store, "method not allowed")
}
