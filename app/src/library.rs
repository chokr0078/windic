//! 넣은 사전들 — 여닫기, 차례, 함께 찾기.

use crate::settings::{relative, Saved};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use windic_core::dict::Dict;
use windic_core::fold::fold;
use windic_core::Error;

/// 목록에 보이는 낱말 수.
const LIST: usize = 300;

#[derive(Clone)]
enum State {
    Waiting,
    Opening,
    Ready(Arc<Dict>),
    Failed { code: &'static str, text: String },
}

#[derive(Clone)]
struct Slot {
    id: String,
    path: PathBuf,
    on: bool,
    state: State,
}

#[derive(Default)]
pub struct Library(RwLock<Vec<Slot>>);

#[derive(Serialize)]
pub struct Info {
    id: String,
    title: String,
    path: String,
    on: bool,
    ready: bool,
    words: usize,
    error: Option<(&'static str, String)>,
    notes: Vec<String>,
}

#[derive(Serialize)]
pub struct Found {
    words: Vec<String>,
    /// 찾는 말이 없어 앞부분만 같은 것을 보인다.
    near: bool,
}

#[derive(Serialize)]
pub struct Hit {
    id: String,
    title: String,
}

impl Library {
    pub fn add(&self, list: Vec<(PathBuf, bool)>) {
        let mut v = self.0.write().unwrap();
        for (path, on) in list {
            let mut h = DefaultHasher::new();
            path.to_string_lossy().to_lowercase().hash(&mut h);
            let id = format!("{:016x}", h.finish());
            match v.iter_mut().find(|s| s.id == id) {
                // 다시 넣으면 열지 못했던 것을 한 번 더 연다.
                Some(s) if matches!(s.state, State::Failed { .. }) => s.state = State::Waiting,
                Some(_) => {}
                None => v.push(Slot { id, path, on, state: State::Waiting }),
            }
        }
    }

    /// 기다리는 사전을 차례로 연다. 같은 디스크를 여럿이 한꺼번에 읽으면 오히려 느리다.
    pub fn load(self: Arc<Self>, cache: PathBuf, changed: impl Fn() + Send + 'static) {
        std::thread::spawn(move || loop {
            let next = {
                let mut v = self.0.write().unwrap();
                v.iter_mut().find(|s| matches!(s.state, State::Waiting)).map(|s| {
                    s.state = State::Opening;
                    (s.id.clone(), s.path.clone())
                })
            };
            let Some((id, path)) = next else { break };
            changed();
            let state = match Dict::open(&path, &cache) {
                Ok(d) => State::Ready(Arc::new(d)),
                Err(e) => State::Failed {
                    code: match e {
                        Error::Io(..) => "io",
                        Error::Locked => "locked",
                        Error::Version(_) => "version",
                        Error::Bad(_) => "bad",
                    },
                    text: e.to_string(),
                },
            };
            if let Some(s) = self.0.write().unwrap().iter_mut().find(|s| s.id == id) {
                s.state = state;
            }
            changed();
        });
    }

    /// 화면이 모르는 사이에 들어온 사전은 `gone` 이 아니면 뒤에 그대로 둔다.
    pub fn arrange(&self, list: &[(String, bool)], gone: Option<&str>) {
        let mut v = self.0.write().unwrap();
        let mut old = std::mem::take(&mut *v);
        for (id, on) in list {
            if let Some(i) = old.iter().position(|s| &s.id == id) {
                let mut s = old.remove(i);
                s.on = *on;
                v.push(s);
            }
        }
        v.extend(old.into_iter().filter(|s| Some(s.id.as_str()) != gone));
    }

    pub fn saved(&self) -> Vec<Saved> {
        self.0.read().unwrap().iter().map(|s| Saved { path: relative(&s.path), on: s.on }).collect()
    }

    pub fn infos(&self) -> Vec<Info> {
        let v = self.0.read().unwrap();
        v.iter()
            .map(|s| {
                let d = if let State::Ready(d) = &s.state { Some(d) } else { None };
                Info {
                    id: s.id.clone(),
                    title: d.map_or_else(|| s.path.file_stem().unwrap_or_default().to_string_lossy().into_owned(), |d| d.title.clone()),
                    path: s.path.to_string_lossy().into_owned(),
                    on: s.on,
                    ready: d.is_some(),
                    words: d.map_or(0, |d| d.index.len()),
                    error: if let State::Failed { code, text } = &s.state { Some((*code, text.clone())) } else { None },
                    notes: d.map_or_else(Vec::new, |d| d.notes.clone()),
                }
            })
            .collect()
    }

    pub fn get(&self, id: &str) -> Option<Arc<Dict>> {
        self.0.read().unwrap().iter().find(|s| s.id == id).and_then(|s| if let State::Ready(d) = &s.state { Some(d.clone()) } else { None })
    }

    fn open(&self) -> Vec<(String, Arc<Dict>)> {
        let v = self.0.read().unwrap();
        v.iter().filter(|s| s.on).filter_map(|s| if let State::Ready(d) = &s.state { Some((s.id.clone(), d.clone())) } else { None }).collect()
    }

    pub fn search(&self, q: &str) -> Found {
        let mut f = fold(q);
        let dicts = self.open();
        let mut near = false;
        while !f.is_empty() {
            let words = find(&dicts, &f, q.trim(), !near);
            if !words.is_empty() {
                return Found { words, near };
            }
            // 「studying」처럼 없는 꼴이면 뒤를 줄여 가까운 낱말을 보인다.
            f.pop();
            near = true;
        }
        Found { words: Vec::new(), near: false }
    }

    pub fn lookup(&self, word: &str) -> Vec<Hit> {
        let has = |d: &Dict| d.lookup(word).is_ok_and(|v| !v.is_empty());
        self.open().into_iter().filter(|(_, d)| has(d)).map(|(id, d)| Hit { id, title: d.title.clone() }).collect()
    }
}

/// `f` 로 시작하는 낱말, 모자라면 가운데에 든 낱말까지. 띄어쓰기까지 친 것(`typed`)과 같은 낱말이 맨 앞이다.
fn find(dicts: &[(String, Arc<Dict>)], f: &str, typed: &str, inside: bool) -> Vec<String> {
    let mut first = BTreeMap::new();
    for (_, d) in dicts {
        for i in d.index.starting(f).take(LIST) {
            let key = d.index.key(i);
            first.insert((d.index.folded(i).to_string(), key != typed, key.to_string()), ());
        }
    }
    let mut out: Vec<String> = first.into_keys().map(|k| k.2).take(LIST).collect();
    if inside && out.len() < LIST && f.chars().count() > 1 {
        let mut seen: HashSet<String> = out.iter().cloned().collect();
        let mut more: Vec<String> = dicts
            .iter()
            .flat_map(|(_, d)| d.index.containing(f, LIST).into_iter().map(|i| d.index.key(i).to_string()).collect::<Vec<_>>())
            .filter(|k| seen.insert(k.clone()))
            .collect();
        more.sort_by_key(|k| k.chars().count());
        more.truncate(LIST - out.len());
        out.extend(more);
    }
    out
}

/// 고른 것이 폴더면 그 안의 mdx 를 모두 찾는다.
pub fn find_mdx(p: &Path) -> Vec<PathBuf> {
    fn walk(p: &Path, depth: usize, out: &mut Vec<PathBuf>) {
        let Ok(list) = std::fs::read_dir(p) else { return };
        for e in list.flatten() {
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() && depth < 6 {
                walk(&e.path(), depth + 1, out);
            } else if t.is_file() && is_mdx(&e.path()) {
                out.push(e.path());
            }
        }
    }
    let mut out = Vec::new();
    if p.is_dir() {
        walk(p, 0, &mut out);
        out.sort();
    } else if is_mdx(p) {
        out.push(p.into());
    }
    out
}

fn is_mdx(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("mdx"))
}
