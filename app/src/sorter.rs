//! Связь с Сортировщиком: щелчок по автору на полке открывает в нём поиск.
//! Сортировщик при запуске записывает, где он лежит. Если записи нет, автор остаётся простой надписью.

use std::path::PathBuf;
use std::process::Command;
use tauri::{AppHandle, Manager};

fn program(app: &AppHandle) -> Option<PathBuf> {
    let note = app.path().data_dir().ok()?.join("ru.fb2lite.sorter").join("path.txt");
    let exe = PathBuf::from(std::fs::read_to_string(note).ok()?.trim());
    (exe.is_absolute() && exe.is_file()).then_some(exe)
}

#[tauri::command(async)]
pub fn has_sorter(app: AppHandle) -> bool {
    program(&app).is_some()
}

#[tauri::command(async)]
pub fn find_author(app: AppHandle, name: String) -> Result<(), String> {
    let exe = program(&app).ok_or("Сортировщик не найден. Запустите его один раз сами, и читалка его запомнит.")?;
    let mut run = Command::new(&exe);
    if let Some(dir) = exe.parent() {
        run.current_dir(dir);
    }
    let mut child = run.arg("--author").arg(name).spawn().map_err(|e| e.to_string())?;
    std::thread::spawn(move || child.wait());
    Ok(())
}
