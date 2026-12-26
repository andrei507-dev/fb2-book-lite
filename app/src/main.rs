#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assoc;
mod help;
#[cfg(target_os = "macos")]
mod mac;
mod sorter;

use fb2read::book::{self, Book, Pic};
use fb2read::shelf::{Entry, Shelf};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::http::Response;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_dialog::DialogExt;
#[cfg(not(target_os = "macos"))]
use tauri_plugin_window_state::StateFlags;

struct Reader {
    shelf: Mutex<Shelf>,
    /// Картинки открытой книги и её номер.
    pics: Mutex<(String, Vec<Pic>)>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Язык окон, которые открывает Rust. Главное окно переводит себя само: см. ui/en.js.
static ENGLISH: AtomicBool = AtomicBool::new(false);

fn t(ru: &'static str, en: &'static str) -> &'static str {
    if ENGLISH.load(Ordering::Relaxed) { en } else { ru }
}

#[tauri::command(async)]
fn set_lang(app: AppHandle, en: bool) {
    // Открытая справка осталась бы на прежнем языке.
    if ENGLISH.swap(en, Ordering::Relaxed) != en {
        #[cfg(target_os = "macos")]
        let _ = mac::menu(&app);
        help::close_help(app);
    }
}

/// Имя программы задано в одном месте: productName в tauri.conf.json.
fn name(app: &AppHandle) -> String {
    app.config().product_name.clone().unwrap_or_default()
}

/// Mac передаёт книгу событием, а не в командной строке, и при запуске оно приходит раньше, чем готово окно.
static WAITING: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Книга, с которой запустили программу. При запуске из Проводника путь полный, из консоли может быть коротким.
fn given(args: &[String], dir: &Path) -> Option<PathBuf> {
    args.get(1).map(|a| dir.join(a)).filter(|p| p.is_file())
}

#[tauri::command(async)]
fn start(app: AppHandle, r: State<Reader>) -> Value {
    let args: Vec<String> = std::env::args_os().map(|a| a.to_string_lossy().into_owned()).collect();
    let file = given(&args, &std::env::current_dir().unwrap_or_default()).or_else(|| lock(&WAITING).take());
    json!({ "name": name(&app), "settings": lock(&r.shelf).settings(), "file": file, "ask": assoc::wanted() })
}

#[derive(Serialize)]
struct Card {
    #[serde(flatten)]
    entry: Entry,
    /// Файла нет на прежнем месте.
    lost: bool,
}

#[tauri::command(async)]
fn shelf(r: State<Reader>) -> Vec<Card> {
    let l = lock(&r.shelf).list();
    l.into_iter().map(|entry| Card { lost: !entry.path.is_file(), entry }).collect()
}

#[derive(Serialize)]
struct Opened {
    book: Book,
    b: usize,
    o: usize,
}

/// `was`: книга с полки, файл которой пользователь нашёл на новом месте.
#[tauri::command(async)]
fn open_book(r: State<Reader>, path: PathBuf, was: Option<String>) -> Result<Opened, String> {
    let bytes = std::fs::read(&path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => "Файла нет на прежнем месте.".to_string(),
        _ => format!("Файл не читается: {e}"),
    })?;
    let o = book::open(&bytes)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut s = lock(&r.shelf);
    if let Some(was) = was {
        s.moved(&was, &path);
    }
    let e = s.opened(&o.book.id, &path, &o.book.title, &o.book.author, now);
    if let Some(c) = o.cover {
        s.save_cover(&o.book.id, &o.pics[c].data);
    }
    let _ = s.save();
    drop(s);
    *lock(&r.pics) = (o.book.id.clone(), o.pics);
    Ok(Opened { book: o.book, b: e.b, o: e.o })
}

#[tauri::command(async)]
fn pick_open(app: AppHandle, window: tauri::WebviewWindow) -> Option<PathBuf> {
    let f = app.dialog().file().set_parent(&window).add_filter(t("Книги fb2 и zip", "Books (fb2, zip)"), &["fb2", "zip"]).blocking_pick_file()?;
    f.into_path().ok()
}

/// Место приходит при каждом листании, на диск оно пишется реже: см. `main`.
#[tauri::command]
fn place(r: State<Reader>, id: String, b: usize, o: usize, pct: u8, chapter: String) {
    lock(&r.shelf).place(&id, b, o, pct, &chapter);
}

#[tauri::command(async)]
fn hide(r: State<Reader>, id: String) {
    lock(&r.shelf).hide(&id);
}

#[tauri::command(async)]
fn clear_shelf(r: State<Reader>) -> Vec<String> {
    lock(&r.shelf).clear()
}

#[tauri::command(async)]
fn restore_shelf(r: State<Reader>, ids: Vec<String>) {
    lock(&r.shelf).restore(&ids);
}

#[tauri::command]
fn save_settings(r: State<Reader>, settings: Value) {
    lock(&r.shelf).set(settings);
}

/// Адреса картинок: `pic/<книга>/<номер>` и `cover/<книга>`.
fn picture(app: &AppHandle, path: &str) -> Option<(&'static str, Vec<u8>)> {
    let r = app.try_state::<Reader>()?;
    let path = path.trim_start_matches('/').replace("%2F", "/");
    let mut p = path.split('/');
    match (p.next()?, p.next()?, p.next()) {
        ("cover", id, _) => lock(&r.shelf).cover(id).map(|d| (fb2read::file::mime(&d), d)),
        ("pic", id, Some(n)) => {
            let l = lock(&r.pics);
            let p = l.1.get(n.parse::<usize>().ok()?).filter(|_| l.0 == id)?;
            Some((p.mime, p.data.clone()))
        }
        _ => None,
    }
}

fn main() {
    let builder = tauri::Builder::default();
    // Размер, место и развёрнутость окна с прошлого раза. На Mac этим занимается mac::remember.
    #[cfg(not(target_os = "macos"))]
    let builder = builder.plugin(
        tauri_plugin_window_state::Builder::default()
            .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
            .build(),
    );
    let app = builder
        // Второй двойной щелчок открывает книгу в уже запущенном окне.
        .plugin(tauri_plugin_single_instance::init(|app, args, dir| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
            if let Some(f) = given(&args, Path::new(&dir)) {
                let _ = app.emit_to("main", "open-file", f);
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .register_uri_scheme_protocol("book", |ctx, req| match picture(ctx.app_handle(), req.uri().path()) {
            Some((mime, data)) => Response::builder().header("Content-Type", mime).body(data).unwrap(),
            None => Response::builder().status(404).body(vec![]).unwrap(),
        })
        .invoke_handler(tauri::generate_handler![
            start, set_lang, shelf, open_book, pick_open, place, hide, clear_shelf, restore_shelf, save_settings, assoc::associate, help::open_help, help::close_help,
            sorter::has_sorter, sorter::find_author
        ])
        .setup(|app| {
            app.manage(Reader { shelf: Mutex::new(Shelf::load(&app.path().app_data_dir()?)), pics: Mutex::default() });
            let main = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title(name(app.handle()))
                .inner_size(1280.0, 820.0)
                .min_inner_size(720.0, 520.0)
                .center()
                .build()?;
            #[cfg(target_os = "macos")]
            mac::setup(app.handle(), &main)?;
            // Справка закрывается вместе с программой.
            let app = app.handle().clone();
            let saver = app.clone();
            main.on_window_event(move |e| {
                // Из режима на весь экран сначала выходим, иначе размер экрана запомнится как размер окна.
                if let (tauri::WindowEvent::CloseRequested { api, .. }, Some(w)) = (e, app.get_webview_window("main")) {
                    // На Mac выход из этого режима идёт с анимацией, ждать его незачем: окно и так во весь экран.
                    if !cfg!(target_os = "macos") && w.is_fullscreen().unwrap_or(false) && w.set_fullscreen(false).is_ok() {
                        api.prevent_close();
                        let _ = w.close();
                    }
                }
                // После режима на весь экран окно Mac перестаёт отдавать клавиши странице. Это событие приходит последним.
                #[cfg(target_os = "macos")]
                if let (tauri::WindowEvent::Resized(_), Some(w)) = (e, app.get_webview_window("main")) {
                    let _ = AsRef::<tauri::Webview>::as_ref(&w).set_focus();
                }
                if let (tauri::WindowEvent::Destroyed, Some(w)) = (e, app.get_webview_window("help")) {
                    let _ = w.destroy();
                }
            });
            // Если компьютер выключится, потеряется не больше пары секунд чтения.
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(2));
                let _ = lock(&saver.state::<Reader>().shelf).save();
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("не удалось запустить окно программы");
    app.run(|app, e| match e {
        RunEvent::Exit => {
            let _ = lock(&app.state::<Reader>().shelf).save();
        }
        #[cfg(target_os = "macos")]
        RunEvent::Opened { urls } => {
            if let Some(f) = urls.iter().find_map(|u| u.to_file_path().ok()) {
                *lock(&WAITING) = Some(f.clone());
                let _ = app.emit_to("main", "open-file", f);
            }
        }
        _ => {}
    });
}
