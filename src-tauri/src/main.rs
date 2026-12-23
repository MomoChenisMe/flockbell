//! flockbell: the agents of herdr-core (hc) in the MacBook's notch.
//!
//! One thread listens to herdr-core and keeps the model (model.rs); a second says what is news, a moment later, when
//! what was reported has settled. The page (../ui) draws what it is given and says what was clicked.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[cfg(not(target_os = "macos"))]
compile_error!("flockbell is for macOS: it lives in the MacBook's notch");

mod hc;
mod island;
mod model;
mod settings;
mod tray;
mod words;

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use objc2_app_kit::NSSound;
use objc2_foundation::NSString;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager};

use model::{Model, Need, State, View, DOC, SEEN};
use settings::Settings;

pub struct App {
    pub model: Mutex<Model>,
    pub view: Mutex<View>,
    pub settings: Mutex<Settings>,
    file: PathBuf,
    /// herdr-core's version while there is a line to it.
    pub version: Mutex<Option<String>>,
    dirty: AtomicBool,
    /// The next look for news only takes note: what was found at the start is not news.
    quiet: AtomicBool,
    heard: Mutex<Option<Instant>>,
}

impl App {
    pub fn change(&self, with: impl FnOnce(&mut Settings)) {
        let mut s = self.settings.lock().unwrap();
        let before = s.clone();
        with(&mut s);
        if *s != before {
            settings::save(&self.file, &s);
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Works out what to show, and tells the page and the menu when that is something else than before.
pub fn changed(handle: &AppHandle, quiet: bool) {
    let app = handle.state::<App>();
    if quiet {
        app.quiet.store(true, Ordering::Relaxed);
    }
    let view = app.model.lock().unwrap().view(now_ms());
    let before = std::mem::replace(&mut *app.view.lock().unwrap(), view.clone());
    app.dirty.store(true, Ordering::Relaxed);
    if before == view {
        return;
    }
    let _ = handle.emit_to(island::LABEL, "view", &view);
    let waiting = |v: &View| v.rows.iter().filter(|r| matches!(r.state, State::Ask | State::Fail)).count();
    if before.sources != view.sources || waiting(&before) != waiting(&view) {
        tray::refresh(handle);
    }
}

/// Listens for as long as herdr-core runs; when it stops, waits for it to come back and never starts it.
fn listen(handle: &AppHandle) {
    let app = handle.state::<App>();
    loop {
        if let Err(why) = follow(handle) {
            if app.version.lock().unwrap().take().is_some() {
                eprintln!("flockbell: {why}");
                {
                    let mut m = app.model.lock().unwrap();
                    *m = Model::new(std::mem::take(&mut m.known), std::mem::take(&mut m.hidden));
                }
                changed(handle, true);
                tray::refresh(handle);
            }
        }
        std::thread::sleep(Duration::from_secs(2));
    }
}

fn follow(handle: &AppHandle) -> Result<(), String> {
    let app = handle.state::<App>();
    let line = hc::Line::open()?;
    let version = line.version.clone();
    let (found, mut line) = line.subscribe()?;
    begin(&app.model, &found["terminals"])?;
    *app.version.lock().unwrap() = Some(version);
    remember(&app);
    changed(handle, true);
    tray::refresh(handle);
    loop {
        let message = line.next()?;
        let params = &message["params"];
        let need = match message["method"].as_str() {
            Some("event") => app.model.lock().unwrap().apply(params),
            Some("missed") => Need::Terminals,
            _ => Need::Nothing,
        };
        match need {
            Need::Nothing => continue,
            Need::Draw => {}
            Need::Terminals => {
                let list = hc::ask("terminal.list", json!({}))?;
                app.model.lock().unwrap().snapshot(&list["terminals"]);
                remember(&app);
            }
            Need::Document(source) => {
                read(&app.model, &source)?;
                remember(&app);
            }
        }
        changed(handle, false);
    }
}

/// The terminals found at the start, and the document of every source known so far.
fn begin(model: &Mutex<Model>, terminals: &Value) -> Result<(), String> {
    let known = {
        let mut m = model.lock().unwrap();
        m.snapshot(terminals);
        m.known.clone()
    };
    known.iter().try_for_each(|source| read(model, source))
}

fn read(model: &Mutex<Model>, source: &str) -> Result<(), String> {
    let doc = hc::ask("doc.get", json!({"name": format!("{DOC}{source}")}))?;
    if !model.lock().unwrap().document(source, &doc["value"]) {
        eprintln!("flockbell: the document {DOC}{source} is not one this can read; see docs/integrate.md");
    }
    Ok(())
}

fn remember(app: &App) {
    let known = app.model.lock().unwrap().known.clone();
    app.change(|s| s.known = known);
}

/// News, once what was reported has settled: a status and its turn come as two events, and Herdr notes that the user
/// is looking right after an agent ends.
fn tell(handle: &AppHandle) {
    let app = handle.state::<App>();
    let mut tick = 0u32;
    loop {
        std::thread::sleep(Duration::from_millis(700));
        tick = tick.wrapping_add(1);
        if tick % 10 == 0 {
            changed(handle, false); // an item may have expired
        }
        if !app.dirty.swap(false, Ordering::Relaxed) {
            continue;
        }
        let view = app.view.lock().unwrap().clone();
        let news = app.model.lock().unwrap().notices(&view, app.quiet.swap(false, Ordering::Relaxed));
        if let Some(first) = news.iter().min_by_key(|n| n.state) {
            let _ = handle.emit_to(island::LABEL, "toast", &first.key);
            sound(handle, first.state);
        }
    }
}

/// macOS's own sounds, not more than one in a second and a half.
pub fn sound(handle: &AppHandle, state: State) {
    let app = handle.state::<App>();
    if !app.settings.lock().unwrap().sound {
        return;
    }
    let mut heard = app.heard.lock().unwrap();
    if heard.is_some_and(|h| h.elapsed() < Duration::from_millis(1500)) {
        return;
    }
    *heard = Some(Instant::now());
    let name = match state {
        State::Fail => "Basso",
        State::Done => "Glass",
        _ => "Ping",
    };
    let _ = handle.run_on_main_thread(move || {
        if let Some(s) = NSSound::soundNamed(&NSString::from_str(name)) {
            s.play();
        }
    });
}

fn herdr() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var("HOME").ok()?);
    [home.join(".local/bin/herdr-app"), "/Applications/Herdr.app/Contents/MacOS/Herdr".into()].into_iter().find(|p| p.exists())
}

/// The page is there: what it starts with.
#[tauri::command]
fn ready(handle: AppHandle) -> Value {
    let app = handle.state::<App>();
    let view = app.view.lock().unwrap().clone();
    json!({
        "notch": handle.state::<island::Island>().notch(),
        "view": view,
        "chinese": words::chinese(),
        "herdr": herdr().is_some(),
        "sound": app.settings.lock().unwrap().sound,
    })
}

#[tauri::command]
fn drawn(handle: AppHandle, open: bool, w: f64, h: f64) {
    handle.state::<island::Island>().drawn(open, w, h);
}

/// The button under the list: the same switch as the menu's.
#[tauri::command]
fn mute(handle: AppHandle) {
    tray::chosen(&handle, "sound");
}

/// The list was looked at (of one source, or all of it): what is done has been seen, here and in every other app that reads the label.
#[tauri::command]
async fn look(handle: AppHandle, source: Option<String>) {
    let app = handle.state::<App>();
    let label = {
        let mut view = app.view.lock().unwrap().clone();
        view.rows.retain(|r| source.as_ref().is_none_or(|s| r.source == *s));
        app.model.lock().unwrap().look(&view)
    };
    changed(&handle, false);
    for (terminal, turn) in label {
        if let Err(e) = hc::ask("terminal.label", json!({"terminal": terminal, "labels": {SEEN: turn.to_string()}})) {
            eprintln!("flockbell: {terminal} was not marked as seen: {e}");
        }
    }
}

/// A click on a row, or on one of its buttons.
#[tauri::command]
async fn act(handle: AppHandle, key: String, button: Option<usize>) -> Result<(), String> {
    let row = handle.state::<App>().view.lock().unwrap().rows.iter().find(|r| r.key == key).cloned().ok_or("it is gone")?;
    let link = match button {
        Some(i) => {
            let act = row.acts.get(i).ok_or("the button is gone")?;
            if let (Some(text), Some(terminal)) = (&act.send, &row.address) {
                if !matches!(row.state, State::Done | State::Idle) {
                    return Err("the agent is not free".into());
                }
                return hc::send(terminal, text);
            }
            act.open.clone()
        }
        None => row.open.clone(),
    };
    match (link.filter(|l| model::is_link(l)), &row.address, herdr()) {
        (Some(link), _, _) => run(Command::new("/usr/bin/open").arg(link)),
        (None, Some(terminal), Some(herdr)) => {
            run(Command::new("/usr/bin/open").args(["-a", "Herdr"]))?;
            run(Command::new(herdr).args(["do", "agent.focus", "--terminal", terminal]))
        }
        _ => Err("nothing opens it".into()),
    }
}

fn run(command: &mut Command) -> Result<(), String> {
    let out = command.output().map_err(|e| e.to_string())?;
    out.status.success().then_some(()).ok_or_else(|| String::from_utf8_lossy(&out.stderr).trim().to_string())
}

/// `flockbell --print`: what it would show right now, as JSON. For an app's author, to see what arrives.
fn print(sources: impl Iterator<Item = String>) -> Result<String, String> {
    let model = Mutex::new(Model::new(sources.filter(|s| model::is_source(s)).collect(), Default::default()));
    begin(&model, &hc::ask("terminal.list", json!({}))?["terminals"])?;
    let view = model.lock().unwrap().view(now_ms());
    serde_json::to_string_pretty(&view).map_err(|e| e.to_string())
}

fn main() {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--print") {
        match print(args) {
            Ok(json) => return println!("{json}"),
            Err(why) => {
                eprintln!("flockbell: {why}");
                std::process::exit(1);
            }
        }
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_, _, _| {}))
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .invoke_handler(tauri::generate_handler![ready, drawn, mute, look, act])
        .setup(|app| {
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let file = app.path().app_config_dir()?.join("settings.json");
            let settings = settings::load(&file);
            let model = Model::new(settings.known.clone(), settings.hidden.clone());
            app.manage(App {
                model: Mutex::new(model),
                view: Mutex::new(View::default()),
                settings: Mutex::new(settings),
                file,
                version: Mutex::new(None),
                dirty: AtomicBool::new(false),
                quiet: AtomicBool::new(true),
                heard: Mutex::new(None),
            });
            app.manage(island::Island::new());
            tray::open(app)?;
            island::open(app)?;
            let (a, b) = (app.handle().clone(), app.handle().clone());
            std::thread::spawn(move || listen(&a));
            std::thread::spawn(move || tell(&b));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("flockbell did not start");
}
