//! От файла на диске до текста fb2: архив, кодировка, картинки.

use std::io::Read;

const LIMIT: u64 = 400 << 20;

/// Кодировка: метка в начале файла, затем объявленная, затем догадка. Второе значение: часть символов не прочиталась.
pub fn decode(bytes: &[u8]) -> (String, bool) {
    use encoding_rs::{Encoding, UTF_8, WINDOWS_1251};
    if let Some((e, n)) = Encoding::for_bom(bytes) {
        let (s, bad) = e.decode_without_bom_handling(&bytes[n..]);
        return (s.into_owned(), bad);
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(200)]).to_lowercase();
    let label = head.split_once("encoding=").and_then(|(_, r)| {
        let q = r.chars().next()?;
        r.get(1..)?.split(q).next().map(str::to_string)
    });
    let e = label
        .and_then(|l| Encoding::for_label(l.trim().as_bytes()))
        // UTF-16 без метки объявить внутри однобайтного текста нельзя, это ошибка файла.
        .filter(|e| !e.name().starts_with("UTF-16"))
        .unwrap_or(UTF_8);
    let (s, bad) = e.decode_without_bom_handling(bytes);
    if !bad {
        return (s.into_owned(), false);
    }
    let guess = if e == UTF_8 { WINDOWS_1251 } else { UTF_8 };
    let (s2, bad2) = guess.decode_without_bom_handling(bytes);
    // Пара битых байтов в UTF-8 не повод читать всю книгу как windows-1251.
    if !bad2 && s.matches('\u{fffd}').count() * 20 > s.chars().count() {
        return (s2.into_owned(), false);
    }
    (s.into_owned(), true)
}

/// Первая книга из архива и замечание, если их там несколько.
pub fn unzip(bytes: &[u8]) -> Result<(Vec<u8>, Option<String>), String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| "Архив повреждён")?;
    let books: Vec<String> = z
        .file_names()
        .flatten()
        .map(|n| n.to_string())
        .filter(|n| !n.starts_with("__MACOSX") && n.to_lowercase().ends_with(".fb2"))
        .collect();
    let name = books.first().ok_or("В архиве нет книги fb2")?;
    let f = z.by_name(name).map_err(|_| "Архив не удалось распаковать")?;
    let mut out = vec![];
    f.take(LIMIT).read_to_end(&mut out).map_err(|_| "Архив не удалось распаковать")?;
    if out.len() as u64 == LIMIT {
        return Err("Книга в архиве слишком большая".into());
    }
    Ok((out, (books.len() > 1).then(|| format!("В архиве несколько книг: {}. Открыта «{name}».", books.len()))))
}

/// Постоянный номер книги по её содержимому: файл можно переименовать, перенести или сжать.
pub fn id(bytes: &[u8]) -> String {
    let h = bytes.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3));
    format!("{h:016x}{:x}", bytes.len())
}

/// Картинки в fb2 записаны текстом. Лишние знаки пропускаются.
pub fn base64(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    let (mut acc, mut n) = (0u32, 0);
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => continue,
        };
        acc = acc << 6 | v as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((acc >> n) as u8);
        }
    }
    out
}

/// Вид картинки по её началу: объявленному в книге верить нельзя.
pub fn mime(b: &[u8]) -> &'static str {
    match b {
        [0x89, b'P', b'N', b'G', ..] => "image/png",
        [0xff, 0xd8, ..] => "image/jpeg",
        [b'G', b'I', b'F', ..] => "image/gif",
        [b'B', b'M', ..] => "image/bmp",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "image/webp",
        _ => "application/octet-stream",
    }
}

/// Ширина и высота. Окну они нужны заранее, иначе страницы съедут, когда картинка загрузится.
pub fn dims(b: &[u8]) -> Option<(u32, u32)> {
    let be = |i: usize| Some((*b.get(i)? as u32) << 8 | *b.get(i + 1)? as u32);
    let le = |i: usize| Some((*b.get(i + 1)? as u32) << 8 | *b.get(i)? as u32);
    match mime(b) {
        "image/png" => Some((be(16)? << 16 | be(18)?, be(20)? << 16 | be(22)?)),
        "image/gif" => Some((le(6)?, le(8)?)),
        "image/bmp" => Some((le(18)? | le(20)? << 16, le(22)? | le(24)? << 16)),
        "image/webp" => match b.get(12..16)? {
            b"VP8X" => Some((1 + (le(24)? | (*b.get(26)? as u32) << 16), 1 + (le(27)? | (*b.get(29)? as u32) << 16))),
            b"VP8L" => {
                let v = le(21)? | le(23)? << 16;
                Some((1 + (v & 0x3fff), 1 + (v >> 14 & 0x3fff)))
            }
            _ => Some((le(26)? & 0x3fff, le(28)? & 0x3fff)),
        },
        "image/jpeg" => {
            let mut i = 2;
            loop {
                while *b.get(i)? != 0xff {
                    i += 1;
                }
                while *b.get(i)? == 0xff {
                    i += 1;
                }
                let m = b[i];
                if matches!(m, 0xc0..=0xcf) && !matches!(m, 0xc4 | 0xc8 | 0xcc) {
                    return Some((be(i + 6)?, be(i + 4)?));
                }
                i += if matches!(m, 0xd0..=0xd8 | 0x01) { 1 } else { 1 + be(i + 1)?.max(2) as usize };
            }
        }
        _ => None,
    }
    .filter(|d| d.0 > 0 && d.1 > 0 && d.0 < 65536 && d.1 < 65536)
}
