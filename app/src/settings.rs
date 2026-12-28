//! 설정과 색인은 실행 파일 옆 `data` 폴더에 둔다. 폴더째 USB 에 옮겨도 그대로 쓰기 위해서다.
//! 그곳에 쓸 수 없으면(Program Files 따위) 사용자 폴더에 둔다.

use crate::update::Saved as Update;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize, Deserialize)]
pub struct Saved {
    pub path: String,
    pub on: bool,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    pub zoom: f64,
    pub size: Option<(f64, f64)>,
    pub maximized: bool,
    pub dicts: Vec<Saved>,
    /// 하루에 한 번 새 버전을 확인하는가, 마지막으로 확인한 날, 그때 알아낸 새 버전.
    pub update_daily: bool,
    pub update_checked: String,
    pub update_noticed: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { theme: "system".into(), zoom: 1.0, size: None, maximized: false, dicts: Vec::new(), update_daily: true, update_checked: String::new(), update_noticed: String::new() }
    }
}

impl Settings {
    pub fn load(data: &Path) -> Settings {
        let p = data.join("settings.json");
        let Ok(text) = fs::read_to_string(&p) else { return Settings::default() };
        match serde_json::from_str::<Settings>(&text) {
            Ok(mut s) => {
                s.zoom = zoom(s.zoom);
                s.size = s.size.filter(|z| (200.0..10_000.0).contains(&z.0) && (200.0..10_000.0).contains(&z.1));
                s
            }
            Err(_) => {
                // 읽지 못하는 설정은 덮어쓰지 않고 남겨 둔다.
                let _ = fs::rename(&p, data.join("settings.bad.json"));
                Settings::default()
            }
        }
    }

    pub fn update(&self) -> Update {
        Update { daily: self.update_daily, checked: self.update_checked.clone(), noticed: self.update_noticed.clone() }
    }

    pub fn set_update(&mut self, u: Update) {
        (self.update_daily, self.update_checked, self.update_noticed) = (u.daily, u.checked, u.noticed);
    }

    pub fn save(&self, data: &Path) {
        if let Ok(text) = serde_json::to_string_pretty(self) {
            write(data, "settings", &text);
        }
    }
}

/// 새 파일에 다 쓴 뒤 바꾼다. 쓰다가 꺼져도 먼저 것이 남는다.
pub fn write(data: &Path, name: &str, text: &str) {
    let tmp = data.join(format!("{name}.tmp"));
    let done = fs::File::create(&tmp).and_then(|mut f| f.write_all(text.as_bytes()).and_then(|_| f.sync_all()));
    if done.is_ok() {
        // 백신이나 백업 프로그램이 잠깐 잡고 있을 때가 있다.
        let to = data.join(format!("{name}.json"));
        for wait in [20, 60, 150, 0] {
            if fs::rename(&tmp, &to).is_ok() || wait == 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(wait));
        }
    }
}

pub fn zoom(z: f64) -> f64 {
    if z.is_finite() { z.clamp(0.5, 3.0) } else { 1.0 }
}

fn home() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)).unwrap_or_default()
}

/// 자료 폴더와, 시험으로 띄웠는지.
pub fn data_dir() -> (PathBuf, bool) {
    if let Some(p) = std::env::var_os("WINDIC_DATA") {
        let _ = fs::create_dir_all(&p);
        return (p.into(), true);
    }
    let near = home().join("data");
    let probe = near.join(".write");
    if fs::create_dir_all(&near).is_ok() && fs::write(&probe, "").is_ok() {
        let _ = fs::remove_file(probe);
        return (near, false);
    }
    let far = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("WinDic");
    let _ = fs::create_dir_all(&far);
    (far, false)
}

/// 실행 파일 폴더 안의 사전은 상대 경로로 적어 드라이브 글자가 바뀌어도 찾는다.
pub fn relative(p: &Path) -> String {
    p.strip_prefix(home()).unwrap_or(p).to_string_lossy().into_owned()
}

pub fn absolute(p: &str) -> PathBuf {
    home().join(p)
}
