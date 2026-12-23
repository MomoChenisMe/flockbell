//! The island's window: see-through, above the menu bar, and never the one with the keyboard.
//!
//! What a page cannot do for itself:
//!   - measure the notch and lie over it, on every desktop and beside full-screen apps. A screen without one gets the same
//!     island at its top edge, drawn only while there is something to say;
//!   - see that another app has an island there, and stay away until it is gone;
//!   - know where the pointer is: a window without the keyboard gets no mouse moves. Off the island clicks go through to
//!     what is under it; on it, the window takes them.
use std::sync::Mutex;
use std::time::Duration;

use core_foundation::base::{CFType, TCFType};
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::number::CFNumber;
use core_foundation::string::{CFString, CFStringRef};
use core_graphics::geometry::CGRect;
use core_graphics::window as cg;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSEvent, NSRunningApplication, NSScreen, NSWindow, NSWindowCollectionBehavior};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

pub const LABEL: &str = "island";
/// Room for the open island; the rest is see-through.
const WIN: (f64, f64) = (620.0, 600.0);
/// How far the closed island reaches beside the notch, for telling that the pointer is on it.
const EAR: f64 = 50.0;
/// The notch drawn on a screen that has none, as wide as a MacBook's.
const DRAWN: f64 = 185.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Notch {
    w: f64,
    h: f64,
    /// The screen has one; otherwise the island draws it.
    real: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Spot {
    notch: Notch,
    /// The window's left and top edge in the screen's points, y upwards.
    left: f64,
    top: f64,
}

pub struct Island {
    /// What the page last said it draws: open, width, height.
    drawn: Mutex<(bool, f64, f64)>,
    /// None while another app's island is there.
    spot: Mutex<Option<Spot>>,
    taken: Mutex<Option<String>>,
}

impl Island {
    pub fn new() -> Self {
        Island { drawn: Mutex::new((false, 0.0, 0.0)), spot: Mutex::new(None), taken: Mutex::new(None) }
    }
    pub fn drawn(&self, open: bool, w: f64, h: f64) {
        *self.drawn.lock().unwrap() = (open, w, h);
    }
    pub fn notch(&self) -> Option<Notch> {
        self.spot.lock().unwrap().as_ref().map(|s| s.notch)
    }
    /// The app whose island is there instead of this one.
    pub fn taken(&self) -> Option<String> {
        self.taken.lock().unwrap().clone()
    }
}

/// A window on the screen, in points from the main screen's top left corner.
struct Other {
    pid: i64,
    app: String,
    layer: i64,
    alpha: f64,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

/// Whether that window is something another app put over the notch: above the menu bar, from the top edge, around the
/// middle of the notch, and not a sheet over the whole screen.
fn covers(o: &Other, me: i64, middle: f64, notch: f64, top: f64) -> bool {
    o.pid != me
        && (25..1000).contains(&o.layer)
        && o.alpha > 0.0
        && (o.y - top).abs() <= 4.0
        && (o.x + o.w / 2.0 - middle).abs() <= 40.0
        && o.w >= notch * 0.8
        && o.w <= 1000.0
        && o.h <= 900.0
}

/// Part of macOS. Asked by its identifier: the names of its apps are translated.
fn system(pid: i64) -> bool {
    NSRunningApplication::runningApplicationWithProcessIdentifier(pid as i32)
        .is_none_or(|a| a.bundleIdentifier().is_some_and(|id| id.to_string().starts_with("com.apple.")))
}

fn others() -> Vec<Other> {
    let Some(list) = cg::copy_window_info(cg::kCGWindowListOptionOnScreenOnly, cg::kCGNullWindowID) else { return vec![] };
    let read = |d: &CFDictionary<CFString, CFType>, key: CFStringRef| d.find(unsafe { CFString::wrap_under_get_rule(key) }).map(|v| v.clone());
    list.iter()
        .filter_map(|item| {
            let d: CFDictionary<CFString, CFType> = unsafe { CFDictionary::wrap_under_get_rule(*item as CFDictionaryRef) };
            let number = |key| read(&d, key).and_then(|v| v.downcast::<CFNumber>()).and_then(|n| n.to_f64());
            unsafe {
                let bounds = read(&d, cg::kCGWindowBounds)?.downcast::<CFDictionary>()?;
                let r = CGRect::from_dict_representation(&bounds)?;
                Some(Other {
                    pid: number(cg::kCGWindowOwnerPID)? as i64,
                    app: read(&d, cg::kCGWindowOwnerName).and_then(|v| v.downcast::<CFString>()).map(|s| s.to_string()).unwrap_or_default(),
                    layer: number(cg::kCGWindowLayer)? as i64,
                    alpha: number(cg::kCGWindowAlpha).unwrap_or(1.0),
                    x: r.origin.x,
                    y: r.origin.y,
                    w: r.size.width,
                    h: r.size.height,
                })
            }
        })
        .collect()
}

/// Puts the window over the notch, or away while another island is there. On the main thread.
fn settle(handle: &AppHandle) {
    let (Some(window), Some(mtm)) = (handle.get_webview_window(LABEL), MainThreadMarker::new()) else { return };
    let Ok(ns) = window.ns_window() else { return };
    let ns: &NSWindow = unsafe { &*(ns as *const NSWindow) };
    let state = handle.state::<Island>();
    let screens = NSScreen::screens(mtm);
    let Some(main) = screens.iter().next() else { return };
    let height = main.frame().size.height; // the two coordinate systems meet at the main screen's top

    let on = screens.iter().find(|s| s.safeAreaInsets().top > 0.0);
    let real = on.is_some();
    let screen = on.unwrap_or(main);
    let frame = screen.frame();
    let top = frame.origin.y + frame.size.height;
    let notch = if real {
        let (left, right) = (screen.auxiliaryTopLeftArea(), screen.auxiliaryTopRightArea());
        Notch { w: frame.size.width - left.size.width - right.size.width, h: screen.safeAreaInsets().top, real }
    } else {
        let seen = screen.visibleFrame();
        Notch { w: DRAWN, h: (top - seen.origin.y - seen.size.height).clamp(24.0, 40.0), real } // as high as the menu bar
    };
    let middle = frame.origin.x + frame.size.width / 2.0;

    let me = std::process::id() as i64;
    let taken = others().into_iter().find(|o| covers(o, me, middle, notch.w, height - top) && !system(o.pid)).map(|o| o.app);
    let spot = taken.is_none().then(|| Spot { notch, left: middle - WIN.0 / 2.0, top });
    match &spot {
        Some(spot) => {
            ns.setLevel(25); // NSStatusWindowLevel; the menu bar is 24
            ns.setCollectionBehavior(
                NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::Stationary | NSWindowCollectionBehavior::IgnoresCycle | NSWindowCollectionBehavior::FullScreenAuxiliary,
            );
            ns.setHasShadow(false);
            ns.setFrame_display(NSRect::new(NSPoint::new(spot.left, spot.top - WIN.1), NSSize::new(WIN.0, WIN.1)), true);
            ns.orderFrontRegardless(); // shown without taking the keyboard
        }
        None => ns.orderOut(None),
    }
    let before = std::mem::replace(&mut *state.spot.lock().unwrap(), spot);
    *state.taken.lock().unwrap() = taken;
    if let Some(notch) = state.notch().filter(|n| before.as_ref().map(|b| b.notch) != Some(*n)) {
        let _ = handle.emit_to(LABEL, "notch", notch);
    }
    if before.is_some() != state.notch().is_some() {
        crate::tray::refresh(handle);
    }
}

/// Looks again where the island belongs.
fn place(handle: &AppHandle) {
    let again = handle.clone();
    let _ = handle.run_on_main_thread(move || settle(&again));
}

pub fn open(app: &tauri::App) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html".into()))
        .title("flockbell")
        .inner_size(WIN.0, WIN.1)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .accept_first_mouse(true)
        .build()?;
    window.set_ignore_cursor_events(true)?;
    place(app.handle());

    let handle = app.handle().clone();
    std::thread::spawn(move || {
        let (mut inside, mut last, mut tick) = (false, (f64::MIN, f64::MIN), 0u32);
        loop {
            std::thread::sleep(Duration::from_millis(40));
            tick = tick.wrapping_add(1);
            if tick % 75 == 0 {
                place(&handle); // every 3 s: a screen came or went, the lid closed, another island came or went
            }
            let state = handle.state::<Island>();
            let Some(spot) = state.spot.lock().unwrap().clone() else {
                if std::mem::take(&mut inside) {
                    let _ = window.set_ignore_cursor_events(true);
                    let _ = handle.emit_to(LABEL, "hover", false);
                }
                continue;
            };
            let p = NSEvent::mouseLocation();
            let (x, y) = (p.x - spot.left, spot.top - p.y);
            let (open, w, h) = *state.drawn.lock().unwrap();
            // closed: the notch and its ears; one that is only drawn takes no more than what is drawn, a menu may be there
            let (w, h) = if open || !spot.notch.real { (w, h) } else { (spot.notch.w + 2.0 * EAR, spot.notch.h) };
            let slack = if inside { 8.0 } else { 0.0 }; // leaving takes a little more than coming
            let now = w > 0.0 && (x - WIN.0 / 2.0).abs() <= w / 2.0 + slack && y >= -4.0 && y <= h + slack;
            if now != inside {
                inside = now;
                let _ = window.set_ignore_cursor_events(!now);
                let _ = handle.emit_to(LABEL, "hover", now);
            }
            if now && (x, y) != last {
                last = (x, y);
                let _ = handle.emit_to(LABEL, "pointer", (x, y));
            }
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn other(app: &str, layer: i64, x: f64, y: f64, w: f64, h: f64) -> Other {
        Other { pid: 7, app: app.into(), layer, alpha: 1.0, x, y, w, h }
    }

    #[test]
    fn another_island_is_told_from_everything_else_up_there() {
        // a notch of 179 points around 735 on a screen of 1470
        let over = |o: &Other| covers(o, 1, 735.0, 179.0, 0.0);
        assert!(over(&other("Other island", 25, 435.0, 0.0, 600.0, 560.0)));
        assert!(over(&other("Small island", 27, 640.0, 0.0, 190.0, 34.0)));
        assert!(!over(&other("Window Server", 24, 0.0, 0.0, 1470.0, 33.0)));
        assert!(!over(&other("Menu bar icon", 25, 1200.0, 0.0, 160.0, 33.0)));
        assert!(!over(&other("Screen dimmer", 100, 0.0, 0.0, 1470.0, 956.0)));
        assert!(!over(&other("Editor", 0, 435.0, 0.0, 600.0, 560.0)));
        assert!(!over(&other("Floating note", 25, 435.0, 200.0, 600.0, 300.0)));
        assert!(!covers(&other("Itself", 25, 435.0, 0.0, 600.0, 560.0), 7, 735.0, 179.0, 0.0));
    }
}
