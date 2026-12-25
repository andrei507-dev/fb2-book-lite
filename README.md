# FB2 Book Lite

Простая читалка книг fb2 для Windows. Работает без интернета, установка не нужна.

*English summary below.*

![Две страницы рядом и сноска](docs/main.png)

## Что умеет

- **Открывает fb2 и zip** с книгой внутри: кнопкой, двойным щелчком (fb2) или через «Открыть с помощью» (zip).
- **Полка** последних книг. Программа помнит место в каждой книге, даже если файл перенесли или переименовали.
- **Листание** страницами или прокруткой, оглавление, обложка, сноски по щелчку, поиск.
- **Две страницы рядом** и режим **на весь экран**.
- **Вид:** светлая, тёмная и бумажная темы, пять шрифтов, размер букв и ширина строки.
- **Два языка:** русский и английский, переключаются в открытой книге: «Вид», подчёркнутое слово справа внизу.

Подробная справка встроена в программу: кнопка «Справка» или F1.

![Полка последних книг](docs/shelf.png)

## Клавиши

| Клавиша | Что делает |
| --- | --- |
| ← → | страница назад и вперёд, то же PgUp, PgDn и колесо мыши |
| ↓ | следующий пункт оглавления |
| ↑ | начало главы, вторым нажатием предыдущий пункт |
| Backspace | вернуться на место до перехода |
| F9 | две страницы рядом и обратно |
| F11 | на весь экран и обратно |
| Esc | закрыть сноску или панель, выйти из режима на весь экран, убрать вторую страницу, вернуться на полку |
| F1 | справка по тому месту программы, где вы сейчас |

## Как установить

1. Скачайте `FB2-Book-Lite-….zip` в разделе [Releases](../../releases).
2. Распакуйте `FB2 Book Lite.exe` в любую папку и запустите. Установка не нужна.
3. Чтобы книги fb2 открывались двойным щелчком, нажмите «Да, настроить» внизу полки и подтвердите выбор в окне Windows.

Нужна Windows 10 или 11. Программа не подписана сертификатом, поэтому при первом запуске Windows может показать синее окно «Система Windows защитила ваш компьютер». Нажмите «Подробнее» и «Выполнить в любом случае».

В Windows 10 иногда не хватает компонента [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/), его можно бесплатно поставить с сайта Microsoft.

## Чего пока нет

- Закладок и заметок.
- Других форматов: epub, txt и pdf не открываются.
- Версии для Mac и Linux.

## Что где лежит

- `core` – чтение книг и память о месте. От окна не зависит, поэтому этой частью сможет пользоваться и другая программа.
- `app` – программа Windows на Tauri: окна, файлы, двойной щелчок.
- `ui` – само окно: `index.html`, `style.css`, `app.js`, справка `help.html` и английские тексты `en.js`, `help_en.html`. Сборщик не нужен.

## Сборка

Нужны [Rust](https://rustup.rs) и Visual Studio Build Tools.

```powershell
cargo test
cargo build --release -p fb2-book
```

Готовая программа: `target\release\fb2-book.exe`. Она переименовывается в `FB2 Book Lite.exe`.

По кнопке «Run workflow» на вкладке Actions GitHub сам проверяет и собирает программу и кладёт её в Releases. То же происходит при отправке метки версии вида `v1.2.0` (`.github/workflows/build.yml`).

## Как устроено

- Первое название программы: FB2 Reader Lite. От него остались внутренние имена `ru.fb2lite.reader` и `FB2ReaderLite.fb2`. Их не меняйте, иначе пропадут полка и двойной щелчок.
- Полка, место в книгах и настройки лежат в `%APPDATA%\ru.fb2lite.reader\shelf.json`, обложки рядом в папке `covers`.
- Книга узнаётся по содержимому (`file::id`), а если файл правили, то по пути. Место хранится как номер абзаца `b` и номер буквы в нём `o`, поэтому не зависит от окна и шрифта.
- Книга делится на части (`parts` в `core/src/book.rs`), и окно верстает их по одной. Целиком большая книга верстается почти минуту.
- Основа взята из режима «Просмотр» программы [FB2 Maker Lite](https://github.com/andrei507-dev/fb2-maker-lite).
- Какой раздел справки открыть, решает `TOPICS` в `ui/app.js`.

## Авторы

Идея, проверка и все решения: Andrei. Код написан вместе с Claude (Anthropic).

Лицензия [MIT](LICENSE): программу можно использовать, менять и передавать дальше, сохраняя имя автора.

---

## English summary

FB2 Book Lite is a small Windows reader for fb2 e-books, also inside zip archives. It has a shelf of recent books and remembers your place in each one, one or two pages side by side or continuous scrolling, full screen, table of contents, pop-up footnotes, search, light, paper and dark themes, and built-in help. It works offline. The interface and the help are available in English and Russian: open a book, click “View” and switch the language at the bottom right of the panel.

Download the zip from [Releases](../../releases), unpack and run, no installation needed. The app is not code-signed, so Windows may show a SmartScreen warning on first start. To build it yourself: install [Rust](https://rustup.rs) and Visual Studio Build Tools, then run `cargo build --release -p fb2-book`. License: [MIT](LICENSE).
