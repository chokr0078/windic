//! 제목 색인 — 처음 열 때 한 번 만들어 파일로 두고, 다음부터는 메모리에 올리지 않고 그대로 읽는다.
//!
//! 짜임: 앞머리(표식·원본 지문·수·길이) → 항목(고른 제목 차례) → 고른 제목 글 → 본래 제목 글.
//! 글은 `\0` 으로 나누므로 한꺼번에 훑어 가운데 낱말도 찾을 수 있다.

use crate::fold::{fold, fold_path};
use crate::mdict::Mdict;
use crate::{bad, Error, Res};
use memchr::memmem;
use memmap2::Mmap;
use rayon::prelude::*;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::ops::Range;
use std::path::Path;

const MAGIC: &[u8; 8] = b"WDCIDX01";
const HEAD: usize = 40;
const ENTRY: usize = 24;

pub struct Index {
    map: Mmap,
    count: usize,
    folds: usize,
    keys: usize,
}

/// 파일을 옮기거나 이름을 바꿔도 같은 색인을 쓰도록 내용에서 지문을 뜬다.
pub fn fingerprint(path: &Path) -> Res<u64> {
    use std::io::{Read, Seek, SeekFrom};
    let io = |e| Error::Io(path.into(), e);
    let mut f = File::open(path).map_err(io)?;
    let len = f.metadata().map_err(io)?.len();
    let mut b = vec![0; 128 << 10];
    let mut h = 0xcbf2_9ce4_8422_2325u64 ^ len;
    for at in [0, len / 2, len.saturating_sub(b.len() as u64)] {
        f.seek(SeekFrom::Start(at)).map_err(io)?;
        let mut n = 0;
        while n < b.len() {
            match f.read(&mut b[n..]).map_err(io)? {
                0 => break,
                k => n += k,
            }
        }
        for &x in &b[..n] {
            h = (h ^ x as u64).wrapping_mul(0x100_0000_01b3);
        }
    }
    Ok(h)
}

impl Index {
    /// `cache` 안의 색인을 열고, 없거나 맞지 않으면 만든다.
    pub fn open(m: &Mdict, cache: &Path) -> Res<Index> {
        let print = fingerprint(&m.path)?;
        let path = cache.join(format!("{print:016x}.idx"));
        if let Some(i) = Self::load(&path, print) {
            return Ok(i);
        }
        // 같은 내용의 사전 둘을 함께 넣어도 색인은 하나씩 만든다.
        static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = Self::load(&path, print) {
            return Ok(i);
        }
        fs::create_dir_all(cache).map_err(|e| Error::Io(cache.into(), e))?;
        // 만들다가 꺼져서 남은 것을 치운다.
        for f in fs::read_dir(cache).into_iter().flatten().flatten() {
            let n = f.file_name().to_string_lossy().into_owned();
            if n.starts_with(&format!("{print:016x}.")) && n.ends_with(".tmp") {
                let _ = fs::remove_file(f.path());
            }
        }
        Self::build(m, &path, print)?;
        Self::load(&path, print).ok_or_else(|| bad("색인을 만들지 못했습니다"))
    }

    fn load(path: &Path, print: u64) -> Option<Index> {
        let map = unsafe { Mmap::map(&File::open(path).ok()?) }.ok()?;
        if map.len() < HEAD || &map[..8] != MAGIC || u64_at(&map, 8) != print {
            return None;
        }
        let count = usize::try_from(u64_at(&map, 16)).ok()?;
        let folds = HEAD.checked_add(count.checked_mul(ENTRY)?)?;
        let keys = folds.checked_add(usize::try_from(u64_at(&map, 24)).ok()?)?;
        let end = keys.checked_add(usize::try_from(u64_at(&map, 32)).ok()?)?;
        (end == map.len()).then_some(Index { map, count, folds, keys })
    }

    fn build(m: &Mdict, path: &Path, print: u64) -> Res<()> {
        let f = if m.is_mdd { fold_path } else { fold };
        let parts = m.read_keys(|off, key| (off, f(key).into_boxed_str(), key.trim().to_string().into_boxed_str()))?;
        let mut all: Vec<(u64, u64, Box<str>, Box<str>)> = Vec::with_capacity(parts.iter().map(Vec::len).sum());
        for (off, f, k) in parts.into_iter().flatten() {
            all.push((off, 0, f, k));
        }
        // 내용의 끝은 다음 내용의 시작이다. 제목은 위치 차례로 적혀 있지 않을 수도 있다.
        all.par_sort_unstable_by_key(|e| e.0);
        let mut end = m.total();
        for i in (0..all.len()).rev() {
            if i + 1 < all.len() && all[i + 1].0 != all[i].0 {
                end = all[i + 1].0;
            }
            all[i].1 = end;
            if all[i].0 > end {
                return Err(bad("제목이 내용 밖을 가리킵니다"));
            }
        }
        all.par_sort_unstable_by(|a, b| (&a.2, &a.3, a.0).cmp(&(&b.2, &b.3, b.0)));

        let folds: u64 = all.iter().map(|e| e.2.len() as u64 + 1).sum();
        let keys: u64 = all.iter().map(|e| e.3.len() as u64 + 1).sum();
        if folds.max(keys) > u32::MAX as u64 {
            return Err(bad("제목이 너무 많습니다"));
        }
        // 다 쓴 다음 제 이름을 붙여, 도중에 꺼져도 반쪽 색인이 쓰이지 않게 한다.
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let io = |e| Error::Io(tmp.clone(), e);
        let mut w = BufWriter::with_capacity(1 << 20, File::create(&tmp).map_err(io)?);
        let mut write = || -> std::io::Result<()> {
            w.write_all(MAGIC)?;
            for n in [print, all.len() as u64, folds, keys] {
                w.write_all(&n.to_le_bytes())?;
            }
            let (mut a, mut b) = (0u32, 0u32);
            for e in &all {
                w.write_all(&e.0.to_le_bytes())?;
                w.write_all(&e.1.to_le_bytes())?;
                w.write_all(&a.to_le_bytes())?;
                w.write_all(&b.to_le_bytes())?;
                a += e.2.len() as u32 + 1;
                b += e.3.len() as u32 + 1;
            }
            for e in &all {
                w.write_all(e.2.replace('\0', " ").as_bytes())?;
                w.write_all(&[0])?;
            }
            for e in &all {
                w.write_all(e.3.replace('\0', " ").as_bytes())?;
                w.write_all(&[0])?;
            }
            w.flush()
        };
        write().map_err(io)?;
        drop(w);
        fs::rename(&tmp, path).map_err(|e| Error::Io(path.into(), e))
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    fn entry(&self, i: usize) -> &[u8] {
        &self.map[HEAD + i * ENTRY..HEAD + (i + 1) * ENTRY]
    }

    fn string(&self, base: usize, i: usize, field: usize, limit: usize) -> &str {
        let a = base + u32_at(self.entry(i), field) as usize;
        let z = if i + 1 < self.count { base + u32_at(self.entry(i + 1), field) as usize } else { limit };
        self.map.get(a..z.saturating_sub(1)).and_then(|b| std::str::from_utf8(b).ok()).unwrap_or("")
    }

    pub fn folded(&self, i: usize) -> &str {
        self.string(self.folds, i, 16, self.keys)
    }

    pub fn key(&self, i: usize) -> &str {
        self.string(self.keys, i, 20, self.map.len())
    }

    pub fn place(&self, i: usize) -> (u64, u64) {
        let e = self.entry(i);
        (u64_at(e, 0), u64_at(e, 8))
    }

    fn first(&self, test: impl Fn(&str) -> bool) -> usize {
        let (mut a, mut z) = (0, self.count);
        while a < z {
            let mid = a + (z - a) / 2;
            if test(self.folded(mid)) { a = mid + 1 } else { z = mid }
        }
        a
    }

    /// 고른 제목이 `f` 로 시작하는 항목들.
    pub fn starting(&self, f: &str) -> Range<usize> {
        let a = self.first(|k| k < f);
        a..self.first(|k| k < f || k.starts_with(f))
    }

    /// 고른 제목이 `f` 와 같은 항목들.
    pub fn equal(&self, f: &str) -> Range<usize> {
        let a = self.first(|k| k < f);
        a..self.first(|k| k <= f)
    }

    /// 가운데나 끝에 `f` 가 든 항목들. 시작하는 것은 뺀다.
    pub fn containing(&self, f: &str, limit: usize) -> Vec<usize> {
        let mut out = Vec::new();
        if f.is_empty() || f.contains('\0') {
            return out;
        }
        let text = &self.map[self.folds..self.keys];
        let mut last = usize::MAX;
        for at in memmem::find_iter(text, f) {
            let (mut a, mut z) = (0, self.count);
            while a < z {
                let mid = a + (z - a) / 2;
                if u32_at(self.entry(mid), 16) as usize <= at { a = mid + 1 } else { z = mid }
            }
            let Some(i) = a.checked_sub(1) else { continue };
            if i != last && u32_at(self.entry(i), 16) as usize != at {
                out.push(i);
                if out.len() >= limit {
                    break;
                }
            }
            last = i;
        }
        out
    }
}

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}
fn u64_at(b: &[u8], i: usize) -> u64 {
    u32_at(b, i) as u64 | (u32_at(b, i + 4) as u64) << 32
}
