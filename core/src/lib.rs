//! MDict 사전(mdx·mdd) 엔진 — 읽기, 제목 색인, 찾기.

pub mod dict;
pub mod fold;
pub mod index;
pub mod mdict;
pub mod speex;

use std::fmt;
use std::path::PathBuf;

pub type Res<T> = Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Io(PathBuf, std::io::Error),
    /// 파일이 망가졌거나 MDict 사전이 아니다.
    Bad(String),
    /// 등록 번호가 있어야 열리는 사전.
    Locked,
    /// 아직 읽지 못하는 새 형식.
    Version(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Io(p, e) => write!(f, "{}: {e}", p.display()),
            Error::Bad(s) => write!(f, "사전을 읽을 수 없습니다 — {s}"),
            Error::Locked => write!(f, "등록 번호가 있어야 열리는 사전입니다"),
            Error::Version(v) => write!(f, "MDict {v} 형식은 아직 읽지 못합니다"),
        }
    }
}

impl std::error::Error for Error {}

pub(crate) fn bad(s: &str) -> Error {
    Error::Bad(s.into())
}
