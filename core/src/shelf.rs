//! Полка: последние книги, место в каждой и настройки вида. Лежит в одном файле `shelf.json`.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Место в книге: номер абзаца и номер буквы в нём. Не зависит от размера окна и шрифта.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Entry {
    pub id: String,
    pub path: PathBuf,
    pub title: String,
    pub author: String,
    pub b: usize,
    pub o: usize,
    /// Прочитано, в процентах.
    pub pct: u8,
    pub chapter: String,
    /// Когда книгу открывали: секунды с 1970 года.
    pub when: u64,
    /// Убрана с полки. Место всё равно помним.
    pub hidden: bool,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Data {
    books: Vec<Entry>,
    settings: serde_json::Value,
}

pub struct Shelf {
    dir: PathBuf,
    data: Data,
    dirty: bool,
}

/// Сколько книг стоит на полке. Место помним и для остальных.
const SHOWN: usize = 40;

/// Сначала пишем рядом, потом подменяем: при сбое старый файл остаётся целым.
fn write(path: &Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = path.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(data)?;
    f.sync_all()?;
    std::fs::rename(&tmp, path)
}

impl Shelf {
    pub fn load(dir: &Path) -> Shelf {
        let file = dir.join("shelf.json");
        let data = match std::fs::read(&file) {
            Ok(b) => serde_json::from_slice(&b).unwrap_or_else(|_| {
                // Испорченный файл не выбрасываем: вдруг его можно спасти.
                let _ = std::fs::rename(&file, dir.join("shelf.bad.json"));
                Data::default()
            }),
            Err(_) => Data::default(),
        };
        Shelf { dir: dir.into(), data, dirty: false }
    }

    pub fn save(&mut self) -> std::io::Result<()> {
        if self.dirty {
            std::fs::create_dir_all(&self.dir)?;
            write(&self.dir.join("shelf.json"), &serde_json::to_vec_pretty(&self.data)?)?;
            self.dirty = false;
        }
        Ok(())
    }

    /// Книгу открыли. Узнаём её по содержимому, а если файл правили, то по его месту на диске.
    pub fn opened(&mut self, id: &str, path: &Path, title: &str, author: &str, now: u64) -> Entry {
        let l = &mut self.data.books;
        let i = l.iter().position(|e| e.id == id).or_else(|| l.iter().position(|e| e.path == path)).unwrap_or_else(|| {
            l.push(Entry::default());
            l.len() - 1
        });
        let e = &mut l[i];
        if !e.id.is_empty() && e.id != id {
            let _ = std::fs::remove_file(self.dir.join("covers").join(&e.id));
        }
        e.id = id.into();
        e.path = path.into();
        e.title = title.into();
        e.author = author.into();
        e.when = now;
        e.hidden = false;
        self.dirty = true;
        e.clone()
    }

    pub fn place(&mut self, id: &str, b: usize, o: usize, pct: u8, chapter: &str) {
        if let Some(e) = self.data.books.iter_mut().find(|e| e.id == id) {
            (e.b, e.o, e.pct, e.chapter) = (b, o, pct.min(100), chapter.into());
            self.dirty = true;
        }
    }

    /// Пользователь показал, куда переехал файл.
    pub fn moved(&mut self, id: &str, path: &Path) {
        if let Some(e) = self.data.books.iter_mut().find(|e| e.id == id) {
            e.path = path.into();
            self.dirty = true;
        }
    }

    pub fn hide(&mut self, id: &str) {
        if let Some(e) = self.data.books.iter_mut().find(|e| e.id == id) {
            e.hidden = true;
            self.dirty = true;
        }
    }

    /// Убирает с полки все книги, даже те, что на ней не поместились. Возвращает их номера, чтобы можно было передумать.
    pub fn clear(&mut self) -> Vec<String> {
        self.dirty = true;
        self.data.books.iter_mut().filter_map(|e| (!std::mem::replace(&mut e.hidden, true)).then(|| e.id.clone())).collect()
    }

    pub fn restore(&mut self, ids: &[String]) {
        for e in self.data.books.iter_mut().filter(|e| ids.contains(&e.id)) {
            e.hidden = false;
            self.dirty = true;
        }
    }

    /// Книги на полке, последние впереди.
    pub fn list(&self) -> Vec<Entry> {
        let mut l: Vec<_> = self.data.books.iter().filter(|e| !e.hidden).cloned().collect();
        l.sort_by_key(|e| std::cmp::Reverse(e.when));
        l.truncate(SHOWN);
        l
    }

    pub fn settings(&self) -> serde_json::Value {
        self.data.settings.clone()
    }

    pub fn set(&mut self, settings: serde_json::Value) {
        self.data.settings = settings;
        self.dirty = true;
    }

    /// Обложка для полки, чтобы не открывать ради неё всю книгу. Имя файла: номер книги.
    pub fn save_cover(&self, id: &str, data: &[u8]) {
        let dir = self.dir.join("covers");
        if !dir.join(id).exists() && std::fs::create_dir_all(&dir).is_ok() {
            let _ = write(&dir.join(id), data);
        }
    }

    pub fn cover(&self, id: &str) -> Option<Vec<u8>> {
        // Номер приходит из адреса картинки, поэтому пути в нём быть не должно.
        id.chars().all(|c| c.is_ascii_hexdigit()).then(|| std::fs::read(self.dir.join("covers").join(id)).ok())?
    }
}
