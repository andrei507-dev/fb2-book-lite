//! Книга, готовая для показа: разметка страницы, оглавление, картинки.

use crate::file;
use crate::xml::{esc, parse, squash, Elem, Node};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// Пункт оглавления: название, вложенность и номер абзаца, с которого он начинается.
#[derive(Serialize, Debug, PartialEq)]
pub struct Head {
    pub t: String,
    pub d: usize,
    pub b: usize,
}

#[derive(Serialize, Default, Debug)]
pub struct Book {
    pub id: String,
    pub title: String,
    pub author: String,
    pub lang: String,
    /// Разметка книги по частям, каждая начинается с новой страницы. Окно верстает их по одной: целиком большая книга верстается слишком долго.
    /// У каждого абзаца есть номер `data-b`, нумерация сквозная. Место в книге запоминается по нему.
    pub parts: Vec<String>,
    /// Куда ведут ссылки внутри книги: номер абзаца.
    pub ids: HashMap<String, usize>,
    /// Тексты примечаний, их показывают по щелчку.
    pub notes: HashMap<String, String>,
    pub toc: Vec<Head>,
    /// Последний абзац самого текста: дальше идут примечания.
    pub end: usize,
    pub warnings: Vec<String>,
}

pub struct Pic {
    pub mime: &'static str,
    pub data: Vec<u8>,
}

pub struct Opened {
    pub book: Book,
    pub pics: Vec<Pic>,
    pub cover: Option<usize>,
}

/// С какого объёма глава начинается с новой страницы. Короткие идут подряд.
const LONG: usize = 300;
/// Предел одной части в байтах. Текст без глав делится по абзацам.
const PART: usize = 160_000;

fn kids<'a>(e: &'a Elem, name: &'a str) -> impl Iterator<Item = &'a Elem> {
    e.els().filter(move |x| x.name == name)
}

fn text_of(e: Option<&Elem>) -> String {
    e.map(|e| e.text()).unwrap_or_default()
}

fn href(e: &Elem) -> &str {
    e.get("l:href").unwrap_or("").trim()
}

fn letters(e: &Elem) -> usize {
    e.kids
        .iter()
        .map(|k| match k {
            Node::Text(t) => t.chars().filter(|c| c.is_alphanumeric()).count(),
            Node::El(x) if x.name == "binary" => 0,
            Node::El(x) => letters(x),
        })
        .sum()
}

/// Соединяет строки заголовка точкой, если в конце строки нет своего знака.
fn join(lines: impl Iterator<Item = String>) -> String {
    lines.filter(|l| !l.is_empty()).fold(String::new(), |mut s, l| {
        if !s.is_empty() {
            s.push_str(if s.ends_with(['.', '!', '?', ':', '…', ',']) { " " } else { ". " });
        }
        s + &l
    })
}

fn person(a: &Elem) -> String {
    let n: Vec<_> = ["first-name", "middle-name", "last-name"].iter().map(|k| text_of(a.child(k))).filter(|s| !s.is_empty()).collect();
    if n.is_empty() { text_of(a.child("nickname")) } else { n.join(" ") }
}

const INLINE: &[&str] = &["emphasis", "strong", "strikethrough", "sub", "sup", "code", "style", "a", "image"];

#[derive(Default)]
struct Page {
    out: String,
    next: usize,
    toc: Vec<Head>,
    pics: HashMap<String, usize>,
    dims: Vec<Option<(u32, u32)>>,
    notes: HashSet<String>,
    parts: Vec<String>,
    ids: HashMap<String, usize>,
    texts: HashMap<String, String>,
}

impl Page {
    /// Дальше новая часть, то есть новая страница.
    fn cut(&mut self) {
        if !self.out.is_empty() {
            self.parts.push(std::mem::take(&mut self.out));
        }
    }

    fn limit(&mut self) {
        if self.out.len() > PART {
            self.cut();
        }
    }

    fn number(&mut self) -> usize {
        self.next += 1;
        self.next - 1
    }

    fn data(&mut self, name: &str, v: &str) {
        self.out.push_str(&format!(" {name}=\""));
        esc(v, true, &mut self.out);
        self.out.push('"');
    }

    /// Ссылка на элемент ведёт к абзацу, который сейчас начнётся.
    fn id(&mut self, e: &Elem) {
        if let Some(id) = e.get("id") {
            self.ids.entry(id.into()).or_insert(self.next);
        }
    }

    fn picture(&mut self, e: &Elem) {
        let Some(n) = self.pics.get(href(e).trim_start_matches('#')).copied() else {
            return self.out.push_str("<span class=\"lost\">[картинки нет в файле]</span>");
        };
        self.out.push_str(&format!("<img data-n=\"{n}\""));
        if let Some((w, h)) = self.dims[n] {
            self.out.push_str(&format!(" width=\"{w}\" height=\"{h}\""));
        }
        self.data("alt", e.get("alt").unwrap_or(""));
        self.out.push('>');
    }

    fn inline(&mut self, e: &Elem) {
        for k in &e.kids {
            let x = match k {
                Node::Text(t) => {
                    esc(&squash(t), false, &mut self.out);
                    continue;
                }
                Node::El(x) => x,
            };
            let tag = match x.name.as_str() {
                "image" => {
                    self.picture(x);
                    continue;
                }
                "a" => {
                    let to = href(x).to_string();
                    match to.strip_prefix('#') {
                        // Это не кнопка, а строчный элемент: номер сноски не должен отрываться от своего слова.
                        Some(to) => {
                            let note = x.get("type") == Some("note") || self.notes.contains(to);
                            self.out.push_str(&format!("<a class=\"{}\" role=\"button\" tabindex=\"0\"", if note { "ref" } else { "jump" }));
                            self.data("data-to", to);
                        }
                        None => {
                            self.out.push_str("<a class=\"web\"");
                            self.data("title", &to);
                        }
                    }
                    self.out.push('>');
                    "a"
                }
                n => {
                    let t = match n {
                        "emphasis" => "em",
                        "strong" => "strong",
                        "strikethrough" => "s",
                        "sub" => "sub",
                        "sup" => "sup",
                        "code" => "code",
                        _ => "span",
                    };
                    self.out.push_str(&format!("<{t}>"));
                    t
                }
            };
            self.inline(x);
            self.out.push_str(&format!("</{tag}>"));
        }
    }

    /// Абзац: всё, что получает свой номер.
    fn para(&mut self, e: &Elem, class: &str) {
        self.id(e);
        let n = self.number();
        self.out.push_str("<p");
        if !class.is_empty() {
            self.data("class", class);
        }
        self.out.push_str(&format!(" data-b=\"{n}\">"));
        self.inline(e);
        self.out.push_str("</p>");
    }

    fn block(&mut self, e: &Elem) {
        match e.name.as_str() {
            "p" => {
                // Абзац из одной картинки показывается крупно, как отдельная картинка.
                let only = e.els().next().filter(|x| x.name == "image" && e.els().count() == 1 && letters(e) == 0);
                match only {
                    Some(i) => self.block(i),
                    None => self.para(e, ""),
                }
            }
            "subtitle" => self.para(e, "sub"),
            "v" => self.para(e, "v"),
            "text-author" => self.para(e, "by"),
            "date" => self.para(e, "date"),
            "empty-line" => self.para(&Elem::new("p"), "gap"),
            "image" => {
                self.id(e);
                let n = self.number();
                self.out.push_str(&format!("<div class=\"img\" data-b=\"{n}\">"));
                self.picture(e);
                self.out.push_str("</div>");
            }
            "table" => {
                self.id(e);
                let n = self.number();
                self.out.push_str(&format!("<table data-b=\"{n}\">"));
                for r in kids(e, "tr") {
                    self.out.push_str("<tr>");
                    for c in r.els().filter(|c| c.name == "td" || c.name == "th") {
                        self.out.push_str(&format!("<{}", c.name));
                        for a in ["colspan", "rowspan"] {
                            if let Some(v) = c.get(a).and_then(|v| v.parse::<u16>().ok()) {
                                self.out.push_str(&format!(" {a}=\"{v}\""));
                            }
                        }
                        self.out.push('>');
                        self.inline(c);
                        self.out.push_str(&format!("</{}>", c.name));
                    }
                    self.out.push_str("</tr>");
                }
                self.out.push_str("</table>");
            }
            // В чужих файлах оформление встречается и без абзаца вокруг.
            n if INLINE.contains(&n) => self.para(&Elem::new("p").kid(e.clone()), ""),
            n => {
                let class = match n {
                    "poem" | "stanza" | "cite" | "epigraph" | "annotation" | "title" => n,
                    _ => "other",
                };
                self.id(e);
                self.out.push_str(&format!("<div class=\"{class}\">"));
                self.blocks(e);
                self.out.push_str("</div>");
            }
        }
    }

    fn blocks(&mut self, e: &Elem) {
        for k in &e.kids {
            match k {
                Node::Text(t) if t.trim().is_empty() => {}
                Node::Text(t) => self.para(&Elem::with_text("p", t.trim()), ""),
                Node::El(x) => self.block(x),
            }
        }
    }

    /// Заголовок одной строкой, без номеров сносок.
    fn head(&self, t: &Elem) -> String {
        join(kids(t, "p").map(|p| {
            let mut p = p.clone();
            fn drop(e: &mut Elem, notes: &HashSet<String>) {
                e.kids.retain(|k| !matches!(k, Node::El(x) if x.name == "a" && (x.get("type") == Some("note") || notes.contains(href(x).trim_start_matches('#')))));
                for k in &mut e.kids {
                    if let Node::El(x) = k {
                        drop(x, notes);
                    }
                }
            }
            drop(&mut p, &self.notes);
            p.text()
        }))
    }

    fn mark(&mut self, t: String, d: usize) {
        if !t.is_empty() {
            self.toc.push(Head { t, d, b: self.next });
        }
    }

    fn section(&mut self, e: &Elem, d: usize, first: bool) {
        let title = e.child("title");
        if !first && title.is_some() && letters(e) >= LONG {
            self.cut();
        }
        self.id(e);
        if let Some(t) = title {
            let t = self.head(t);
            self.mark(t, d);
        }
        // Глава сразу под названием части остаётся с ним на одной странице.
        let mut top = true;
        for k in &e.kids {
            match k {
                Node::Text(t) if t.trim().is_empty() => {}
                Node::Text(t) => self.para(&Elem::with_text("p", t.trim()), ""),
                Node::El(x) if x.name == "section" => {
                    self.section(x, d + 1, top);
                    top = false;
                }
                Node::El(x) if x.name == "title" => self.title(x, d),
                Node::El(x) => {
                    self.limit();
                    self.block(x);
                    top = false;
                }
            }
        }
    }

    fn title(&mut self, t: &Elem, d: usize) {
        self.out.push_str(&format!("<div class=\"title t{}\">", d.min(1)));
        self.blocks(t);
        self.out.push_str("</div>");
    }

    /// Примечания: номер слева, текст справа. Окно показывает их же по щелчку на номере в тексте.
    fn notes(&mut self, e: &Elem) {
        for x in e.els() {
            if x.name == "title" {
                continue;
            }
            self.limit();
            if x.name != "section" {
                self.block(x);
            } else if x.child("section").is_some() {
                if let Some(t) = x.child("title") {
                    self.title(t, 1);
                }
                self.notes(x);
            } else {
                self.id(x);
                self.out.push_str("<div class=\"nt\"><span class=\"nn\">");
                esc(&x.child("title").map(|t| join(kids(t, "p").map(|p| p.text()))).unwrap_or_default(), false, &mut self.out);
                self.out.push_str("</span><div>");
                let from = self.out.len();
                for k in &x.kids {
                    match k {
                        Node::El(t) if t.name == "title" => {}
                        Node::Text(t) if t.trim().is_empty() => {}
                        Node::Text(t) => self.para(&Elem::with_text("p", t.trim()), ""),
                        Node::El(b) => self.block(b),
                    }
                }
                if let Some(id) = x.get("id") {
                    self.texts.entry(id.into()).or_insert(self.out[from..].into());
                }
                self.out.push_str("</div></div>");
            }
        }
    }
}

/// Книга из байтов файла: fb2 или zip с fb2 внутри.
pub fn open(bytes: &[u8]) -> Result<Opened, String> {
    let zipped;
    let mut warnings = vec![];
    let bytes = if bytes.starts_with(b"PK") {
        let many;
        (zipped, many) = file::unzip(bytes)?;
        warnings.extend(many);
        &zipped[..]
    } else {
        bytes
    };
    let id = file::id(bytes);
    let (text, bad) = file::decode(bytes);
    if bad {
        warnings.push("Часть символов в файле повреждена.".into());
    }
    let parsed = parse(&text);
    drop(text);
    if parsed.warnings.iter().any(|w| w.starts_with("файл обрывается")) {
        warnings.push("Файл обрывается, в книге может не хватать конца.".into());
    }
    let root = parsed
        .root
        .kids
        .into_iter()
        .find_map(|n| match n {
            Node::El(e) if e.name == "FictionBook" => Some(e),
            _ => None,
        })
        .ok_or("Это не книга fb2.")?;

    let mut p = Page::default();
    let mut pics = vec![];
    for b in kids(&root, "binary") {
        let data = file::base64(&b.kids.iter().map(|k| if let Node::Text(t) = k { t.as_str() } else { "" }).collect::<String>());
        p.pics.entry(b.get("id").unwrap_or("").to_string()).or_insert(pics.len());
        p.dims.push(file::dims(&data));
        pics.push(Pic { mime: file::mime(&data), data });
    }

    let bodies: Vec<_> = kids(&root, "body").collect();
    // Сам текст: раздел без имени, а если такого нет, первый.
    let main = bodies.iter().position(|b| b.get("name").is_none()).unwrap_or(0);
    let body = *bodies.get(main).ok_or("В файле нет текста книги.")?;
    for (i, b) in bodies.iter().enumerate() {
        if i != main {
            b.walk(&mut |e| {
                if e.name == "section" {
                    p.notes.extend(e.get("id").map(str::to_string));
                }
            });
        }
    }

    let none = Elem::new("title-info");
    let info = root.child("description").and_then(|d| d.child("title-info")).unwrap_or(&none);
    let title = Some(text_of(info.child("book-title"))).filter(|t| !t.is_empty()).unwrap_or("Без названия".into());
    let author = kids(info, "author").map(person).filter(|a| !a.is_empty()).collect::<Vec<_>>().join(", ");

    p.mark("Обложка и описание".into(), 0);
    p.out.push_str("<div class=\"front\">");
    let image = info.child("coverpage").and_then(|c| c.child("image"));
    let cover = image.and_then(|i| p.pics.get(href(i).trim_start_matches('#')).copied());
    if let (Some(i), Some(_)) = (image, cover) {
        p.block(i);
    }
    if !author.is_empty() {
        p.para(&Elem::with_text("p", &author), "who");
    }
    p.para(&Elem::with_text("p", &title), "name");
    let series = info.child("sequence").map(|s| [s.get("name"), s.get("number")].into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "));
    let line = [series.unwrap_or_default(), text_of(info.child("date"))].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
    if !line.is_empty() {
        p.para(&Elem::with_text("p", &line), "who");
    }
    if let Some(a) = info.child("annotation") {
        p.block(a);
    }
    p.out.push_str("</div>");
    p.cut();
    for (i, x) in body.kids.iter().enumerate() {
        match x {
            Node::Text(t) if t.trim().is_empty() => {}
            Node::Text(t) => p.para(&Elem::with_text("p", t.trim()), ""),
            Node::El(x) if x.name == "section" => p.section(x, 0, !body.kids[..i].iter().any(|k| matches!(k, Node::El(_)))),
            Node::El(x) if x.name == "title" => p.title(x, 0),
            Node::El(x) => {
                p.limit();
                p.block(x);
            }
        }
    }
    let end = p.next.saturating_sub(1);
    for (i, b) in bodies.iter().enumerate() {
        if i == main {
            continue;
        }
        let name = b.child("title").map(|t| p.head(t)).filter(|t| !t.is_empty()).unwrap_or_else(|| {
            if b.get("name") == Some("comments") { "Комментарии" } else { "Примечания" }.into()
        });
        p.mark(name.clone(), 0);
        p.cut();
        p.title(&Elem::new("title").kid(Elem::with_text("p", &name)), 0);
        p.notes(b);
    }
    p.cut();
    let lang = text_of(info.child("lang"));
    Ok(Opened { book: Book { id, title, author, lang, parts: p.parts, ids: p.ids, notes: p.texts, toc: p.toc, end, warnings }, pics, cover })
}
