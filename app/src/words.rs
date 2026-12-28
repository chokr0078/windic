//! 즐겨찾기와 기록 — 낱말만 적는다. 설정과 따로 `favorites.json`·`history.json` 에 둔다.
//! 사전 내용은 이 파일들을 읽을 수 없다(명령도 주소도 주지 않는다).

use crate::settings::write;
use serde::Serialize;
use std::fs;
use std::path::Path;

/// 기록에 남기는 낱말 수. 즐겨찾기는 줄이지 않는다.
const HISTORY: usize = 500;

/// 둘 다 새것이 앞이다.
#[derive(Clone, Default, Serialize)]
pub struct Words {
    pub stars: Vec<String>,
    pub history: Vec<String>,
}

impl Words {
    pub fn load(data: &Path) -> Words {
        Words { stars: read(data, "favorites"), history: read(data, "history") }
    }

    pub fn star(&mut self, data: &Path, word: String, on: bool) {
        self.stars.retain(|w| *w != word);
        if on {
            self.stars.insert(0, word);
        }
        save(data, "favorites", &self.stars);
    }

    pub fn visit(&mut self, data: &Path, word: String) {
        self.history.retain(|w| *w != word);
        self.history.insert(0, word);
        self.history.truncate(HISTORY);
        save(data, "history", &self.history);
    }

    /// 낱말 하나, 없으면 모두 지운다.
    pub fn forget(&mut self, data: &Path, word: Option<String>) {
        self.history.retain(|w| word.as_ref().is_some_and(|x| x != w));
        save(data, "history", &self.history);
    }
}

fn read(data: &Path, name: &str) -> Vec<String> {
    let p = data.join(format!("{name}.json"));
    match fs::read(&p).map(|b| serde_json::from_slice(&b)) {
        Ok(Ok(v)) => v,
        Ok(Err(_)) => {
            // 읽지 못하는 파일은 덮어쓰지 않고 남겨 둔다.
            let _ = fs::rename(&p, data.join(format!("{name}.bad.json")));
            Vec::new()
        }
        Err(_) => Vec::new(),
    }
}

fn save(data: &Path, name: &str, list: &[String]) {
    write(data, name, &serde_json::to_string_pretty(list).unwrap_or_default());
}
