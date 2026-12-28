//! 사전 내용을 `http://dict.localhost/<사전>/…` 주소로 내준다.
//!
//! 사전은 남이 만든 HTML 과 스크립트라 프로그램 화면과 다른 주소에 두어 서로 건드리지 못하게 하고,
//! 사전 밖으로는 아무것도 부르지 못하게 막는다.

use crate::library::Library;
use percent_encoding::percent_decode_str;
use tauri::http::{Response, Uri};
use windic_core::dict::mime;
use windic_core::speex;

const POLICY: &str = "default-src 'self' data: blob: 'unsafe-inline' 'unsafe-eval'; form-action 'none'; frame-src 'self'; object-src 'none'; base-uri 'self'";

pub fn serve(lib: &Library, uri: &Uri) -> Response<Vec<u8>> {
    answer(lib, uri).unwrap_or_else(|| reply(404, "text/plain", Vec::new()))
}

fn answer(lib: &Library, uri: &Uri) -> Option<Response<Vec<u8>>> {
    let (id, name) = uri.path().trim_start_matches('/').split_once('/')?;
    let dict = lib.get(id)?;
    if name.is_empty() {
        let (mut word, mut class) = (String::new(), "");
        for kv in uri.query().unwrap_or("").split('&') {
            match kv.split_once('=') {
                Some(("w", v)) => word = decode(v),
                Some(("dark", "1")) => class = "wd-dark",
                _ => {}
            }
        }
        let html: Vec<String> = dict.lookup(&word).ok()?.into_iter().map(|e| e.html).collect();
        // 닫지 않은 태그가 있어도 돌아가도록 맨 앞에 둔다. 따로 받게 하면 늦을 때 흰 맨모습이 보이므로 함께 보낸다.
        let page = format!(
            "<!doctype html><html class=\"{class}\"><head><meta charset=\"utf-8\"><style>{}</style><script>{}</script></head><body>{}</body></html>",
            include_str!("../ui/entry.css"),
            include_str!("../ui/entry.js"),
            html.join("<hr class=\"wd-hr\">")
        );
        return Some(reply(200, "text/html; charset=utf-8", page.into_bytes()));
    }
    let name = decode(name);
    let data = dict.resource(&name)?;
    let kind = mime(&name).unwrap_or("application/octet-stream");
    if kind == "audio/x-speex" {
        return Some(reply(200, "audio/wav", speex::to_wav(&data)?));
    }
    Some(reply(200, kind, data))
}

fn decode(s: &str) -> String {
    percent_decode_str(s).decode_utf8_lossy().into_owned()
}

fn reply(code: u16, kind: &str, body: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder()
        .status(code)
        .header("Content-Type", kind)
        .header("Content-Security-Policy", POLICY)
        .header("X-Content-Type-Options", "nosniff")
        .header("Cache-Control", "no-store")
        .body(body)
        .unwrap()
}
