//! 사전 하나 — mdx 와 그에 딸린 mdd·꾸밈 파일을 묶어 낱말의 내용을 내준다.

use crate::fold::{fold, fold_path};
use crate::index::Index;
use crate::mdict::Mdict;
use crate::Res;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Dict {
    pub path: PathBuf,
    pub title: String,
    pub index: Index,
    main: Mdict,
    data: Vec<(Mdict, Index)>,
    /// 짧은 번호로 적힌 꾸밈 (번호, 앞, 뒤)
    styles: Vec<(String, String, String)>,
    /// 열지 못한 mdd 의 설명.
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub key: String,
    pub html: String,
}

const MAX_LINKS: usize = 8;
const MAX_ENTRIES: usize = 40;

impl Dict {
    pub fn open(path: &Path, cache: &Path) -> Res<Dict> {
        let mut main = Mdict::open(path)?;
        let index = Index::open(&main, cache)?;
        main.forget_keys();
        let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let title = match plain_text(main.attr("Title")) {
            // 만드는 프로그램이 넣는 기본 글은 제목이 아니다.
            t if t.is_empty() || t.starts_with("Title (No HTML code") => name,
            t => t,
        };
        let (mut data, mut notes) = (Vec::new(), Vec::new());
        for p in companions(path) {
            let open = |mut m: Mdict| {
                let i = Index::open(&m, cache)?;
                m.forget_keys();
                Ok((m, i))
            };
            match Mdict::open(&p).and_then(open) {
                Ok(x) => data.push(x),
                Err(e) => notes.push(format!("{}: {e}", p.file_name().unwrap_or_default().to_string_lossy())),
            }
        }
        let lines: Vec<&str> = main.attr("StyleSheet").lines().collect();
        let styles = lines
            .chunks(3)
            .filter(|c| c[0].trim().parse::<u32>().is_ok())
            .map(|c| (c[0].trim().into(), c.get(1).copied().unwrap_or("").into(), c.get(2).copied().unwrap_or("").into()))
            .collect();
        Ok(Dict { path: path.into(), title, index, main, data, styles, notes })
    }

    pub fn description(&self) -> &str {
        self.main.attr("Description")
    }

    pub fn resources(&self) -> usize {
        self.data.iter().map(|d| d.1.len()).sum()
    }

    /// 낱말의 내용. 똑같은 제목이 있으면 그것만, 없으면 표기만 다른 것까지.
    pub fn lookup(&self, word: &str) -> Res<Vec<Entry>> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        self.follow(word, 0, &mut seen, &mut out)?;
        Ok(out)
    }

    fn follow(&self, word: &str, depth: usize, seen: &mut HashSet<usize>, out: &mut Vec<Entry>) -> Res<()> {
        let word = word.trim();
        let same = self.index.equal(&fold(word));
        let exact: Vec<usize> = same.clone().filter(|&i| self.index.key(i) == word).collect();
        for i in if exact.is_empty() { same.collect() } else { exact } {
            if out.len() >= MAX_ENTRIES || !seen.insert(i) {
                continue;
            }
            let (a, z) = self.index.place(i);
            let text = self.main.text(a, z)?;
            // 다른 제목으로 넘기는 항목.
            if let Some(to) = text.trim_start().strip_prefix("@@@LINK=") {
                if depth < MAX_LINKS {
                    self.follow(to.lines().next().unwrap_or(""), depth + 1, seen, out)?;
                }
                continue;
            }
            out.push(Entry { key: self.index.key(i).into(), html: relink(&self.restyle(text)) });
        }
        Ok(())
    }

    /// `` `1`글`2`글 `` 을 앞머리에 적힌 꾸밈으로 바꾼다.
    fn restyle(&self, text: String) -> String {
        if self.styles.is_empty() || !text.contains('`') {
            return text;
        }
        let mut out = String::with_capacity(text.len() * 2);
        let mut rest = &text[..];
        let mut close = "";
        while let Some(i) = rest.find('`') {
            let after = &rest[i + 1..];
            let style = after.find('`').and_then(|j| self.styles.iter().find(|s| s.0 == after[..j]).map(|s| (j, s)));
            match style {
                Some((j, s)) => {
                    out.push_str(&rest[..i]);
                    out.push_str(close);
                    out.push_str(&s.1);
                    close = &s.2;
                    rest = &after[j + 1..];
                }
                None => {
                    out.push_str(&rest[..=i]);
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        out.push_str(close);
        out
    }

    /// 그림·소리·꾸밈 파일. 사전 옆에 풀어 둔 파일이 mdd 보다 먼저다.
    pub fn resource(&self, name: &str) -> Option<Vec<u8>> {
        let f = fold_path(name);
        if f.is_empty() {
            return None;
        }
        if let Some(b) = self.loose(&f) {
            return Some(b);
        }
        self.data.iter().find_map(|(m, x)| {
            let i = x.equal(&f).next()?;
            let (a, z) = x.place(i);
            m.record(a, z).ok()
        })
    }

    fn loose(&self, name: &str) -> Option<Vec<u8>> {
        // 사전을 내려받기 폴더에 두는 일이 많다. 꾸밈·그림·소리만, 그 폴더 안의 것만 내준다.
        mime(name)?;
        // 윈도는 이름 끝의 빈칸과 점을 떼고 읽으므로 「.. 」도 「..」이 된다.
        if name.split('\\').any(|p| p.is_empty() || p.ends_with(['.', ' ']) || p.contains([':', '/'])) {
            return None;
        }
        let p = self.path.parent()?.join(name.replace('\\', "/"));
        let meta = fs::symlink_metadata(&p).ok()?;
        if !meta.is_file() || meta.len() > 64 << 20 {
            return None;
        }
        fs::read(p).ok()
    }
}

/// `사전.mdd`, `사전.1.mdd`, `사전.2.mdd` …
fn companions(path: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let first = path.with_extension("mdd");
    if first.is_file() {
        out.push(first);
    }
    for i in 1.. {
        let p = path.with_extension(format!("{i}.mdd"));
        if !p.is_file() {
            break;
        }
        out.push(p);
    }
    out
}

pub fn mime(name: &str) -> Option<&'static str> {
    let ext = name.rsplit('.').next()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "png" => "image/png",
        "jpg" | "jpeg" | "jfif" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "tif" | "tiff" => "image/tiff",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "eot" => "application/vnd.ms-fontobject",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" | "oga" | "opus" => "audio/ogg",
        "m4a" | "aac" => "audio/mp4",
        "spx" => "audio/x-speex",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        _ => return None,
    })
}

/// 자료를 가리키는 여러 표기(`file://x`, `/x`, `\x`)를 사전 안의 상대 경로로 맞춘다.
pub fn relink(html: &str) -> String {
    let b = html.as_bytes();
    let mut out = String::with_capacity(html.len() + 64);
    let mut done = 0;
    for at in memchr::memchr_iter(b'=', b) {
        if at < done {
            continue;
        }
        let name = html[..at].trim_end();
        let tail = &name.as_bytes()[name.len().saturating_sub(6)..];
        let is = |s: &[u8]| tail.len() >= s.len() && tail[tail.len() - s.len()..].eq_ignore_ascii_case(s);
        if !(is(b"src") || is(b"href") || is(b"poster")) {
            continue;
        }
        let mut v = at + 1;
        while b.get(v).is_some_and(|c| matches!(c, b' ' | b'"' | b'\'')) {
            v += 1;
        }
        let rest = &html[v..];
        let mut skip = 0;
        if rest.len() >= 7 && rest.is_char_boundary(7) && rest[..7].eq_ignore_ascii_case("file://") {
            skip = 7;
        } else if rest.starts_with("//") {
            continue; // 인터넷 주소
        }
        skip += rest[skip..].bytes().take_while(|c| matches!(c, b'/' | b'\\')).count();
        if skip > 0 {
            out.push_str(&html[done..v]);
            done = v + skip;
        }
    }
    out.push_str(&html[done..]);
    out
}

fn plain_text(s: &str) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in s.chars() {
        match c {
            '<' => tag = true,
            '>' => tag = false,
            _ if !tag => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_become_relative() {
        assert_eq!(relink(r#"<img src="file://a.png"><img SRC='/b/c.png'><img src=\d.png>"#), r#"<img src="a.png"><img SRC='b/c.png'><img src=d.png>"#);
        let same = r#"<a href="entry://말">말</a><a href="http://x.y/z"><img src="//x/y.png"> a = /b"#;
        assert_eq!(relink(same), same);
        assert_eq!(plain_text("<b>표준</b>\n 사전"), "표준 사전");
    }
}
