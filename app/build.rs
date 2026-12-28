/// 여기 적은 명령은 `capabilities/default.json` 이 허락한 프로그램 화면에서만 부를 수 있다.
/// 사전 내용은 다른 주소(dict.localhost)라 부르지 못한다.
const COMMANDS: &[&str] = &["start", "dicts", "search", "lookup", "pick", "add", "arrange", "set_theme", "set_zoom", "open_url", "kept", "star", "visit", "forget", "about", "set_daily", "check_update", "update_now"];

fn main() {
    let app = tauri_build::AppManifest::new().commands(COMMANDS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(app)).expect("tauri build");
}
