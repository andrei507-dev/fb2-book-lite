//! Только для Mac: строка меню наверху экрана и размер окна.

use crate::{name, t};
use tauri::menu::{AboutMetadata, Menu, PredefinedMenuItem as Item, Submenu};
use tauri::{AppHandle, LogicalSize, WebviewWindow};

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

/// На маленьком экране окно обычного размера не поместилось бы целиком.
pub fn setup(app: &AppHandle, w: &WebviewWindow) -> tauri::Result<()> {
    menu(app)?;
    if let Some(m) = w.current_monitor()? {
        let (k, area) = (m.scale_factor(), m.work_area().size);
        let area: LogicalSize<f64> = area.to_logical(k);
        let now: LogicalSize<f64> = w.inner_size()?.to_logical(k);
        // 32 точки занимает заголовок окна.
        let fit = LogicalSize::new(now.width.min(area.width), now.height.min(area.height - 32.0));
        if fit != now {
            w.set_size(fit)?;
            w.center()?;
        }
    }
    Ok(())
}
