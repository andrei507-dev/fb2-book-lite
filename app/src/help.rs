//! Справка: отдельное окно, которое можно держать открытым рядом с программой. Текст лежит в ui/help.html и ui/help_en.html, разделы в них одни и те же.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

/// Открывает справку на разделе, который назвало главное окно. Если она уже открыта, переходит к нему.
#[tauri::command(async)]
pub fn open_help(app: AppHandle, topic: String, theme: String) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("help") {
        let (topic, theme) = (serde_json::json!(topic), serde_json::json!(theme));
        w.eval(format!("showTopic({topic}, {theme})")).and_then(|_| w.unminimize()).and_then(|_| w.set_focus()).map_err(|e| e.to_string())?;
        return Ok(());
    }
    let name = crate::name(&app);
    let info = serde_json::json!({ "topic": topic, "theme": theme, "name": name, "version": app.package_info().version.to_string() });
    let w = WebviewWindowBuilder::new(&app, "help", WebviewUrl::App(crate::t("help.html", "help_en.html").into()))
        .title(format!("{} – {name}", crate::t("Справка", "Help")))
        .initialization_script(format!("window.HELP = {info}"))
        .inner_size(960.0, 700.0)
        .min_inner_size(560.0, 400.0)
        .build()
        .map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    let _ = w.clone().run_on_main_thread(move || {
        let _ = crate::mac::remember(&w);
    });
    #[cfg(not(target_os = "macos"))]
    let _ = w;
    Ok(())
}

#[tauri::command(async)]
pub fn close_help(app: AppHandle) {
    if let Some(w) = app.get_webview_window("help") {
        let _ = w.close();
    }
}

#[cfg(test)]
mod tests {
    /// Каждый раздел, который называет главное окно, должен быть в справке.
    #[test]
    fn every_place_has_a_topic() {
        let (html, js) = (include_str!("../../ui/help.html"), include_str!("../../ui/app.js"));
        let line = js.lines().find(|l| l.starts_with("const TOPICS")).expect("нет TOPICS");
        let ids: Vec<_> = line.split('\'').skip(1).step_by(2).collect();
        assert!(ids.len() > 6);
        for id in ids {
            assert!(html.contains(&format!("<section id=\"h-{id}\">")), "нет раздела {id}");
        }
    }

    #[test]
    fn english_is_complete() {
        let (ru, en) = (include_str!("../../ui/help.html"), include_str!("../../ui/help_en.html"));
        let tags = |s: &str| {
            let body = s.split("<main").nth(1).unwrap().to_string();
            body.split('<').skip(1).map(|t| t.split('>').next().unwrap().to_string()).collect::<Vec<_>>()
        };
        assert_eq!(tags(ru), tags(en));
        let cyr = |s: &str| s.chars().any(|c| ('А'..='я').contains(&c));
        assert!(!cyr(en));
        // У каждой надписи есть перевод: в app.js они стоят внутри L('…') и F('…'), в index.html лежат как есть.
        let (js, html, dict) = (include_str!("../../ui/app.js"), include_str!("../../ui/index.html"), include_str!("../../ui/en.js"));
        let mut all: Vec<&str> = ["L('", "F('"].iter().flat_map(|m| js.split(m).skip(1).filter_map(|s| s.split('\'').next())).collect();
        all.extend(html.split(['<', '>', '"']).map(str::trim));
        all.retain(|s| cyr(s));
        assert!(all.len() > 80);
        for s in all {
            assert!(dict.contains(&format!("'{s}': '")), "нет перевода: {s}");
        }
    }
}
