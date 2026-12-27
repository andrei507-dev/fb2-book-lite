# FB2 Book Lite

Простая читалка книг fb2 для Windows и Mac. Работает без интернета, установка не нужна.

*English summary below.*

![Две страницы рядом и сноска](docs/main.png)

## Что умеет

- **Открывает fb2 и zip** с книгой внутри: кнопкой, двойным щелчком (fb2) или через «Открыть с помощью» (zip).
- **Полка** последних книг. Программа помнит место в каждой книге, даже если файл перенесли или переименовали.
- **Связь с Сортировщиком.** Если на компьютере есть [Сортировщик](https://github.com/andrei507-dev/the-sorter) (версия 1.20 и новее), щелчок по автору на полке открывает в нём поиск книг этого автора. Сортировщик нужно один раз запустить.
- **Листание** страницами или прокруткой, оглавление, обложка, сноски по щелчку, поиск.
- **Две страницы рядом** и режим **на весь экран** с тонкой полоской прогресса.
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

На Mac вместо Ctrl клавиша ⌘. Две страницы: ⌘2, на весь экран: ⌃⌘F, справка: ⌘/.

## Как установить

### Windows

1. Скачайте `FB2-Book-Lite-….zip` (без «mac» в названии) в разделе [Releases](../../releases).
2. Распакуйте `FB2 Book Lite.exe` в любую папку и запустите. Установка не нужна.
3. Чтобы книги fb2 открывались двойным щелчком, нажмите «Да, настроить» внизу полки и подтвердите выбор в окне Windows.

Нужна Windows 10 или 11. Программа не подписана сертификатом, поэтому при первом запуске Windows может показать синее окно «Система Windows защитила ваш компьютер». Нажмите «Подробнее» и «Выполнить в любом случае».

В Windows 10 иногда не хватает компонента [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/), его можно бесплатно поставить с сайта Microsoft.

### Mac

1. Скачайте `FB2-Book-Lite-…-mac.zip` в разделе [Releases](../../releases).
2. Распакуйте и перенесите `FB2 Book Lite` в папку «Программы».
3. Запустите. Программа не проверена компанией Apple, поэтому в первый раз Mac её остановит. Закройте сообщение, откройте «Системные настройки», «Конфиденциальность и безопасность», внизу нажмите «Всё равно открыть» ([как это сделать](https://support.apple.com/ru-ru/102445)). Дальше она запускается как обычно.

Нужна macOS 12 или новее, подходят процессоры Apple и Intel. Файлы fb2 открываются двойным щелчком без настройки, если их не открывает другая программа.

## Чего пока нет

- Закладок и заметок.
- Других форматов: epub, txt и pdf не открываются.
- Версии для Linux.

## Что где лежит

- `core` – чтение книг и память о месте. От окна не зависит, поэтому этой частью сможет пользоваться и другая программа.
- `app` – программа на Tauri: окна, файлы, двойной щелчок. Только для Mac: `tauri.macos.conf.json` и `src/mac.rs`.
- `ui` – само окно: `index.html`, `style.css`, `app.js`, справка `help.html` и английские тексты `en.js`, `help_en.html`. Сборщик не нужен.

## Сборка

В Windows нужны [Rust](https://rustup.rs) и Visual Studio Build Tools.

```powershell
cargo test
cargo build --release -p fb2-book
```

Готовая программа: `target\release\fb2-book.exe`. Она переименовывается в `FB2 Book Lite.exe`.

На Mac нужны Rust, Node.js и инструменты Xcode (`xcode-select --install`). Программа появится в `target/release/bundle/macos`.

```bash
cd app && npx @tauri-apps/cli@2 build --bundles app
```

По кнопке «Run workflow» на вкладке Actions GitHub сам проверяет и собирает программу и кладёт её в Releases. То же происходит при отправке метки версии вида `v1.2.0` (`.github/workflows/build.yml`).

## Как устроено

- Первое название программы: FB2 Reader Lite. От него остались внутренние имена `ru.fb2lite.reader` и `FB2ReaderLite.fb2`. Их не меняйте, иначе пропадут полка и двойной щелчок.
- Полка, место в книгах и настройки лежат в `%APPDATA%\ru.fb2lite.reader\shelf.json`, на Mac в `~/Library/Application Support/ru.fb2lite.reader`, обложки рядом в папке `covers`.
- Книга узнаётся по содержимому (`file::id`), а если файл правили, то по пути. Место хранится как номер абзаца `b` и номер буквы в нём `o`, поэтому не зависит от окна и шрифта.
- Книга делится на части (`parts` в `core/src/book.rs`), и окно верстает их по одной. Целиком большая книга верстается почти минуту.
- Основа взята из режима «Просмотр» программы [FB2 Maker Lite](https://github.com/andrei507-dev/fb2-maker-lite).
- Какой раздел справки открыть, решает `TOPICS` в `ui/app.js`.

## Авторы

Идея, проверка и все решения: andrei507-dev. Код написан вместе с Claude (Anthropic).

Лицензия [MIT](LICENSE): программу можно использовать, менять и передавать дальше, сохраняя имя автора.

---

## English summary

FB2 Book Lite is a small Windows and Mac reader for fb2 e-books, also inside zip archives. It has a shelf of recent books and remembers your place in each one, one or two pages side by side or continuous scrolling, full screen, table of contents, pop-up footnotes, search, light, paper and dark themes, and built-in help. If you have [The Sorter](https://github.com/andrei507-dev/the-sorter), click an author on the shelf to find their books there. It works offline. The interface and the help are available in English and Russian: open a book, click “View” and switch the language at the bottom right of the panel.

Download the zip from [Releases](../../releases), unpack and run, no installation needed. The app is not code-signed, so Windows may show a SmartScreen warning on first start, and macOS asks you to allow it under System Settings, Privacy & Security, [Open Anyway](https://support.apple.com/en-us/102445). The Mac build needs macOS 12 or later and runs on Apple and Intel processors. To build it yourself: install [Rust](https://rustup.rs) and Visual Studio Build Tools, then run `cargo build --release -p fb2-book`. License: [MIT](LICENSE).
