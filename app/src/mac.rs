//! Только для Mac: строка меню наверху экрана и размер окна.

use crate::{name, t};
use objc2_app_kit::NSWindow;
use objc2_foundation::{NSRect, NSSize, NSString};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::menu::{AboutMetadata, Menu, PredefinedMenuItem as Item, Submenu};
use tauri::{AppHandle, LogicalPosition, LogicalSize, WebviewWindow, WindowEvent};

/// Меню на языке программы. Без пунктов «Правки» на Mac не работали бы ⌘C и ⌘V.
pub fn menu(app: &AppHandle) -> tauri::Result<()> {
    let name = name(app);
    let about = AboutMetadata { name: Some(name.clone()), version: Some(app.package_info().version.to_string()), ..Default::default() };
    let line = || Item::separator(app);
    let main = Submenu::with_items(app, &name, true, &[
        &Item::about(app, Some(t("О программе", "About")), Some(about))?,
        &line()?,
        &Item::hide(app, Some(t("Скрыть", "Hide")))?,
        &Item::hide_others(app, Some(t("Скрыть остальные", "Hide Others")))?,
        &line()?,
        &Item::quit(app, Some(t("Завершить", "Quit")))?,
    ])?;
    let edit = Submenu::with_items(app, t("Правка", "Edit"), true, &[
        &Item::undo(app, Some(t("Отменить", "Undo")))?,
        &Item::redo(app, Some(t("Повторить", "Redo")))?,
        &line()?,
        &Item::cut(app, Some(t("Вырезать", "Cut")))?,
        &Item::copy(app, Some(t("Скопировать", "Copy")))?,
        &Item::paste(app, Some(t("Вставить", "Paste")))?,
        &Item::select_all(app, Some(t("Выбрать все", "Select All")))?,
    ])?;
    let window = Submenu::with_items(app, t("Окно", "Window"), true, &[
        &Item::minimize(app, Some(t("Свернуть", "Minimize")))?,
        &Item::fullscreen(app, Some(t("На весь экран", "Full Screen")))?,
        &line()?,
        &Item::close_window(app, Some(t("Закрыть", "Close")))?,
    ])?;
    app.set_menu(Menu::with_items(app, &[&main, &edit, &window])?)?;
    Ok(())
}

/// Меню и размер главного окна.
pub fn setup(app: &AppHandle, w: &WebviewWindow) -> tauri::Result<()> {
    menu(app)?;
    if !remember(w)? {
        fit(w)?;
    }
    Ok(())
}

/// На маленьком экране окно обычного размера не поместилось бы целиком.
fn fit(w: &WebviewWindow) -> tauri::Result<()> {
    let Some(m) = w.current_monitor()? else { return Ok(()) };
    // Место между строкой меню и Доком.
    let (k, free) = (m.scale_factor(), m.work_area());
    let (at, free): (LogicalPosition<f64>, LogicalSize<f64>) = (free.position.to_logical(k), free.size.to_logical(k));
    // Слишком большое окно система могла уже уменьшить сама, но оставить сдвинутым, поэтому место ставим всегда.
    let size = with_frame(w, |window, _| {
        let now = window.frame();
        let size = NSSize::new(now.size.width.min(free.width), now.size.height.min(free.height));
        window.setFrame_display(NSRect::new(now.origin, size), true);
        size
    })?;
    w.set_position(LogicalPosition::new(at.x + (free.width - size.width) / 2.0, at.y + (free.height - size.height) / 2.0))
}

/// Ставит окно туда, где оно было в прошлый раз, и дальше запоминает его место. false: окно открыто впервые.
/// Общий для Windows и Mac плагин после режима на весь экран запоминал размер экрана, и окно открывалось
/// не на своём месте. Здесь место хранит сама система. Вызывать только из главного потока.
pub fn remember(w: &WebviewWindow) -> tauri::Result<bool> {
    let put = |w: &WebviewWindow| with_frame(w, |window, name| window.setFrameUsingName_force(name, true));
    let found = put(w)?;
    let saved = w.clone();
    let was_full = Cell::new(false);
    let settling = Arc::new(AtomicBool::new(false));
    w.on_window_event(move |e| {
        if !matches!(e, WindowEvent::Resized(_) | WindowEvent::Moved(_)) {
            return;
        }
        if saved.is_fullscreen().unwrap_or(true) {
            was_full.set(true);
        } else if was_full.replace(false) {
            // Выход идёт с анимацией, и macOS 26 после него ставит окно не туда. Возвращаем его сами.
            settling.store(true, Ordering::Relaxed);
            let (w, settling) = (saved.clone(), settling.clone());
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(1200));
                let back = w.clone();
                let _ = w.run_on_main_thread(move || {
                    if !back.is_fullscreen().unwrap_or(true) {
                        let _ = put(&back);
                    }
                    settling.store(false, Ordering::Relaxed);
                });
            });
        } else if !settling.load(Ordering::Relaxed) {
            let _ = with_frame(&saved, |window, name| window.saveFrameUsingName(name));
        }
    });
    Ok(found)
}

fn with_frame<T>(w: &WebviewWindow, f: impl FnOnce(&NSWindow, &NSString) -> T) -> tauri::Result<T> {
    let window = w.ns_window()?.cast::<NSWindow>();
    // SAFETY: окно живо, пока жив w, а вызываем мы это только из главного потока
    let window = unsafe { &*window };
    Ok(f(window, &NSString::from_str(w.label())))
}
