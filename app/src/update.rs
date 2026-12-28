//! 새 버전 알아보기·받기·바꾸기. 여러 프로그램이 함께 쓰는 파일이라 `글\app-kit` 에서 고치고 옮긴다.
//!
//! 릴리스마다 `update.txt` 하나에 버전·날짜·파일 지문을 적고 서명한다.
//!
//!   SimplePlayer 1.1.0 2027-01-03
//!   <SHA-256> <크기> SimplePlayer.exe
//!   …
//!   sig <앞의 글 전체에 한 ECDSA P-256 서명>
//!
//! 올려 둔 곳이 뚫려도 가짜 파일로 바뀌지 않게 서명이 맞는 것만 쓴다. 받는 파일의 이름과 자리는
//! `update.txt` 가 아니라 프로그램에 든 `release/app.txt` 를 따른다.
#![allow(dead_code)]

use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicUsize, Ordering};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError};
use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::Win32::Security::Cryptography::*;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE};

const LIMIT: usize = 300 << 20;
/// 새 버전 파일을 인터넷 대신 이 폴더에서 읽는다(시험용). 서명은 똑같이 확인한다.
const TEST: &str = "APPKIT_RELEASE";

/// 지금까지 받은 양. 화면에 보여 줄 때 읽는다.
pub static GOT: AtomicUsize = AtomicUsize::new(0);

/// `release/app.txt` 의 내용. 배포 도구(tools/make_release.py)도 같은 파일을 읽는다.
#[derive(Clone, Copy)]
pub struct App {
    pub text: &'static str,
    pub key: &'static str,
    pub version: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub date: String,
    files: Vec<(String, usize, [u8; 32])>,
}

pub type Files = Vec<(PathBuf, Vec<u8>)>;

/// 프로그램이 적어 두는 것. 설정 파일에 넣는 방법은 프로그램마다 다르다.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    /// 하루에 한 번 새 버전을 확인하는가.
    pub daily: bool,
    /// 마지막으로 확인한 날.
    pub checked: String,
    /// 마지막으로 알아낸 새 버전.
    pub noticed: String,
}

impl Default for Saved {
    fn default() -> Self {
        Saved { daily: true, checked: String::new(), noticed: String::new() }
    }
}

impl Saved {
    /// 오늘 확인할 차례인가. 시험으로 띄웠으면(`test`) 시험용 폴더가 있을 때만 확인해 인터넷에 나가지 않는다.
    pub fn due(&self, test: bool) -> bool {
        self.daily && self.checked != today() && (!test || std::env::var_os(TEST).is_some())
    }
    pub fn learn(&mut self, r: &Option<Release>) {
        self.checked = today();
        self.noticed = r.as_ref().map(|r| r.version.clone()).unwrap_or_default();
    }
    /// 아직 받지 않은 새 버전.
    pub fn waiting(&self, app: &App) -> Option<&str> {
        newer(&self.noticed, app.version).then_some(&self.noticed)
    }
}

/// 실패한 이유. 숫자는 HTTP 상태나 윈도 오류 번호.
#[derive(Clone, Debug, PartialEq)]
pub enum Fail {
    Net(u32),
    /// 서명이나 지문이 맞지 않는다.
    Fake,
    Write(String),
}

impl Fail {
    pub fn korean(&self) -> String {
        match self {
            Fail::Net(n) => format!("깃허브에 접속하지 못했습니다({n})."),
            Fail::Fake => "받은 파일의 서명이 맞지 않아 쓰지 않았습니다.".into(),
            Fail::Write(e) => format!("파일을 바꾸지 못했습니다. 지금 버전은 그대로입니다.\r\n{e}"),
        }
    }
}

impl App {
    fn all(&self, k: &str) -> impl Iterator<Item = &'static str> + '_ {
        let k = k.to_string();
        self.text.lines().filter_map(move |l| l.split_once('=').filter(|(a, _)| a.trim() == k).map(|(_, b)| b.trim()))
    }
    pub fn get(&self, k: &str) -> &'static str {
        self.all(k).next().unwrap_or("")
    }
    /// 올린 이름과 실제 자리. 첫째는 실행 파일 자신이라 이름을 바꿔 두었어도 맞다.
    fn files(&self) -> Vec<(&'static str, PathBuf)> {
        let exe = std::env::current_exe().unwrap_or_default();
        let home = exe.parent().map(Path::to_path_buf).unwrap_or_default();
        let place = |(i, l): (usize, &'static str)| {
            let (asset, path) = l.split_once(' ').unwrap_or((l, l));
            (asset, if i == 0 { exe.clone() } else { home.join(path.trim()) })
        };
        self.all("file").enumerate().map(place).collect()
    }

    fn fetch(&self, from: &str, file: &str) -> Result<Vec<u8>, Fail> {
        match std::env::var_os(TEST) {
            Some(d) => std::fs::read(Path::new(&d).join(file)).map_err(|_| Fail::Net(404)),
            None => get(self.get("id"), "github.com", &format!("/{}/releases/{from}/{file}", self.get("repo"))).map_err(Fail::Net),
        }
    }

    /// 새 버전이 없으면 `None`. 인터넷을 기다리므로 뒤에서 부른다.
    pub fn check(&self) -> Result<Option<Release>, Fail> {
        match self.fetch("latest/download", "update.txt") {
            // 아직 하나도 올리지 않았으면 새 버전이 없는 것과 같다.
            Err(Fail::Net(404)) => Ok(None),
            Err(e) => Err(e),
            Ok(b) => {
                let r = read(&String::from_utf8_lossy(&b), self.get("id"), self.key).ok_or(Fail::Fake)?;
                Ok(newer(&r.version, self.version).then_some(r))
            }
        }
    }

    /// 지금 것과 다른 파일만 받아 지문을 확인한다. 아직 아무것도 바꾸지 않는다.
    pub fn download(&self, r: &Release) -> Result<Files, Fail> {
        GOT.store(0, Ordering::Relaxed);
        let mut out = Vec::new();
        for (asset, to) in self.files() {
            let Some((_, size, sha)) = r.files.iter().find(|x| x.0 == asset) else { continue };
            if std::fs::read(&to).is_ok_and(|b| sha256(&b) == *sha) {
                continue;
            }
            let b = self.fetch(&format!("download/v{}", r.version), asset)?;
            if b.len() != *size || sha256(&b) != *sha {
                return Err(Fail::Fake);
            }
            out.push((to, b));
        }
        Ok(out)
    }

    /// 앞서 바꾸고 남은 옛 파일을 지운다. 켤 때 부른다.
    pub fn clean(&self) {
        for (_, p) in self.files() {
            for end in [".old", ".new"] {
                let _ = std::fs::remove_file(with_end(&p, end));
            }
        }
    }
}

fn with_end(p: &Path, end: &str) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(end);
    s.into()
}

/// 돌고 있는 파일은 덮어쓸 수 없지만 이름은 바꿀 수 있다. 옛 파일을 `.old` 로 돌려 두고 새 파일을 넣는다.
/// 하나라도 실패하면 모두 되돌린다.
pub fn replace(files: &Files) -> Result<(), Fail> {
    let undo_new = || files.iter().for_each(|(to, _)| drop(std::fs::remove_file(with_end(to, ".new"))));
    // 다 쓴 뒤에 바꾸기 시작한다.
    for (to, b) in files {
        if let Err(e) = std::fs::write(with_end(to, ".new"), b) {
            undo_new();
            return Err(Fail::Write(e.to_string()));
        }
    }
    let mut done: Vec<&PathBuf> = Vec::new();
    let r = files.iter().try_for_each(|(to, _)| {
        if to.exists() {
            std::fs::rename(to, with_end(to, ".old"))?;
        }
        done.push(to);
        std::fs::rename(with_end(to, ".new"), to)
    });
    r.map_err(|e: std::io::Error| {
        undo(done.iter().copied());
        undo_new();
        Fail::Write(e.to_string())
    })
}

/// 옛 파일을 제자리에 돌려놓는다. 새 판에서 처음 생긴 파일은 지운다.
fn undo<'a>(done: impl DoubleEndedIterator<Item = &'a PathBuf>) {
    for to in done.rev() {
        let old = with_end(to, ".old");
        let _ = if old.exists() { std::fs::rename(old, to) } else { std::fs::remove_file(to) };
    }
}

/// 새 프로그램을 켠다. 새 프로그램은 [`after`] 로 이 프로그램이 끝나기를 기다린다.
pub fn restart(more: &[&str]) -> Result<(), Fail> {
    let exe = std::env::current_exe().map_err(|e| Fail::Write(e.to_string()))?;
    let id = std::process::id().to_string();
    std::process::Command::new(exe).args(["/after", &id]).args(more).spawn().map(drop).map_err(|e| Fail::Write(e.to_string()))
}

/// 실행 인자가 「/after 번호」로 시작하면 그 프로그램이 끝나기를 기다리고 두 인자를 뺀다. 맨 먼저 부른다.
pub fn after<T: AsRef<std::ffi::OsStr>>(args: &mut Vec<T>) {
    if args.first().is_none_or(|a| a.as_ref() != "/after") {
        return;
    }
    args.remove(0);
    if args.is_empty() {
        return;
    }
    if let Some(id) = args.remove(0).as_ref().to_str().and_then(|s| s.parse().ok()) {
        unsafe {
            let p = OpenProcess(PROCESS_SYNCHRONIZE, 0, id);
            if !p.is_null() {
                WaitForSingleObject(p, 15000);
                CloseHandle(p);
            }
        }
    }
}

pub fn today() -> String {
    unsafe {
        let mut t = std::mem::zeroed();
        GetLocalTime(&mut t);
        format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay)
    }
}

// ── 서명과 지문 ──

fn hex<const N: usize>(s: &str) -> Option<[u8; N]> {
    let mut out = [0; N];
    if s.len() != N * 2 || !s.is_ascii() {
        return None;
    }
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

fn sha256(b: &[u8]) -> [u8; 32] {
    let mut out = [0; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, null(), 0, b.as_ptr(), b.len() as u32, out.as_mut_ptr(), 32) };
    out
}

fn signed(text: &[u8], sig: &[u8; 64], key: &[u8; 64]) -> bool {
    let mut blob = Vec::from(BCRYPT_ECDSA_PUBLIC_P256_MAGIC.to_le_bytes());
    blob.extend_from_slice(&32u32.to_le_bytes());
    blob.extend_from_slice(key);
    let hash = sha256(text);
    unsafe {
        let mut k = null_mut();
        if BCryptImportKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, null_mut(), BCRYPT_ECCPUBLIC_BLOB, &mut k, blob.as_ptr(), blob.len() as u32, 0) != 0 {
            return false;
        }
        let ok = BCryptVerifySignature(k, null(), hash.as_ptr(), 32, sig.as_ptr(), 64, 0) == 0;
        BCryptDestroyKey(k);
        ok
    }
}

/// 서명이 맞고 이 프로그램의 것이며 글이 온전할 때만 돌려준다.
fn read(text: &str, id: &str, key: &str) -> Option<Release> {
    let (body, sig) = text.split_at(text.rfind("sig ")?);
    if !signed(body.as_bytes(), &hex(sig[4..].trim())?, &hex(key.trim())?) {
        return None;
    }
    let mut lines = body.lines();
    let mut head = lines.next()?.split(' ');
    if head.next()? != id {
        return None;
    }
    let (version, date) = (head.next()?.to_string(), head.next()?.to_string());
    parts(&version)?;
    let file = |l: &str| {
        let mut w = l.splitn(3, ' ');
        let (sha, size, name) = (hex(w.next()?)?, w.next()?.parse().ok()?, w.next()?.to_string());
        Some((name, size, sha))
    };
    Some(Release { version, date, files: lines.map(file).collect::<Option<_>>()? })
}

fn parts(v: &str) -> Option<[u32; 3]> {
    let mut p = v.split('.').map(|x| x.parse().ok());
    let out = [p.next()??, p.next()??, p.next()??];
    p.next().is_none().then_some(out)
}

/// `a` 가 `b` 보다 새 버전인가. 읽을 수 없으면 아니라고 본다.
fn newer(a: &str, b: &str) -> bool {
    matches!((parts(a), parts(b)), (Some(a), Some(b)) if a > b)
}

// ── 받기 ──

struct Handle(*mut c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

fn good(v: i32) -> Result<(), u32> {
    if v != 0 { Ok(()) } else { Err(unsafe { GetLastError() }.max(1)) }
}
fn open(h: *mut c_void) -> Result<Handle, u32> {
    good(!h.is_null() as i32).map(|_| Handle(h))
}

/// HTTPS 로 파일 하나를 받는다. 보내는 것은 프로그램 이름뿐이다.
fn get(id: &str, host: &str, path: &str) -> Result<Vec<u8>, u32> {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe {
        let session = open(WinHttpOpen(wide(id).as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0))?;
        WinHttpSetTimeouts(session.0, 8000, 8000, 8000, 15000);
        let tls = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 | WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3;
        WinHttpSetOption(session.0, WINHTTP_OPTION_SECURE_PROTOCOLS, &tls as *const u32 as _, 4);
        let connect = open(WinHttpConnect(session.0, wide(host).as_ptr(), 443, 0))?;
        let request = open(WinHttpOpenRequest(connect.0, wide("GET").as_ptr(), wide(path).as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE))?;
        let off = WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION;
        WinHttpSetOption(request.0, WINHTTP_OPTION_DISABLE_FEATURE, &off as *const u32 as _, 4);
        good(WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0))?;
        good(WinHttpReceiveResponse(request.0, null_mut()))?;
        let (mut code, mut size) = (0u32, 4u32);
        good(WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, null(), &mut code as *mut u32 as _, &mut size, null_mut()))?;
        if code != 200 {
            return Err(code);
        }
        let (mut out, mut part) = (Vec::new(), vec![0u8; 64 << 10]);
        loop {
            let mut n = 0u32;
            good(WinHttpReadData(request.0, part.as_mut_ptr() as _, part.len() as u32, &mut n))?;
            if n == 0 {
                return Ok(out);
            }
            out.extend_from_slice(&part[..n as usize]);
            GOT.fetch_add(n as usize, Ordering::Relaxed);
            if out.len() > if path.ends_with(".txt") { 1 << 20 } else { LIMIT } {
                return Err(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() {
        assert!(newer("1.10.0", "1.9.9") && newer("2.0.0", "1.99.99"));
        assert!(!newer("1.0.0", "1.0.0") && !newer("0.9.0", "1.0.0") && !newer("1.1", "1.0.0") && !newer("x", "1.0.0"));
    }
    /// 진짜 깃허브에서 다른 주소로 넘겨주는 파일을 받는다.
    #[test]
    #[ignore]
    fn github() {
        let host = "github.com";
        let one = "/BurntSushi/ripgrep/releases/download/14.1.1/ripgrep-14.1.1-x86_64-pc-windows-msvc.zip.sha256";
        assert!(String::from_utf8(get("AppKitTest", host, one).unwrap()).unwrap().contains("ripgrep-14.1.1"));
        assert_eq!(get("AppKitTest", host, "/BurntSushi/ripgrep/releases/download/14.1.1/none.txt"), Err(404));
    }
}
