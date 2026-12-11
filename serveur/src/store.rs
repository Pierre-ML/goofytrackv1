// Where the records, the accounts and the tournaments are kept: secret GitHub Gists when GITHUB_TOKEN is set (free
// hosts wipe their disk on every restart), local JSON files otherwise. Same files, same gists, same contents as the
// JS server: either one reads what the other wrote.
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, oneshot};

use crate::js;

pub const SAVE_DELAY: Duration = Duration::from_millis(5000);

// the folder of records.json, accounts.json and tournaments.json: GOOFY_DATA_DIR, else the current one
pub fn data_dir() -> PathBuf {
    std::env::var_os("GOOFY_DATA_DIR").filter(|d| !d.is_empty()).map_or_else(|| PathBuf::from("."), PathBuf::from)
}
// RECORDS_FILE and the like, else <data dir>/<name>
pub fn state_file(env: &str, name: &str) -> PathBuf {
    std::env::var(env).ok().filter(|f| !f.is_empty()).map_or_else(|| data_dir().join(name), PathBuf::from)
}

// The data shipped with the server (catalogue.json, official_tracks.json, mod_tracks.json, written by the build):
// read from the crate's data folder (GOOFY_STATIC_DIR to read them elsewhere), else the copy built in.
pub fn static_json(name: &str) -> Option<Value> {
    let dir = std::env::var_os("GOOFY_STATIC_DIR").map_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("data"), PathBuf::from);
    if let Ok(text) = std::fs::read_to_string(dir.join(name)) {
        return js::parse(&text);
    }
    let built_in = match name {
        "catalogue.json" => include_str!("../data/catalogue.json"),
        "official_tracks.json" => include_str!("../data/official_tracks.json"),
        "mod_tracks.json" => include_str!("../data/mod_tracks.json"),
        _ => return None,
    };
    js::parse(built_in)
}
pub fn string_list(v: Option<Value>) -> Option<Vec<String>> {
    v?.as_array().map(|l| l.iter().map(|x| js::to_string(Some(x))).collect())
}

// ---------------------------------------------------------------- GitHub
#[derive(Clone)]
pub struct Github {
    client: reqwest::Client,
    token: String,
}

impl Github {
    pub fn from_env() -> Option<Github> {
        let token = std::env::var("GITHUB_TOKEN").ok().filter(|t| !t.is_empty())?;
        Some(Github { client: reqwest::Client::new(), token })
    }

    pub async fn call(&self, method: &str, url: &str, body: Option<Value>) -> Result<Value, String> {
        let m = reqwest::Method::from_bytes(method.as_bytes()).map_err(|e| e.to_string())?;
        let mut req = self
            .client
            .request(m, format!("https://api.github.com{url}"))
            .header("Authorization", format!("Bearer {}", self.token))
            .header("Accept", "application/vnd.github+json")
            .header("User-Agent", "goofytrack-server");
        if let Some(b) = body {
            req = req.header("Content-Type", "application/json").body(serde_json::to_string(&b).unwrap_or_default());
        }
        let res = req.send().await.map_err(|e| e.to_string())?;
        let status = res.status();
        let text = res.text().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            return Err(format!("GitHub {method} {url}: {} {text}", status.as_u16()));
        }
        serde_json::from_str(&text).map_err(|e| e.to_string())
    }

    async fn raw(&self, url: &str) -> Result<String, String> {
        let res = self.client.get(url).send().await.map_err(|e| e.to_string())?;
        res.text().await.map_err(|e| e.to_string())
    }

    // the gist of that description (and holding that file, when given), or a new one with these files
    pub async fn find_or_make(&self, description: &str, file: Option<&str>, files: Value, log: &str) -> Result<String, String> {
        let mine = self.call("GET", "/gists?per_page=100", None).await?;
        let found = mine.as_array().into_iter().flatten().find(|g| {
            js::str_of(js::get(g, "description")) == Some(description)
                && file.is_none_or(|f| js::get(g, "files").and_then(|fs| js::get(fs, f)).is_some_and(|x| !x.is_null()))
        });
        if let Some(g) = found {
            return Ok(js::to_string(js::get(g, "id")));
        }
        let made = self.call("POST", "/gists", Some(json!({ "description": description, "public": false, "files": files }))).await?;
        let id = js::to_string(js::get(&made, "id"));
        println!("{log}: new gist {id}");
        Ok(id)
    }

    // the files of a gist, name -> content (fetched whole when GitHub cut them)
    pub async fn files(&self, id: &str) -> Result<Vec<(String, String)>, String> {
        let gist = self.call("GET", &format!("/gists/{id}"), None).await?;
        let mut out = vec![];
        if let Some(Value::Object(files)) = js::get(&gist, "files") {
            for (name, f) in files {
                let content = if js::truthy(js::get(f, "truncated")) {
                    self.raw(&js::to_string(js::get(f, "raw_url"))).await?
                } else {
                    js::to_string(js::get(f, "content"))
                };
                out.push((name.clone(), content));
            }
        }
        Ok(out)
    }
}

// ---------------------------------------------------------------- saving
pub enum Save {
    File { path: PathBuf, content: String },
    // file name -> content, None deletes the file
    Gist { id: String, files: Vec<(String, Option<String>)> },
}

pub async fn write(gh: Option<&Github>, save: Save) -> Result<(), String> {
    match save {
        Save::File { path, content } => std::fs::write(&path, content).map_err(|e| e.to_string()),
        Save::Gist { id, files } => {
            let gh = gh.ok_or("no GITHUB_TOKEN")?;
            let mut map = Map::new();
            for (name, content) in files {
                map.insert(name, content.map_or(Value::Null, |c| json!({ "content": c })));
            }
            gh.call("PATCH", &format!("/gists/{id}"), Some(json!({ "files": map }))).await.map(|_| ())
        }
    }
}

pub type OnFail = Box<dyn FnOnce(String) + Send>;
enum Job {
    Write(Save, OnFail),
    Barrier(oneshot::Sender<()>),
}

// one module's saves, one after the other (the JS `saving` promise chain)
#[derive(Clone)]
pub struct Saver(mpsc::UnboundedSender<Job>);

impl Saver {
    pub fn spawn(gh: Option<Github>) -> Saver {
        let (tx, mut rx) = mpsc::unbounded_channel::<Job>();
        tokio::spawn(async move {
            while let Some(job) = rx.recv().await {
                match job {
                    Job::Write(save, on_fail) => {
                        if let Err(e) = write(gh.as_ref(), save).await {
                            on_fail(e);
                        }
                    }
                    Job::Barrier(done) => {
                        let _ = done.send(());
                    }
                }
            }
        });
        Saver(tx)
    }
    pub fn save(&self, save: Save, on_fail: OnFail) {
        let _ = self.0.send(Job::Write(save, on_fail));
    }
    // once every save asked so far is written (or failed)
    pub async fn flushed(&self) {
        let (tx, rx) = oneshot::channel();
        if self.0.send(Job::Barrier(tx)).is_ok() {
            let _ = rx.await;
        }
    }
}

// a module's pending save (the JS saveTimer)
#[derive(Default, Debug)]
pub struct Timer(Option<Instant>);
impl Timer {
    pub fn schedule(&mut self) {
        if self.0.is_none() {
            self.0 = Some(Instant::now() + SAVE_DELAY);
        }
    }
    pub fn pending(&self) -> bool {
        self.0.is_some()
    }
    pub fn due(&self) -> bool {
        self.0.is_some_and(|t| Instant::now() >= t)
    }
    pub fn clear(&mut self) {
        self.0 = None;
    }
}
