// The HTTP side shared by every module: the request as the JS server saw it (pathname, query, form bodies), and the
// answers with its exact headers (any origin may ask: the game runs from file:// in the desktop app).
use axum::body::Body;
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::response::Response;
use serde_json::Value;
use std::net::SocketAddr;

use crate::js;

// a request, read whole
pub struct Req {
    pub method: Method,
    pub path: String,
    pub query: Form,
    pub headers: HeaderMap,
    pub body: Option<Vec<u8>>, // None: bigger than the server reads
    pub addr: SocketAddr,
}

impl Req {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok())
    }
    pub fn body_text(&self) -> Option<String> {
        self.body.as_ref().map(|b| String::from_utf8_lossy(b).into_owned())
    }
}

// new URL(req.url, 'http://x'): its pathname and searchParams
pub fn parse_target(target: &str) -> Option<(String, Form)> {
    let base = url::Url::parse("http://x").ok()?;
    let u = url::Url::options().base_url(Some(&base)).parse(target).ok()?;
    Some((u.path().to_string(), Form(u.query_pairs().map(|(k, v)| (k.into_owned(), v.into_owned())).collect())))
}

// URLSearchParams
#[derive(Default, Clone, Debug)]
pub struct Form(pub Vec<(String, String)>);

impl Form {
    pub fn parse(text: &str) -> Self {
        let text = text.strip_prefix('?').unwrap_or(text);
        Form(form_urlencoded::parse(text.as_bytes()).map(|(k, v)| (k.into_owned(), v.into_owned())).collect())
    }
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
    pub fn has(&self, key: &str) -> bool {
        self.0.iter().any(|(k, _)| k == key)
    }
}

// what a module answers: plain text or JSON
pub enum Out {
    Text(String),
    Json(Value),
}
impl From<&str> for Out {
    fn from(s: &str) -> Self {
        Out::Text(s.to_string())
    }
}
impl From<Value> for Out {
    fn from(v: Value) -> Self {
        Out::Json(v)
    }
}

pub fn response(status: u16, headers: &[(&str, &str)], body: impl Into<Body>) -> Response {
    let mut res = Response::new(body.into());
    *res.status_mut() = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let h = res.headers_mut();
    h.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    for (k, v) in headers {
        if let (Ok(k), Ok(v)) = (header::HeaderName::try_from(*k), HeaderValue::from_str(v)) {
            h.insert(k, v);
        }
    }
    res
}

pub fn json(status: u16, extra: &[(&str, &str)], body: &Value) -> Response {
    let mut headers = vec![("Content-Type", "application/json")];
    headers.extend_from_slice(extra);
    response(status, &headers, js::stringify(body))
}

pub fn text(status: u16, extra: &[(&str, &str)], body: &str) -> Response {
    let mut headers = vec![("Content-Type", "text/plain")];
    headers.extend_from_slice(extra);
    response(status, &headers, body.to_string())
}

// text/plain for a string, application/json otherwise (records.js, tournaments.js)
pub fn reply(status: u16, extra: &[(&str, &str)], out: Out) -> Response {
    match out {
        Out::Text(s) => text(status, extra, &s),
        Out::Json(v) => json(status, extra, &v),
    }
}

// the request body was bigger than the JS server accepted: it cut the connection, nothing to read here either
pub fn too_big() -> Response {
    response(413, &[], Body::empty())
}
