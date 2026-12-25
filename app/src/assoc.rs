//! Открытие книг двойным щелчком. Записи делаются только для текущего пользователя, права администратора не нужны.
//! Выбор программы по умолчанию Windows оставляет за человеком, поэтому открываем её окно параметров.

#[cfg(windows)]
mod win {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
    use winreg::RegKey;

    /// Внутреннее имя осталось от первого названия программы. Менять его нельзя: по нему Windows помнит, чем открывать fb2.
    const KIND: &str = "FB2ReaderLite.fb2";
    const NAME: &str = "FB2 Book Lite";
    const OLD_NAME: &str = "FB2 Reader Lite";

    fn exe() -> Result<String, String> {
        std::env::current_exe().map(|p| p.display().to_string()).map_err(|e| e.to_string())
    }

    fn command(exe: &str) -> String {
        format!("\"{exe}\" \"%1\"")
    }

    /// Программа уже записана в Windows. Второе значение: по тому ли адресу она лежит.
    pub fn state() -> Option<bool> {
        let k = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(format!("Software\\Classes\\{KIND}\\shell\\open\\command"), KEY_READ).ok()?;
        let c: String = k.get_value("").ok()?;
        Some(exe().is_ok_and(|e| c == command(&e)))
    }

    pub fn register() -> Result<(), String> {
        let exe = exe()?;
        let go = || -> std::io::Result<()> {
            let user = RegKey::predef(HKEY_CURRENT_USER);
            let key = |p: String| user.create_subkey(p).map(|k| k.0);
            key(format!("Software\\Classes\\{KIND}"))?.set_value("", &"Книга fb2")?;
            key(format!("Software\\Classes\\{KIND}\\DefaultIcon"))?.set_value("", &format!("\"{exe}\",0"))?;
            key(format!("Software\\Classes\\{KIND}\\shell\\open\\command"))?.set_value("", &command(&exe))?;
            // zip только в меню «Открыть с помощью»: по двойному щелчку архивы остаются Проводнику.
            for ext in [".fb2", ".zip"] {
                key(format!("Software\\Classes\\{ext}\\OpenWithProgids"))?.set_value(KIND, &"")?;
            }
            let caps = format!("Software\\{KIND}\\Capabilities");
            let c = key(caps.clone())?;
            c.set_value("ApplicationName", &NAME)?;
            c.set_value("ApplicationDescription", &"Простая читалка книг fb2")?;
            key(format!("{caps}\\FileAssociations"))?.set_value(".fb2", &KIND)?;
            let apps = key("Software\\RegisteredApplications".into())?;
            // Иначе в параметрах Windows программа была бы записана дважды.
            let _ = apps.delete_value(OLD_NAME);
            apps.set_value(NAME, &caps)
        };
        go().map_err(|e| e.to_string())?;
        #[link(name = "shell32")]
        extern "system" {
            fn SHChangeNotify(event: i32, flags: u32, a: *const core::ffi::c_void, b: *const core::ffi::c_void);
        }
        // SHCNE_ASSOCCHANGED: Проводник обновит значки и меню сразу.
        unsafe { SHChangeNotify(0x0800_0000, 0, std::ptr::null(), std::ptr::null()) };
        Ok(())
    }

    pub fn settings() -> Result<(), String> {
        use std::os::windows::process::CommandExt;
        // Windows 11 откроет страницу программы, Windows 10 общую страницу.
        let r = std::process::Command::new("explorer").raw_arg("\"ms-settings:defaultapps?registeredAppUser=FB2%20Book%20Lite\"").spawn();
        r.map(|_| ()).map_err(|e| e.to_string())
    }
}

/// Предлагать ли двойной щелчок. Заодно поправляет адрес и название, если программу перенесли или переименовали.
pub fn wanted() -> bool {
    #[cfg(windows)]
    return match win::state() {
        None => true,
        Some(true) => false,
        Some(false) => {
            let _ = win::register();
            false
        }
    };
    // На Mac связь с файлами fb2 записана в самой программе: см. tauri.macos.conf.json.
    #[cfg(not(windows))]
    false
}

#[tauri::command(async)]
pub fn associate() -> Result<(), String> {
    #[cfg(windows)]
    win::register().and_then(|_| win::settings())?;
    Ok(())
}
