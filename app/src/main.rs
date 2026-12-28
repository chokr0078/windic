#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod library;
mod page;
mod settings;
mod update;
mod words;

use library::Library;
use settings::Settings;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use words::Words;
use tauri::{Emitter, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

const KIT: update::App = update::App { text: include_str!("../../release/app.txt"), key: include_str!("../../release/key.pub"), version: env!("CARGO_PKG_VERSION") };

struct App {
    data: PathBuf,
    /// 시험으로 띄웠으면 브라우저를 열지 않고 주소만 적는다.
    test: bool,
    lib: Arc<Library>,
    settings: Mutex<Settings>,
    words: Mutex<Words>,
    /// 실행할 때 함께 받은 낱말. 화면이 준비되면 가져간다.
    word: Mutex<Option<String>>,
    /// 알아낸 새 버전.
    news: Mutex<Option<update::Release>>,
}

impl App {
    fn save(&self) {
        let mut s = self.settings.lock().unwrap();
        s.dicts = self.lib.saved();
        s.save(&self.data);
    }
}

#[derive(serde::Serialize)]
struct Start {
    theme: String,
    zoom: f64,
    word: Option<String>,
    dicts: Vec<library::Info>,
}

#[tauri::command]
fn start(app: State<App>) -> Start {
    let s = app.settings.lock().unwrap();
    Start { theme: s.theme.clone(), zoom: s.zoom, word: app.word.lock().unwrap().take(), dicts: app.lib.infos() }
}

#[tauri::command]
fn dicts(app: State<App>) -> Vec<library::Info> {
    app.lib.infos()
}

#[tauri::command(async)]
fn search(app: State<App>, q: String) -> library::Found {
    app.lib.search(&q)
}

#[tauri::command(async)]
fn lookup(app: State<App>, word: String) -> Vec<library::Hit> {
    app.lib.lookup(&word)
}

/// 즐겨찾기와 기록. 고치는 명령도 고친 뒤의 목록을 돌려준다.
#[tauri::command]
fn kept(app: State<App>) -> Words {
    app.words.lock().unwrap().clone()
}

#[tauri::command(async)]
fn star(app: State<App>, word: String, on: bool) -> Words {
    let mut w = app.words.lock().unwrap();
    w.star(&app.data, word, on);
    w.clone()
}

#[tauri::command(async)]
fn visit(app: State<App>, word: String) -> Words {
    let mut w = app.words.lock().unwrap();
    w.visit(&app.data, word);
    w.clone()
}

#[tauri::command(async)]
fn forget(app: State<App>, word: Option<String>) -> Words {
    let mut w = app.words.lock().unwrap();
    w.forget(&app.data, word);
    w.clone()
}

/// 파일이나 폴더를 고르는 창을 띄운다.
#[tauri::command(async)]
fn pick(window: WebviewWindow, app: State<App>, folder: bool) {
    let d = rfd::FileDialog::new().set_parent(&window);
    let got = if folder { d.pick_folder().map(|p| vec![p]) } else { d.add_filter("MDict (*.mdx)", &["mdx"]).pick_files() };
    if let Some(paths) = got {
        add_paths(&window, &app, &paths);
    }
}

#[tauri::command(async)]
fn add(window: WebviewWindow, app: State<App>, paths: Vec<PathBuf>) {
    add_paths(&window, &app, &paths);
}

fn add_paths(window: &WebviewWindow, app: &App, paths: &[PathBuf]) {
    app.lib.add(paths.iter().flat_map(|p| library::find_mdx(p)).map(|p| (p, true)).collect());
    app.save();
    load(window, app);
}

/// 아직 열지 않은 사전을 뒤에서 연다. 하나 열릴 때마다 화면에 알린다.
fn load(window: &WebviewWindow, app: &App) {
    let _ = window.emit("dicts", ());
    let w = window.clone();
    app.lib.clone().load(app.data.join("index"), move || {
        let _ = w.emit("dicts", ());
    });
}

/// 차례·켜고 끄기·빼기를 한꺼번에 받는다. 목록에 없는 사전은 빠진다(파일은 그대로).
#[tauri::command]
fn arrange(app: State<App>, list: Vec<(String, bool)>, gone: Option<String>) {
    app.lib.arrange(&list, gone.as_deref());
    app.save();
}

#[tauri::command]
fn set_theme(window: WebviewWindow, app: State<App>, theme: String) {
    let _ = window.set_theme(window_theme(&theme));
    app.settings.lock().unwrap().theme = theme;
    app.save();
}

fn window_theme(t: &str) -> Option<tauri::Theme> {
    match t {
        "dark" => Some(tauri::Theme::Dark),
        "light" => Some(tauri::Theme::Light),
        _ => None,
    }
}

#[tauri::command]
fn set_zoom(window: WebviewWindow, app: State<App>, zoom: f64) {
    let zoom = settings::zoom(zoom);
    let _ = window.set_zoom(zoom);
    app.settings.lock().unwrap().zoom = zoom;
    app.save();
}

/// 인터넷 주소는 늘 쓰는 브라우저로 연다.
#[tauri::command]
fn open_url(app: State<App>, url: String) {
    if !(url.starts_with("https://") || url.starts_with("http://")) || url.contains(['"', '\0', '\n']) {
        return;
    }
    if app.test {
        let _ = std::fs::write(app.data.join("opened.txt"), url);
        return;
    }
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (verb, url) = (wide("open"), wide(&url));
        ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), url.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL);
    }
}

#[derive(serde::Serialize)]
struct About {
    version: &'static str,
    date: &'static str,
    license: &'static str,
    daily: bool,
    checked: String,
    /// 받지 않은 새 버전. 바로 받을 수 있으면 날짜도 있다.
    waiting: Option<String>,
    found: Option<(String, String)>,
}

#[tauri::command]
fn about(app: State<App>) -> About {
    let u = app.settings.lock().unwrap().update();
    About {
        version: KIT.version,
        date: KIT.get("date"),
        license: include_str!("../../LICENSE"),
        waiting: u.waiting(&KIT).map(str::to_string),
        daily: u.daily,
        checked: u.checked,
        found: app.news.lock().unwrap().as_ref().map(|r| (r.version.clone(), r.date.clone())),
    }
}

#[tauri::command]
fn set_daily(app: State<App>, on: bool) {
    app.settings.lock().unwrap().update_daily = on;
    app.save();
}

/// 새 버전을 알아보고 적어 둔다. 받지는 않는다.
fn look(app: &App) -> Result<(), update::Fail> {
    let r = KIT.check()?;
    {
        let mut s = app.settings.lock().unwrap();
        let mut u = s.update();
        u.learn(&r);
        s.set_update(u);
    }
    *app.news.lock().unwrap() = r;
    app.save();
    Ok(())
}

/// 화면이 제 말로 알릴 수 있게 종류와 덧붙일 글로 넘긴다.
fn why(f: update::Fail) -> (&'static str, String) {
    match f {
        update::Fail::Net(n) => ("net", n.to_string()),
        update::Fail::Fake => ("fake", String::new()),
        update::Fail::Write(e) => ("write", e),
    }
}

#[tauri::command(async)]
fn check_update(app: State<App>) -> Result<(), (&'static str, String)> {
    look(&app).map_err(why)
}

/// 받아서 바꾸고 새 프로그램을 켠 뒤 창을 닫는다.
#[tauri::command(async)]
fn update_now(window: WebviewWindow, app: State<App>) -> Result<(), (&'static str, String)> {
    let Some(r) = app.news.lock().unwrap().clone() else { return Ok(()) };
    KIT.download(&r).and_then(|f| update::replace(&f)).map_err(why)?;
    update::restart(&[]).map_err(|_| ("reopen", String::new()))?;
    let _ = window.close();
    Ok(())
}

/// 첫 토막은 tauri 가 기본으로 주는 것이다(인자를 주면 기본이 빠진다).
/// `MAP *` 는 웹뷰가 어떤 이름도 인터넷에서 찾지 못하게 한다. 사전 내용의 CSP 가 놓치는 것까지 막는다.
/// 화면을 그래픽카드 대신 CPU 로 합치면 메모리를 200MB 넘게 덜 쓰고, 글을 내려 보는 데는 차이가 없다.
const WEBVIEW: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --disable-gpu-compositing --host-resolver-rules=\"MAP * ~NOTFOUND\"";

/// 화상통화용 연결은 CSP 도 위의 규칙도 거치지 않아, 모든 틀에서 스크립트가 돌기 전에 기능을 없앤다.
const NO_RTC: &str = "for (const k of ['RTCPeerConnection', 'webkitRTCPeerConnection']) { delete window[k]; Object.defineProperty(window, k, { value: undefined }); }";

/// 실행 인자 — 사전 파일이면 넣고, 아니면 찾을 낱말이다.
fn arguments(args: &[String]) -> (Vec<PathBuf>, Option<String>) {
    let (files, words): (Vec<_>, Vec<_>) = args.iter().partition(|a| Path::new(a).extension().is_some_and(|e| e.eq_ignore_ascii_case("mdx")) && Path::new(a).is_file());
    let word = words.into_iter().cloned().collect::<Vec<_>>().join(" ");
    (files.into_iter().map(PathBuf::from).collect(), Some(word.trim().to_string()).filter(|w| !w.is_empty()))
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    update::after(&mut args);
    KIT.clean();
    let (data, test) = settings::data_dir();
    let settings = Settings::load(&data);
    let lib = Arc::new(Library::default());
    lib.add(settings.dicts.iter().map(|d| (settings::absolute(&d.path), d.on)).collect());
    let (files, word) = arguments(&args);

    let mut b = tauri::Builder::default();
    if !test {
        // 이미 떠 있으면 받은 것만 넘기고 끝난다.
        b = b.plugin(tauri_plugin_single_instance::init(|h, argv, _| {
            let Some(w) = h.get_webview_window("main") else { return };
            let _ = w.unminimize();
            let _ = w.set_focus();
            let (files, word) = arguments(argv.get(1..).unwrap_or(&[]));
            if !files.is_empty() {
                add_paths(&w, &h.state::<App>(), &files);
            }
            if let Some(word) = word {
                let _ = w.emit("word", word);
            }
        }));
    }
    let pages = lib.clone();
    b.manage(App { data: data.clone(), test, lib, settings: Mutex::new(settings.clone()), words: Mutex::new(Words::load(&data)), word: Mutex::new(word), news: Mutex::new(None) })
        .register_asynchronous_uri_scheme_protocol("dict", move |_, req, res| {
            let lib = pages.clone();
            tauri::async_runtime::spawn_blocking(move || res.respond(page::serve(&lib, req.uri())));
        })
        .invoke_handler(tauri::generate_handler![start, dicts, search, lookup, pick, add, arrange, set_theme, set_zoom, open_url, kept, star, visit, forget, about, set_daily, check_update, update_now])
        .setup(move |h| {
            let mut w = WebviewWindowBuilder::new(h, "main", WebviewUrl::App("index.html".into()))
                .title("윈딕")
                .data_directory(data.join("webview"))
                .min_inner_size(360.0, 320.0)
                .theme(window_theme(&settings.theme))
                .additional_browser_args(WEBVIEW)
                .initialization_script_for_all_frames(NO_RTC)
                .visible(false);
            w = match settings.size {
                Some((x, y)) => w.inner_size(x, y),
                None => w.inner_size(1080.0, 760.0),
            };
            let w = w.maximized(settings.maximized).build()?;
            let _ = w.set_zoom(settings.zoom);
            let app = h.state::<App>();
            if files.is_empty() { load(&w, &app) } else { add_paths(&w, &app, &files) }
            if settings.update().due(test) {
                let w = w.clone();
                std::thread::spawn(move || {
                    if look(&w.state::<App>()).is_ok() {
                        let _ = w.emit("news", ());
                    }
                });
            }
            let v = w.clone();
            w.on_window_event(move |e| {
                if let WindowEvent::CloseRequested { .. } = e {
                    let app = v.state::<App>();
                    {
                        let mut s = app.settings.lock().unwrap();
                        s.maximized = v.is_maximized().unwrap_or(false);
                        if !s.maximized && !v.is_minimized().unwrap_or(false) {
                            if let (Ok(z), Ok(f)) = (v.inner_size(), v.scale_factor()) {
                                s.size = Some((z.width as f64 / f, z.height as f64 / f));
                            }
                        }
                    }
                    app.save();
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("창을 띄우지 못했습니다");
}
