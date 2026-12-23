//! The menu bar icon and its menu.
use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, Wry};
use tauri_plugin_autostart::ManagerExt;

use crate::island::{self, Island};
use crate::model::State;
use crate::words::words;
use crate::App;

pub const ID: &str = "flockbell";

fn menu(handle: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let (w, app) = (words(), handle.state::<App>());
    let settings = app.settings.lock().unwrap().clone();
    let line = match app.version.lock().unwrap().as_ref() {
        Some(version) => format!("{} {version}", w.on),
        None => w.off.into(),
    };
    let check = |id: &str, text: &str, on: bool| CheckMenuItem::with_id(handle, id, text, true, on, None::<&str>);
    let mut sources: Vec<Box<dyn IsMenuItem<Wry>>> = vec![];
    for s in &app.view.lock().unwrap().sources {
        sources.push(Box::new(check(&format!("source:{}", s.id), &s.name, !s.hidden)?));
    }
    if sources.is_empty() {
        sources.push(Box::new(MenuItem::new(handle, w.nobody, false, None::<&str>)?));
    }
    let sources = Submenu::with_items(handle, w.sources, true, &sources.iter().map(|s| s.as_ref()).collect::<Vec<_>>())?;

    let menu = Menu::new(handle)?;
    menu.append(&MenuItem::new(handle, line, false, None::<&str>)?)?;
    if let Some(other) = handle.state::<Island>().taken() {
        menu.append(&MenuItem::new(handle, w.taken.replace("{}", &other), false, None::<&str>)?)?;
    }
    menu.append_items(&[
        &PredefinedMenuItem::separator(handle)?,
        &sources,
        &check("sound", w.sound, settings.sound)?,
        &check("login", w.login, handle.autolaunch().is_enabled().unwrap_or(false))?,
        &PredefinedMenuItem::separator(handle)?,
        &MenuItem::with_id(handle, "quit", w.quit, true, None::<&str>)?,
    ])?;
    Ok(menu)
}

/// The menu and the number beside the icon, after something they say has changed.
pub fn refresh(handle: &AppHandle) {
    let handle = handle.clone();
    let _ = handle.clone().run_on_main_thread(move || {
        let Some(tray) = handle.tray_by_id(ID) else { return };
        match menu(&handle) {
            Ok(m) => drop(tray.set_menu(Some(m))),
            Err(e) => eprintln!("flockbell: the menu was not made: {e}"),
        }
        // the island says it; while another app's is there, this is all there is to see
        let waiting = handle.state::<App>().view.lock().unwrap().rows.iter().filter(|r| matches!(r.state, State::Ask | State::Fail)).count();
        let shown = waiting > 0 && handle.state::<Island>().notch().is_none();
        let _ = tray.set_title(shown.then(|| waiting.to_string()));
    });
}

pub fn chosen(handle: &AppHandle, id: &str) {
    let app = handle.state::<App>();
    match id.split_once(':') {
        Some(("source", id)) => {
            app.change(|s| {
                if !s.hidden.remove(id) {
                    s.hidden.insert(id.into());
                }
            });
            app.model.lock().unwrap().hidden = app.settings.lock().unwrap().hidden.clone();
            crate::changed(handle, true);
        }
        _ => match id {
            "sound" => {
                app.change(|s| s.sound = !s.sound);
                let _ = handle.emit_to(island::LABEL, "sound", app.settings.lock().unwrap().sound);
                crate::sound(handle, State::Ask); // to hear what it is; silent when it was turned off
            }
            "login" => {
                let auto = handle.autolaunch();
                let done = if auto.is_enabled().unwrap_or(false) { auto.disable() } else { auto.enable() };
                if let Err(e) = done {
                    eprintln!("flockbell: opening at login was not changed: {e}");
                }
            }
            "quit" => return handle.exit(0),
            _ => {}
        },
    }
    refresh(handle);
}

pub fn open(app: &tauri::App) -> tauri::Result<()> {
    TrayIconBuilder::with_id(ID)
        .icon_templated(tauri::include_image!("icons/tray.png"))
        .tooltip("flockbell")
        .menu(&menu(app.handle())?)
        .on_menu_event(|handle, event| chosen(handle, event.id().as_ref()))
        .build(app)?;
    Ok(())
}
