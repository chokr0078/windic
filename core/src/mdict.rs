//! mdx·mdd 파일의 짜임을 읽는다.
//!
//! 앞머리(속성) → 제목 블록 목록 → 제목 블록 → 내용 블록 목록 → 내용 블록 차례로 놓여 있다.
//! 1.x 판은 수가 4바이트, 2.x 판은 8바이트다. 파일에 적힌 수는 믿지 않고 실제 크기와 비교한다.

use crate::{bad, Error, Res};
use encoding_rs::{Encoding, UTF_16LE, UTF_8};
use memmap2::Mmap;
use rayon::prelude::*;
use ripemd::{Digest, Ripemd128};
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

/// 한 블록을 풀었을 때의 한도. 보통은 수십 KB, 큰 그림도 수십 MB 다.
const MAX_BLOCK: u64 = 1 << 30;

pub struct Mdict {
    pub path: PathBuf,
    map: Mmap,
    pub attrs: HashMap<String, String>,
    pub encoding: &'static Encoding,
    pub is_mdd: bool,
    wide: bool,
    /// 제목 블록 (파일 안 위치, 눌린 크기, 푼 크기)
    keys: Vec<(usize, usize, u64)>,
    pub entries: u64,
    /// 내용 블록 목록이 적힌 곳과 블록 수.
    list: (usize, usize),
    /// 블록 `STEP` 개마다 하나씩 (파일 안 위치, 푼 뒤의 시작 위치). 블록이 수백만 개인 사전이 있어 모두 들고 있지 않는다.
    marks: Vec<(usize, u64)>,
    total: u64,
}

const STEP: usize = 64;

/// 앞에서부터 읽어 나가며 끝을 넘지 않는지 본다.
struct Cursor<'a> {
    data: &'a [u8],
    at: usize,
    wide: bool,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Res<&'a [u8]> {
        let end = self.at.checked_add(n).filter(|&e| e <= self.data.len()).ok_or_else(|| bad("중간에 끊긴 파일입니다"))?;
        let s = &self.data[self.at..end];
        self.at = end;
        Ok(s)
    }
    fn num(&mut self) -> Res<u64> {
        let wide = self.wide;
        let b = self.take(if wide { 8 } else { 4 })?;
        Ok(b.iter().fold(0, |n, &x| n << 8 | x as u64))
    }
    fn size(&mut self) -> Res<usize> {
        usize::try_from(self.num()?).map_err(|_| bad("크기가 이상합니다"))
    }
}

impl Mdict {
    pub fn open(path: &Path) -> Res<Mdict> {
        let io = |e| Error::Io(path.into(), e);
        let file = File::open(path).map_err(io)?;
        // 사전 파일은 읽기만 한다. 쓰는 동안 누가 줄이지 않는 한 안전하다.
        let map = unsafe { Mmap::map(&file) }.map_err(io)?;
        let data = &map[..];
        let mut c = Cursor { data, at: 0, wide: false };
        let n = c.size()?;
        if !(8..=16 << 20).contains(&n) {
            return Err(bad("MDict 사전이 아닙니다"));
        }
        let head = c.take(n)?;
        let sum = c.take(4)?;
        let text = if head[1] == 0 { UTF_16LE.decode_without_bom_handling(head).0 } else { UTF_8.decode(head).0 };
        let text = text.trim_end_matches('\0');
        if !text.trim_start().starts_with('<') {
            return Err(bad("MDict 사전이 아닙니다"));
        }
        let _ = sum;
        let attrs = attributes(text);
        let get = |k: &str| attrs.get(k).map(String::as_str).unwrap_or("");
        let version: f64 = get("GeneratedByEngineVersion").trim().parse().map_err(|_| bad("판 번호가 없습니다"))?;
        if version >= 3.0 {
            return Err(Error::Version(get("GeneratedByEngineVersion").into()));
        }
        let locked = match get("Encrypted") {
            "" | "No" => 0,
            "Yes" => 1,
            n => n.parse::<u32>().unwrap_or(0),
        };
        if locked & 1 != 0 {
            return Err(Error::Locked);
        }
        let is_mdd = text.contains("<Library_Data") || path.extension().is_some_and(|e| e.eq_ignore_ascii_case("mdd"));
        let encoding = if is_mdd {
            UTF_16LE
        } else {
            match get("Encoding").to_ascii_lowercase().as_str() {
                "" | "utf-8" | "utf8" => UTF_8,
                "utf-16" | "utf16" | "utf-16le" => UTF_16LE,
                "gbk" | "gb2312" | "gb18030" => encoding_rs::GB18030,
                e => Encoding::for_label(e.as_bytes()).ok_or_else(|| bad(&format!("모르는 글자 방식 {e}")))?,
            }
        };

        let wide = version >= 2.0;
        c.wide = wide;
        let blocks = c.size()?;
        let entries = c.num()?;
        let info_plain = if wide { c.num()? } else { 0 };
        let info_len = c.size()?;
        let keys_len = c.size()?;
        if wide {
            c.take(4)?;
        }
        let raw = c.take(info_len)?;
        let info = if wide {
            let mut b = raw.to_vec();
            if locked & 2 != 0 {
                unlock(&mut b)?;
            }
            unpack(&b, info_plain)?
        } else {
            raw.to_vec()
        };
        let mut at = c.at;
        let keys_end = at.checked_add(keys_len).filter(|&e| e <= data.len()).ok_or_else(|| bad("중간에 끊긴 파일입니다"))?;
        let mut keys = Vec::with_capacity(blocks.min(info.len() / 8));
        let mut i = Cursor { data: &info, at: 0, wide };
        let unit = if encoding == UTF_16LE { 2 } else { 1 };
        for _ in 0..blocks {
            i.num()?;
            for _ in 0..2 {
                let n = if wide { i.take(2)?.iter().fold(0, |n, &x| n << 8 | x as usize) + 1 } else { i.take(1)?[0] as usize };
                i.take(n * unit)?;
            }
            let (packed, plain) = (i.size()?, i.num()?);
            if packed < 8 || packed > keys_end - at || plain > MAX_BLOCK {
                return Err(bad("제목 블록의 크기가 이상합니다"));
            }
            keys.push((at, packed, plain));
            at += packed;
        }

        c.at = keys_end;
        let blocks = c.size()?;
        c.num()?;
        let list_len = c.size()?;
        c.num()?;
        let list_at = c.at;
        let list = c.take(list_len)?;
        let mut at = c.at;
        let mut l = Cursor { data: list, at: 0, wide };
        let mut marks = Vec::with_capacity(blocks.min(list_len / 8) / STEP + 1);
        let mut start = 0u64;
        for i in 0..blocks {
            if i % STEP == 0 {
                marks.push((at, start));
            }
            let (packed, plain) = (l.size()?, l.num()?);
            if packed < 8 || packed > data.len() - at || plain > MAX_BLOCK {
                return Err(bad("내용 블록의 크기가 이상합니다. 덜 받은 파일일 수 있습니다"));
            }
            at += packed;
            start += plain;
        }
        Ok(Mdict { path: path.into(), map, attrs, encoding, is_mdd, wide, keys, entries, list: (list_at, blocks), marks, total: start })
    }

    pub fn attr(&self, k: &str) -> &str {
        self.attrs.get(k).map(String::as_str).unwrap_or("")
    }

    /// 푼 내용의 전체 길이.
    pub fn total(&self) -> u64 {
        self.total
    }

    /// 색인을 만든 뒤에는 제목 블록 목록이 쓸모없다.
    pub fn forget_keys(&mut self) {
        self.keys = Vec::new();
    }

    /// 모든 제목과 그 내용의 시작 위치. 블록마다 `f` 로 바로 바꿔 메모리를 아낀다.
    pub fn read_keys<T: Send>(&self, f: impl Fn(u64, &str) -> T + Sync) -> Res<Vec<Vec<T>>> {
        let step = if self.wide { 8 } else { 4 };
        self.keys
            .par_iter()
            .map(|&(at, packed, plain)| {
                let b = unpack(&self.map[at..at + packed], plain)?;
                let mut out = Vec::new();
                let mut i = 0;
                while i + step < b.len() {
                    let off = b[i..i + step].iter().fold(0u64, |n, &x| n << 8 | x as u64);
                    i += step;
                    let len = if self.encoding == UTF_16LE {
                        b[i..].chunks_exact(2).position(|c| c == [0, 0]).map(|n| n * 2)
                    } else {
                        memchr::memchr(0, &b[i..])
                    };
                    let len = len.ok_or_else(|| bad("제목이 중간에 끊겼습니다"))?;
                    let key = self.encoding.decode_without_bom_handling(&b[i..i + len]).0;
                    out.push(f(off, &key));
                    i += len + if self.encoding == UTF_16LE { 2 } else { 1 };
                }
                Ok(out)
            })
            .collect()
    }

    /// 푼 내용의 `from..to`. 보통은 블록 하나에 다 들어 있다.
    pub fn record(&self, from: u64, to: u64) -> Res<Vec<u8>> {
        if from > to || to > self.total() || to - from > MAX_BLOCK {
            return Err(bad("내용의 위치가 이상합니다"));
        }
        let mut out = Vec::with_capacity((to - from).min(16 << 20) as usize);
        let mark = self.marks.partition_point(|m| m.1 <= from).saturating_sub(1);
        let Some(&(mut at, mut start)) = self.marks.get(mark) else { return Ok(out) };
        let step = if self.wide { 16 } else { 8 };
        let mut c = Cursor { data: &self.map, at: self.list.0 + mark * STEP * step, wide: self.wide };
        for _ in mark * STEP..self.list.1 {
            if start >= to {
                break;
            }
            let (packed, plain) = (c.size()?, c.num()?);
            let end = start + plain;
            if end > from {
                let b = unpack(&self.map[at..at + packed], plain)?;
                let a = from.saturating_sub(start) as usize;
                let z = (to.min(end) - start) as usize;
                out.extend_from_slice(b.get(a..z).ok_or_else(|| bad("내용이 중간에 끊겼습니다"))?);
            }
            at += packed;
            start = end;
        }
        Ok(out)
    }

    pub fn text(&self, from: u64, to: u64) -> Res<String> {
        let b = self.record(from, to)?;
        let s = self.encoding.decode_without_bom_handling(&b).0;
        Ok(s.trim_end_matches(['\0', '\r', '\n']).to_string())
    }
}

/// 블록 하나를 푼다 — 방식 4바이트, 확인값 4바이트, 자료.
fn unpack(b: &[u8], plain: u64) -> Res<Vec<u8>> {
    if b.len() < 8 || plain > MAX_BLOCK {
        return Err(bad("블록이 너무 짧습니다"));
    }
    let (kind, sum, data) = (b[0] & 0xF, u32::from_be_bytes([b[4], b[5], b[6], b[7]]), &b[8..]);
    let plain = plain as usize;
    let out = match kind {
        0 => data.to_vec(),
        1 => lzokay_native::decompress_all_bounded(data, plain).map_err(|_| bad("LZO 블록이 망가졌습니다"))?,
        2 => {
            // 크기는 파일에 적힌 말일 뿐이라, 압축된 양으로 나올 수 있는 만큼만 미리 잡는다.
            let mut v = Vec::with_capacity(plain.min(data.len().saturating_mul(1032)));
            // 적힌 것보다 큰 자료가 나오면 거기서 멈춘다.
            flate2::read::ZlibDecoder::new(data)
                .take(plain as u64 + 1)
                .read_to_end(&mut v)
                .map_err(|_| bad("압축된 블록이 망가졌습니다"))?;
            v
        }
        _ => return Err(bad("모르는 압축 방식입니다")),
    };
    if out.len() != plain || adler2::adler32_slice(&out) != sum {
        return Err(bad("확인값이 맞지 않는 블록이 있습니다"));
    }
    Ok(out)
}

/// 제목 블록 목록만 가볍게 숨긴 사전을 푼다(`Encrypted="2"`). 등록 번호가 필요 없는 방식이다.
fn unlock(b: &mut [u8]) -> Res<()> {
    if b.len() < 8 {
        return Err(bad("제목 목록이 너무 짧습니다"));
    }
    let mut h = Ripemd128::new();
    h.update(&b[4..8]);
    h.update(0x3695u32.to_le_bytes());
    let key = h.finalize();
    let mut prev = 0x36u8;
    for (i, x) in b[8..].iter_mut().enumerate() {
        let now = *x;
        *x = now.rotate_left(4) ^ prev ^ i as u8 ^ key[i % key.len()];
        prev = now;
    }
    Ok(())
}

/// `이름="값"` 들을 뽑는다. 값 안의 `&lt;` 따위도 푼다.
fn attributes(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut rest = text;
    while let Some(i) = rest.find("=\"") {
        let name = rest[..i].rsplit(|c: char| c.is_whitespace() || c == '<').next().unwrap_or("");
        let after = &rest[i + 2..];
        let Some(end) = after.find('"') else { break };
        out.insert(name.to_string(), unescape(&after[..end]));
        rest = &after[end + 1..];
    }
    out
}

fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&#39;", "'").replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_attributes() {
        let a = attributes("<Dictionary GeneratedByEngineVersion=\"2.0\" Title=\"A &amp; B\" Description=\"&lt;b&gt;x&lt;/b&gt;\n줄\" />");
        assert_eq!(a["GeneratedByEngineVersion"], "2.0");
        assert_eq!(a["Title"], "A & B");
        assert_eq!(a["Description"], "<b>x</b>\n줄");
    }
}
