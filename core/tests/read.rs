use fb2read::{book, file, shelf::Shelf};
use std::path::Path;

const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAUAAAAHCAIAAAAGvSHQAAAA";

fn sample() -> String {
    let long = "Длинный абзац главы. ".repeat(80);
    format!(
        r##"<?xml version="1.0" encoding="windows-1251"?>
<FictionBook xmlns="http://www.gribuser.ru/xml/fictionbook/2.0" xmlns:xlink="http://www.w3.org/1999/xlink">
<description><title-info><author><first-name>Анна</first-name><last-name>Ли</last-name></author><author><nickname>Кот</nickname></author>
<book-title>Книга &amp; мир</book-title><annotation><p>О чём.</p></annotation><date>1999</date><coverpage><image xlink:href="#c.png"/></coverpage>
<lang>ru</lang><sequence name="Цикл" number="2"/></title-info></description>
<body><section id="s1"><title><p>Часть 1</p><p>Берег<a xlink:href="#n2" type="note">2</a></p></title>
<section><title><p>Глава 1</p></title><p id="p1">Слово<a xlink:href="#n1">1</a>, <strong>жирно</strong> &lt;b&gt;.</p><p><image xlink:href="#c.png"/></p>
<poem><stanza><v>Строка</v></stanza><text-author>Поэт</text-author></poem><p>{long}</p></section>
<section><title><p>Глава 2</p></title><p>{long}<a xlink:href="#p1">выше</a><image xlink:href="#нет"/></p>
<table><tr><td colspan="2" onclick="x">я</td></tr></table></section>
<section><title><p>Короткая</p></title><p>Строка.</p></section></section></body>
<body name="notes"><title><p>Сноски</p></title><section id="n1"><title><p>1</p></title><p>Первая</p></section><section id="n2"><title><p>2</p></title>Без абзаца</section></body>
<binary id="c.png" content-type="image/jpeg">{PNG}
</binary></FictionBook>"##
    )
}

fn cp1251(s: &str) -> Vec<u8> {
    encoding_rs::WINDOWS_1251.encode(s).0.into_owned()
}

fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
    use std::io::Write;
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
    for (n, d) in files {
        z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(d).unwrap();
    }
    z.finish().unwrap().into_inner()
}

#[test]
fn whole_book() {
    let o = book::open(&cp1251(&sample())).unwrap();
    let b = &o.book;
    assert_eq!((b.title.as_str(), b.author.as_str()), ("Книга & мир", "Анна Ли, Кот"));
    let html = b.parts.concat();
    let toc: Vec<_> = b.toc.iter().map(|h| (h.t.as_str(), h.d)).collect();
    assert_eq!(toc, [("Обложка и описание", 0), ("Часть 1. Берег", 0), ("Глава 1", 1), ("Глава 2", 1), ("Короткая", 1), ("Сноски", 0)]);
    for s in [
        "Цикл, 2 · 1999", "<a class=\"ref\" role=\"button\" tabindex=\"0\" data-to=\"n1\">1</a>", "class=\"jump\"", "&lt;b&gt;", "[картинки нет в файле]",
        "<div class=\"nt\"><span class=\"nn\">2</span>", "<img data-n=\"0\" width=\"5\" height=\"7\"", "<td colspan=\"2\">я</td>",
    ] {
        assert!(html.contains(s), "нет «{s}» в\n{html}");
    }
    // Части: обложка, начало книги, вторая глава и примечания. Первая глава стоит под названием части, короткая идёт подряд.
    let first: Vec<_> = b.parts.iter().map(|p| p.split("data-b=\"").nth(1).unwrap().split('"').next().unwrap().parse::<usize>().unwrap()).collect();
    assert_eq!(first[1..], [b.toc[1].b, b.toc[3].b, b.toc[5].b]);
    assert!(b.notes["n1"].contains("Первая") && b.notes["n2"].contains("Без абзаца"));
    assert!(html.contains(&format!("data-b=\"{}\">Слово", b.ids["p1"])));
    assert_eq!(b.ids["s1"], b.toc[1].b);
    assert_eq!((o.cover, o.pics[0].mime), (Some(0), "image/png"));
    assert!(b.warnings.is_empty(), "{:?}", b.warnings);
}

/// Номера абзацев идут подряд, и пункт оглавления указывает на абзац заголовка.
#[test]
fn blocks_are_numbered() {
    let b = book::open(sample().as_bytes()).err();
    assert!(b.is_none());
    let b = book::open(&cp1251(&sample())).unwrap().book;
    let html = b.parts.concat();
    let n = html.matches("data-b=").count();
    let mut at = 0;
    for i in 0..n {
        at += html[at..].find(&format!("data-b=\"{i}\"")).expect("номер пропущен");
    }
    let h = b.toc.iter().find(|h| h.t == "Глава 2").unwrap();
    assert!(html.contains(&format!("data-b=\"{}\">Глава 2</p>", h.b)));
    assert!(b.end < b.toc.last().unwrap().b);
}

#[test]
fn archives() {
    let x = cp1251(&sample());
    let one = book::open(&zipped(&[("a.txt", b"x"), ("Папка/книга.FB2", &x)])).unwrap().book;
    assert_eq!(one.id, file::id(&x), "книга в архиве и без него одна и та же");
    let two = book::open(&zipped(&[("a.fb2", &x), ("b.fb2", &x)])).unwrap().book;
    assert!(two.warnings[0].contains("несколько книг: 2"));
    assert_eq!(book::open(&zipped(&[("a.txt", b"x")])).err().unwrap(), "В архиве нет книги fb2");
}

#[test]
fn bad_files() {
    for b in [&b""[..], b"hello", b"PK\x03\x04junk", b"<FictionBook></FictionBook>", b"<FictionBook"] {
        assert!(book::open(b).is_err());
    }
    let cut = sample();
    let cut: String = cut.chars().take(900).collect();
    assert!(book::open(&cp1251(&cut)).unwrap().book.warnings[0].contains("обрывается"));
    for n in 0..40 {
        for h in [&[0xff, 0xd8, 0xff, 0xc0][..], b"\x89PNG", b"RIFF1234WEBPVP8X", b"GIF", b"BM"] {
            let mut v = h.to_vec();
            v.resize(h.len() + n, 0xff);
            file::dims(&v);
        }
    }
    assert_eq!(file::dims(&[0xff, 0xd8, 0xff, 0xe0, 0, 4, 1, 1, 0xff, 0xc2, 0, 17, 8, 1, 0, 2, 0]), Some((512, 256)));
}

#[test]
fn shelf_remembers() {
    let dir = std::env::temp_dir().join(format!("fb2read-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (a, b) = (Path::new("a.fb2"), Path::new("b.fb2"));
    let mut s = Shelf::load(&dir);
    s.opened("aa", a, "А", "", 1);
    s.opened("bb", b, "Б", "", 2);
    s.place("aa", 7, 30, 42, "Глава 2");
    s.save_cover("aa", b"pic");
    s.set(serde_json::json!({ "theme": "dark" }));
    s.save().unwrap();

    let mut s = Shelf::load(&dir);
    assert_eq!(s.settings()["theme"], "dark");
    assert_eq!(s.cover("aa").unwrap(), b"pic");
    assert!(s.cover("../shelf.json").is_none());
    assert_eq!(s.list().iter().map(|e| e.title.as_str()).collect::<Vec<_>>(), ["Б", "А"]);
    // Файл перенесли: место находится по содержимому.
    let e = s.opened("aa", Path::new("c.fb2"), "А", "", 3);
    assert_eq!((e.b, e.o, e.pct, e.path.as_path()), (7, 30, 42, Path::new("c.fb2")));
    // Файл поправили в редакторе: место находится по пути.
    assert_eq!(s.opened("cc", Path::new("c.fb2"), "А", "", 4).b, 7);
    // Книгу убрали с полки и открыли снова.
    s.hide("cc");
    assert_eq!(s.list().len(), 1);
    assert_eq!(s.opened("cc", Path::new("c.fb2"), "А", "", 5).b, 7);

    std::fs::write(dir.join("shelf.json"), b"{oops").unwrap();
    assert!(Shelf::load(&dir).list().is_empty());
    assert!(dir.join("shelf.bad.json").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Книга без глав делится на части, а абзацы не теряются.
#[test]
fn long_text_is_cut() {
    let p = format!("<p>{}</p>", "слово ".repeat(200));
    let b = book::open(format!("<FictionBook><body><section>{}</section></body></FictionBook>", p.repeat(400)).as_bytes()).unwrap().book;
    assert!(b.parts.len() > 4 && b.parts.iter().all(|p| p.len() < 170_000));
    assert_eq!(b.parts.concat().matches("слово").count(), 80_000);
    assert_eq!(b.title, "Без названия");
}

#[test]
fn cleared_shelf_keeps_places() {
    let dir = std::env::temp_dir().join(format!("fb2read-clear-{}", std::process::id()));
    let mut s = Shelf::load(&dir);
    for i in 0..50 {
        s.opened(&format!("id{i}"), Path::new(&format!("{i}.fb2")), "Книга", "", i);
    }
    s.place("id3", 7, 2, 10, "Глава");
    s.hide("id4");
    let ids = s.clear();
    assert_eq!((ids.len(), s.list().len()), (49, 0));
    let e = s.opened("id3", Path::new("3.fb2"), "Книга", "", 99);
    assert_eq!((e.b, e.o, s.list().len()), (7, 2, 1));
    s.restore(&ids);
    assert_eq!(s.list().len(), 40);
}
