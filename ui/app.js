'use strict';
const inv = window.__TAURI__.core.invoke, $ = id => document.getElementById(id);
const url = path => window.__TAURI__.core.convertFileSrc(path, 'book');
const el = (t, c, ...k) => { const e = document.createElement(t); if (c) e.className = c; e.append(...k); return e };
const ic = n => { const t = document.createElement('template'); t.innerHTML = `<svg class="i" viewBox="0 0 24 24" aria-hidden="true"><use href="#i-${n}"/></svg>`; return t.content.firstChild };
const clamp = (v, a, b) => Math.max(a, Math.min(v, b));

/* ---------- язык ---------- */
// Русская надпись служит ключом, английские лежат в en.js.
let LANG = 'ru';
const L = s => LANG === 'en' ? EN[s] ?? s : s;
const F = (s, ...a) => L(s).replace(/\{(\d)\}/g, (_, n) => a[n]);
/** Сообщение из Rust: там текст всегда русский. */
const R = s => {
  s = String(s);
  if (LANG !== 'en') return s;
  for (const [re, to] of EN_MSG) if (re.test(s)) return s.replace(re, to);
  return L(s);
};
// Надписи из index.html запоминаются один раз, пока окно ещё пустое.
const marks = [], RU = /[А-Яа-яЁё]/;
for (const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT); w.nextNode();) {
  const n = w.currentNode, s = n.data.trim();
  if (RU.test(s)) marks.push([v => n.data = n.data.replace(n.data.trim(), () => v), s]);
}
for (const a of ['title', 'aria-label'])
  document.querySelectorAll(`[${a}]`).forEach(e => { const s = e.getAttribute(a); if (RU.test(s)) marks.push([v => e.setAttribute(a, v), s]) });
function words() {
  document.documentElement.lang = LANG;
  marks.forEach(([put, s]) => put(keys(L(s))));
  $('lang').textContent = LANG === 'en' ? 'Русский' : 'English';
  $('lang').title = LANG === 'en' ? 'Переключить на русский' : 'Switch to English';
  $('lang').lang = LANG === 'en' ? 'ru' : 'en';
  return inv('set_lang', { en: LANG === 'en' });
}
$('lang').onclick = () => {
  S.lang = LANG = LANG === 'en' ? 'ru' : 'en';
  $('toast').hidden = true;
  keep(); words(); look();
  $('toc').firstChild.textContent = L(B.toc[0].t);
  if (open_ === 'find') find();
  shown();
};

/* ---------- настройки ---------- */
const FONTS = MAC ? [['Georgia', 'Georgia, serif'], ['Palatino', 'Palatino, Georgia, serif'], ['Times New Roman', '"Times New Roman", Times, serif'], ['Helvetica Neue', '"Helvetica Neue", system-ui, sans-serif'], ['Verdana', 'Verdana, Geneva, sans-serif']] : [['Georgia', 'Georgia, "Times New Roman", serif'], ['Cambria', 'Cambria, Georgia, serif'], ['Times New Roman', '"Times New Roman", Times, serif'], ['Segoe UI', '"Segoe UI", system-ui, sans-serif'], ['Verdana', 'Verdana, Geneva, sans-serif']];
const THEMES = { light: 'Светлая', paper: 'Бумага', dark: 'Тёмная' };
const S = { theme: 'light', mode: 'pages', font: 'Georgia', fs: 19, lw: 34, two: false, toc: false, noAsk: false, lang: '' };
const GAP = 80;
let appName = '', ask = false;
const keep = () => inv('save_settings', { settings: S });

function look() {
  document.documentElement.dataset.theme = S.theme;
  $('theme').lastChild.textContent = L(THEMES[S.theme]);
  document.querySelectorAll('[data-theme-set]').forEach(b => b.setAttribute('aria-pressed', b.dataset.themeSet === S.theme));
  document.querySelectorAll('[data-mode]').forEach(b => b.setAttribute('aria-pressed', b.dataset.mode === S.mode));
  [...$('fonts').children].forEach(b => b.setAttribute('aria-pressed', b.textContent === S.font));
  $('bTwo').setAttribute('aria-pressed', S.two); $('bTwo').disabled = S.mode !== 'pages';
  $('fs').textContent = S.fs;
  $('lw').value = S.lw;
}
/** Меняет настройку. Книга перевёрстывается, а место остаётся тем же. */
function set(k, v) {
  if (S[k] === v) return;
  S[k] = v;
  keep(); look();
  if (k !== 'theme') layout();
}
const size = d => set('fs', clamp(S.fs + d, 13, 40));

/* ---------- сообщения ---------- */
let toastT;
function say(t, act = 'Понятно', f) {
  $('toast').firstChild.textContent = t; $('toast').hidden = false;
  $('toast').lastChild.textContent = L(act);
  $('toast').lastChild.onclick = () => { $('toast').hidden = true; f?.() };
  clearTimeout(toastT); toastT = setTimeout(() => $('toast').hidden = true, 9000);
}

/* ---------- полка ---------- */
const DAY = 864e5;
function when(sec) {
  const d = new Date(sec * 1000), now = new Date(), n = Math.round((new Date(now).setHours(0, 0, 0, 0) - new Date(d).setHours(0, 0, 0, 0)) / DAY);
  return n <= 0 ? L('сегодня') : n === 1 ? L('вчера') : d.toLocaleDateString(LANG, { day: 'numeric', month: 'long', ...(d.getFullYear() === now.getFullYear() ? {} : { year: 'numeric' }) }).replace(/ г\.$/, '');
}
function cover(b) {
  const box = el('span', 'pic'), i = el('img');
  // Нет обложки: вместо неё название.
  i.onerror = () => box.replaceChildren(el('span', 'plain', named(b.title)));
  i.alt = ''; i.src = url('cover/' + b.id);
  box.append(i);
  return box;
}
const named = t => t === 'Без названия' ? L(t) : t;
const meter = p => { const m = el('span', 'meter', el('i')); m.style.display = 'block'; m.firstChild.style.width = p + '%'; return m };
const openCard = b => b.lost ? locate(b) : open(b.path);
async function locate(b) {
  const p = await inv('pick_open');
  if (p) open(p, b.id);
}
/** Авторы ссылками на Сортировщик. */
const authors = (b, tag) => el(tag, 'who', ...b.author.split(', ').map(name => {
  const a = el('button', '', name);
  a.title = L('Найти книги автора в Сортировщике');
  a.onclick = () => inv('find_author', { name }).catch(e => say(F('Сортировщик не открылся: {0}', L(String(e)))));
  return a;
}));
async function shelf() {
  if (B) { flush(); closeNote() }
  if (full) fullScreen(false);
  const [l, sorter] = await Promise.all([inv('shelf'), inv('has_sorter')]), first = l[0];
  $('read').hidden = true; $('home').hidden = false;
  document.title = appName; title(appName);
  $('now').hidden = $('last').hidden = !first;
  $('none').hidden = !!first;
  $('ask').hidden = !ask || S.noAsk;
  if (first) {
    const go = el('button', 'go', first.lost ? L('Указать, где файл') : L('Читать дальше'));
    go.onclick = () => openCard(first);
    const info = el('div', 'far', el('p', '', first.lost ? L('Файл перенесли') : first.chapter === 'Обложка и описание' ? L('Обложка и описание') : first.chapter), meter(first.pct), el('p', '', first.pct >= 100 ? L('Прочитана') : F('Прочитано {0} %', first.pct)));
    $('now').replaceChildren(cover(first), el('div', '', el('h1', '', named(first.title)), sorter && first.author ? authors(first, 'p') : el('p', '', first.author)), info, go);
    $('lastT').textContent = l.length < 2 ? L('Здесь встанут другие книги, которые вы откроете') : L('Последние книги');
    go.focus({ preventScroll: true });
  }
  $('grid').replaceChildren(...l.slice(1).map(b => {
    const o = el('button', 'open', cover(b), el('b', '', named(b.title)));
    // ссылка внутри кнопки не живёт, поэтому низ карточки тогда отдельно
    const link = sorter && b.author, low = link ? el('div', 'low') : o;
    if (!link) o.append(el('small', '', b.author));
    if (b.lost) low.append(el('small', 'bad', L('Файл перенесли. Указать, где он')));
    else low.append(meter(b.pct), el('small', '', b.pct >= 100 ? F('Прочитана, {0}', when(b.when)) : b.pct ? F('{0} %, {1}', b.pct, when(b.when)) : F('Открыта {0}', when(b.when))));
    o.onclick = () => openCard(b);
    if (link) low.onclick = o.onclick;
    const x = el('button', 'off', ic('x'));
    x.title = L('Убрать с полки'); x.setAttribute('aria-label', F('Убрать с полки: {0}', named(b.title)));
    x.onclick = async () => { await inv('hide', { id: b.id }); shelf() };
    return link ? el('div', 'book', o, authors(b, 'small'), low, x) : el('div', 'book', o, x);
  }));
}
$('clear').onclick = async () => {
  const ids = await inv('clear_shelf');
  await shelf();
  say(L('Полка пуста. Файлы книг и место в каждой из них остались.'), 'Вернуть книги', async () => { await inv('restore_shelf', { ids }); if (!$('home').hidden) shelf() });
};
const title = t => window.__TAURI__.window?.getCurrentWindow().setTitle(t);

/* ---------- книга ---------- */
/** B: открытая книга. blocks: её абзацы по порядку, before: сколько букв до каждого. parts: части книги, каждая начинается с новой страницы. */
let B = null, blocks = [], before = [0], parts = [], busy = false;
/** at: место чтения. part и page: какая часть показана и какая в ней страница. two: рядом видна и следующая страница. */
let at = { b: 0, o: 0 }, part = 0, page = 0, two = false, W = 600, H = 500;
let past = [], last = '';
const view = $('view'), stage = $('stage');

async function open(path, was) {
  if (busy) return;
  busy = true;
  try {
    if (B) flush();
    const r = await inv('open_book', { path, was });
    show(r);
    if (r.book.warnings.length) say(r.book.warnings.map(R).join(' '));
  } catch (e) {
    say(R(e));
    if ($('read').hidden) shelf();
  } finally { busy = false }
}
/** Слова, которые вписала в книгу сама программа. Примечания и комментарии в русской книге остаются русскими. */
function ours(book) {
  if (LANG !== 'en') return;
  const tr = e => { if (EN[e.textContent]) e.textContent = L(e.textContent) };
  view.querySelectorAll('.lost, .front p.name').forEach(tr);
  if (/^(ru|uk|be|$)/i.test(book.lang)) return;
  const mine = ['Примечания', 'Комментарии'];
  view.querySelectorAll('.title p').forEach(e => { if (mine.includes(e.textContent)) tr(e) });
  book.toc.forEach(h => { if (mine.includes(h.t)) h.t = L(h.t) });
}
const pics = e => e.querySelectorAll('img[data-n]').forEach(i => i.src = url(`pic/${B.id}/${i.dataset.n}`));
function show({ book, b, o }) {
  B = book; past = []; last = '';
  $('home').hidden = true; $('read').hidden = false; $('toast').hidden = true;
  closeNote(); clearFind();
  view.lang = book.lang || 'ru';
  parts = book.parts.map(h => { const e = el('div', 'txt'); e.innerHTML = h; const l = e.querySelectorAll('[data-b]'); return { e, from: +l[0].dataset.b, n: l.length, pages: 0 } });
  view.replaceChildren(...parts.map(p => p.e));
  delete book.parts;
  ours(book);
  pics(view);
  blocks = [...view.querySelectorAll('[data-b]')];
  let sum = 0;
  before = blocks.map(e => { const s = sum; sum += e.textContent.length + 1; return s });
  before.push(sum);
  $('bookT').textContent = named(book.title); $('bookA').textContent = book.author;
  title(named(book.title) + ' – ' + appName);
  $('toc').replaceChildren(...book.toc.map((h, i) => {
    const e = el('button', '', i ? h.t : L(h.t));
    e.style.paddingLeft = 10 + Math.min(h.d, 5) * 16 + 'px';
    e.onclick = () => { mark(); go({ b: h.b, o: 0 }) };
    return e;
  }));
  side(S.toc ? 'toc' : '', true);
  at = { b: clamp(b, 0, blocks.length - 1), o };
  layout(true);
}

/* ---------- вёрстка и место ---------- */
const paged = () => S.mode === 'pages';
const partOf = b => { let a = 0, z = parts.length - 1; while (a < z) { const m = (a + z + 1) >> 1; if (parts[m].from <= b) a = m; else z = m - 1 } return a };
let laid = '', countT;
function layout(force) {
  if (!B || $('read').hidden) return;
  const lh = Math.round(S.fs * 1.6);
  const half = Math.floor((stage.clientWidth - 80 - GAP) / 2);
  two = paged() && S.two && half >= S.fs * 11;
  W = Math.round(Math.min(two ? half : stage.clientWidth - 80, S.lw * S.fs * .88));
  H = Math.max(5, Math.floor((stage.clientHeight - 60) / lh)) * lh;
  const key = [W, H, S.fs, S.font, S.mode, two, B.id].join();
  if (key === laid && !force) return;
  laid = key;
  closeNote();
  view.className = paged() ? two ? 'pages two' : 'pages' : 'roll';
  view.style.cssText = `font-family:${FONTS.find(f => f[0] === S.font)?.[1] || FONTS[0][1]};font-size:${S.fs}px;line-height:${lh}px;--ph:${H - lh * 2}px;--w:${W}px;--h:${H}px;--gap:${GAP}px;` + (paged() ? `width:${two ? W * 2 + GAP : W}px;height:${H}px` : '');
  for (const p of parts) {
    p.pages = 0; p.e.classList.remove('on', 'next'); p.e.style.transform = '';
    // Примерная высота части, пока до неё не докрутили. Настоящую браузер посчитает сам.
    p.e.style.setProperty('--guess', Math.round((before[p.from + p.n] - before[p.from]) / (W / (S.fs * .52)) * lh * 1.15 + lh) + 'px');
  }
  part = -1;
  go(at);
  clearTimeout(countT);
  if (paged()) countT = setTimeout(countPages, 60);
}
/** Считает страницы понемногу, чтобы листать можно было сразу. */
function countPages() {
  const until = performance.now() + 12;
  for (const p of parts) {
    if (p.pages) continue;
    measure(p);
    if (performance.now() > until) { countT = setTimeout(countPages, 8); return }
  }
  shown();
}
function measure(p) {
  p.e.classList.add('count');
  p.pages = Math.max(1, Math.round((p.e.scrollWidth + GAP) / (W + GAP)));
  p.e.classList.remove('count');
}
function showPart(n) {
  if (!parts[n].pages) measure(parts[n]);
  if (part === n) return;
  parts[part]?.e.classList.remove('on');
  part = n; parts[n].e.classList.remove('next'); parts[n].e.classList.add('on');
}
/** Соседняя страница: [часть, страница]. За краем книги её нет. */
function near([n, g], d) {
  if (g + d >= 0 && g + d < parts[n].pages) return [n, g + d];
  const p = parts[n + d];
  if (!p) return null;
  if (!p.pages) measure(p);
  return [n + d, d > 0 ? 0 : p.pages - 1];
}
/** Последняя страница на экране: правая, если их две. */
const lastShown = () => two && near([part, page], 1) || [part, page];
/** Ставит на экран страницу page, а рядом следующую, даже если она из другой части. */
function draw() {
  parts[part].e.style.transform = `translateX(${-page * (W + GAP)}px)`;
  view.querySelector('.next')?.classList.remove('next');
  const [n] = lastShown();
  if (n !== part) { parts[n].e.style.transform = `translateX(${W + GAP}px)`; parts[n].e.classList.add('next') }
}
const lastRect = e => { const l = e.getClientRects(); return l[l.length - 1] || e.getBoundingClientRect() };
const firstRect = e => e.getClientRects()[0] || e.getBoundingClientRect();
/** Страница показанной части, на которой лежит прямоугольник, или его высота в прокрутке. */
const pageAt = (r, n = part) => Math.max(0, Math.floor((r.left - parts[n].e.getBoundingClientRect().left + 2) / (W + GAP)));
const topAt = r => r.top - view.getBoundingClientRect().top + view.scrollTop;
const bottom = () => view.scrollHeight - view.clientHeight;

/** Буква с номером o внутри абзаца. */
function letter(e, o) {
  const w = document.createTreeWalker(e, NodeFilter.SHOW_TEXT);
  let n;
  while (n = w.nextNode()) { if (o < n.length) break; o -= n.length }
  if (!n) return null;
  const r = document.createRange();
  r.setStart(n, o); r.setEnd(n, o + 1);
  return r;
}
const letterRect = (e, o) => { const l = letter(e, o)?.getClientRects(); return l?.length ? l[l.length - 1] : null };
const find1 = (a, z, past) => { while (a < z) { const m = (a + z) >> 1; if (past(m)) a = m + 1; else z = m } return a };
/** С какого абзаца и с какой его буквы начинается то, что на экране. */
function here() {
  const top = view.getBoundingClientRect().top;
  const gone = paged() ? r => pageAt(r) < page : r => r.bottom <= top + 4;
  const p = parts[paged() ? part : find1(0, parts.length - 1, i => gone(parts[i].e.getBoundingClientRect()))];
  const b = find1(p.from, p.from + p.n - 1, i => gone(lastRect(blocks[i]))), e = blocks[b];
  if (!gone(firstRect(e)) && (paged() || firstRect(e).top >= top)) return { b, o: 0 };
  return { b, o: find1(0, Math.max(0, e.textContent.length - 1), i => { const r = letterRect(e, i); return r && gone(r) }) };
}
/** Показывает место. Само место при этом не пересчитывается: иначе смена шрифта туда и обратно уводила бы текст. */
function go(p, lift, again) {
  const e = blocks[p.b] || blocks[0], rect = () => p.o ? letterRect(e, p.o) || firstRect(e) : firstRect(e);
  if (paged()) {
    const n = partOf(p.b), r = part >= 0 && lastShown();
    // Найденное слово уже видно на правой странице: разворот не сдвигаем.
    if (!(lift && two && r[0] === n && (r[0] !== part || r[1] !== page) && pageAt(rect(), n) === r[1])) {
      showPart(n); page = clamp(pageAt(rect()), 0, parts[n].pages - 1); draw();
    }
  }
  else {
    // Высота частей уточняется, когда они попадают на экран, поэтому подводим в несколько шагов.
    for (let i = 0, was = -1; i < 6 && view.scrollTop !== was; i++) { was = view.scrollTop; view.scrollTop = p.b || p.o ? topAt(rect()) - (lift ?? (p.o ? 6 : 24)) : 0 }
    own = view.scrollTop;
    if (!again) requestAnimationFrame(() => { if (at === p && !paged() && Math.abs(view.scrollTop - own) < H) go(p, lift, true) });
  }
  at = p;
  shown(); send();
}
/** Где пункт оглавления относительно экрана: раньше, на нём или дальше. */
function side1(h) {
  if (paged()) { const n = partOf(h.b); return n !== part ? n - part : pageAt(firstRect(blocks[h.b])) - page }
  const n = partOf(h.b), r = parts[n].e.getBoundingClientRect(), v = view.getBoundingClientRect();
  // Далёкие части не верстаем ради ответа, который и так ясен.
  if (r.bottom < v.top - v.height) return -1e6;
  if (r.top > v.bottom + v.height) return 1e6;
  const d = Math.min(Math.max(0, h.b ? topAt(firstRect(blocks[h.b])) - 24 : 0), bottom()) - view.scrollTop;
  return Math.abs(d) < 3 ? 0 : d;
}
function chapter() {
  let c = find1(0, B.toc.length, i => B.toc[i].b <= at.b) - 1;
  const low = paged() ? 0 : 60;
  while (c + 1 < B.toc.length && side1(B.toc[c + 1]) <= low) c++;
  return Math.max(0, c);
}
/** Конец текста на экране или уже позади: примечания в счёт не идут. */
function finished() {
  const n = partOf(B.end), r = () => lastRect(blocks[B.end]);
  if (paged()) { const [m, g] = lastShown(); return m > n || m === n && pageAt(r(), n) <= g }
  const p = parts[n].e.getBoundingClientRect(), v = view.getBoundingClientRect();
  return p.top < v.bottom && r().bottom <= v.bottom + 4;
}
let pct = 0, chap = 0;
/** Обновляет подписи и оглавление под то, что на экране. */
function shown() {
  closeNote();
  const all = before[blocks.length], pos = before[at.b] + at.o, end = paged() ? !near(lastShown(), 1) : view.scrollTop >= bottom() - 2;
  chap = chapter();
  pct = finished() ? 100 : clamp(Math.floor(pos / before[B.end + 1] * 100), 0, 99);
  $('where').textContent = chap ? B.toc[chap].t : L(B.toc[0].t);
  const ready = paged() && parts.every(p => p.pages);
  const num = ([n, g]) => parts.slice(0, n).reduce((s, p) => s + p.pages, g + 1);
  if (ready) {
    const a = num([part, page]), z = num(lastShown());
    const all = parts.reduce((s, p) => s + p.pages, 0);
    $('count').textContent = a === z ? F('Страница {0} из {1}', a, all) : F('Страницы {0} из {1}', a + '–' + z, all);
  } else $('count').textContent = F('Прочитано {0} %', pct);
  const mille = end ? 1000 : Math.round(pos / all * 1000);
  if (document.activeElement !== $('seek') || last !== 'seek') $('seek').value = mille;
  $('hair').style.width = mille / 10 + '%';
  const t = $('toc'), on = t.querySelector('.on'), now = t.children[chap];
  if (on !== now) { on?.classList.remove('on'); now.classList.add('on'); now.scrollIntoView({ block: 'nearest' }) }
}
let sendT;
function send() { clearTimeout(sendT); sendT = setTimeout(flush, 150) }
function flush() {
  clearTimeout(sendT);
  if (B) inv('place', { id: B.id, b: at.b, o: at.o, pct, chapter: B.toc[chap].t });
}
/** Читатель сам сдвинул текст: запоминаем новое место. */
function moved() { at = here(); shown(); send() }
let own = -1, rollT;
view.addEventListener('scroll', () => {
  // Прокрутка, которую сделала сама программа, место не меняет.
  if (paged() || !B || Math.abs(view.scrollTop - own) < 2) return;
  own = -1; closeNote();
  clearTimeout(rollT); rollT = setTimeout(moved, 100);
});

/* ---------- управление ---------- */
const settle = () => { if (!paged() && Math.abs(view.scrollTop - own) >= 2) { clearTimeout(rollT); at = here(); own = view.scrollTop } };
/** Перед каждым прыжком запоминаем место, Backspace возвращает на него. Перебор совпадений и движение полосы считаются одним прыжком. */
function mark(kind = '') {
  settle();
  if (!kind || kind !== last) { past.push(at); if (past.length > 100) past.shift() }
  last = kind;
}
function back() {
  settle();
  let p = past.pop();
  while (p && p.b === at.b && p.o === at.o) p = past.pop();
  last = '';
  if (p) go(p);
}
/** Вниз: следующий пункт оглавления. Вверх: начало этой главы, а с начала предыдущий пункт. */
function step(d) {
  settle();
  let i = chapter();
  if (d > 0) { while (i < B.toc.length && side1(B.toc[i]) <= 0) i++ } else { while (i >= 0 && side1(B.toc[i]) >= 0) i-- }
  if (B.toc[i]) { mark(); go({ b: B.toc[i].b, o: 0 }) }
}
function turn(d) {
  last = '';
  if (!paged()) { view.scrollTop += d * (view.clientHeight - S.fs * 3); return }
  // Две страницы листаются разворотом. В начале книги отступаем, сколько есть.
  let to = near(d > 0 ? lastShown() : [part, page], d);
  if (!to) return;
  if (two && d < 0) to = near(to, d) || to;
  showPart(to[0]); page = to[1]; draw();
  moved();
}
let wheelT = 0, wheelE = 0, wheelD = 0;
/** На Mac жест по тачпаду ещё около секунды шлёт события по инерции. Один жест листает один раз, новый узнаётся по паузе или рывку. */
function gesture(e) {
  const d = Math.abs(e.deltaY), fresh = e.timeStamp - wheelE > 120 || d > wheelD * 2 + 8 && e.timeStamp - wheelT > 260;
  wheelE = e.timeStamp; wheelD = d;
  return fresh;
}
stage.addEventListener('wheel', e => {
  if (e.ctrlKey) return e.preventDefault();
  if (!paged() || e.target.closest('.pop') || Math.abs(e.deltaY) < (MAC ? 1 : 4)) return;
  e.preventDefault();
  if (MAC) { if (gesture(e)) { wheelT = e.timeStamp; turn(e.deltaY > 0 ? 1 : -1) } return }
  // Тачпад шлёт десятки мелких событий, а щелчок колеса одно крупное.
  if (e.timeStamp - wheelT < (Math.abs(e.deltaY) < 60 ? 260 : 60)) return;
  wheelT = e.timeStamp;
  turn(e.deltaY > 0 ? 1 : -1);
}, { passive: false });
addEventListener('wheel', e => { if (e.ctrlKey) e.preventDefault() }, { passive: false });
$('seek').oninput = e => {
  const n = +e.target.value / 1000 * before[blocks.length];
  mark('seek');
  const b = clamp(find1(0, blocks.length, i => before[i] <= n) - 1, 0, blocks.length - 1);
  go({ b, o: Math.min(Math.floor(n - before[b]), Math.max(0, blocks[b].textContent.length - 1)) });
};
$('seek').onchange = () => { last = '' };

/* ---------- сноски и ссылки ---------- */
const pop = $('pop');
const closeNote = () => { if (!pop.hidden) { pop.hidden = true; view.querySelector('.lit')?.classList.remove('lit') } };
pop.lastElementChild.onclick = closeNote;
function follow(a) {
  const to = a.dataset.to, text = a.classList.contains('ref') && B.notes[to];
  if (!text) {
    if (B.ids[to] == null) return say(L('В файле нет места, на которое ведёт эта ссылка.'));
    mark(); return go({ b: B.ids[to], o: 0 });
  }
  const from = pop.contains(a) ? pop : a, r = from.getBoundingClientRect(), o = stage.getBoundingClientRect();
  const copy = document.createElement('template');
  copy.innerHTML = text; pics(copy.content);
  closeNote();
  pop.firstElementChild.replaceChildren(copy.content);
  if (view.contains(a)) a.classList.add('lit');
  pop.hidden = false; pop.firstElementChild.scrollTop = 0;
  pop.style.left = clamp(r.left - o.left - (from === pop ? 0 : 60), 10, o.width - pop.offsetWidth - 14) + 'px';
  const under = (from === pop ? r.top : r.bottom + 8) - o.top;
  pop.style.top = (under + pop.offsetHeight < o.height - 8 ? under : Math.max(8, r.top - o.top - pop.offsetHeight - 8)) + 'px';
}
stage.addEventListener('click', e => {
  const a = e.target.closest('[data-to]');
  if (a) return follow(a);
  if (!pop.contains(e.target)) closeNote();
});

/* ---------- панели ---------- */
let open_ = '';
function side(n, start) {
  open_ = n;
  $('pToc').hidden = n !== 'toc'; $('pFind').hidden = n !== 'find';
  $('bToc').setAttribute('aria-pressed', n === 'toc'); $('bFind').setAttribute('aria-pressed', n === 'find');
  if (n !== 'find') paint([]); else { $('q').focus(); $('q').select(); find() }
  if (start) return;
  if (S.toc !== (n === 'toc')) { S.toc = n === 'toc'; keep() }
  layout();
  if (n === 'toc') $('toc').querySelector('.on')?.scrollIntoView({ block: 'center' });
}
// В узком окне двум панелям сразу не хватает места.
const tight = () => innerWidth < 1000;
const toggle = n => { if (tight() && open_ !== n && !$('pLook').hidden) lookPanel(false); side(open_ === n ? '' : n) };
function lookPanel(on = $('pLook').hidden) { if (on && open_ && tight()) side(''); $('pLook').hidden = !on; $('bLook').setAttribute('aria-pressed', on); layout() }
$('bToc').onclick = () => toggle('toc');
$('bFind').onclick = $('findX').onclick = () => toggle('find');
$('bLook').onclick = () => lookPanel();
$('lookX').onclick = () => lookPanel(false);
$('fsm').onclick = () => size(-1);
$('fsp').onclick = () => size(1);
$('lw').oninput = e => set('lw', +e.target.value);
document.querySelectorAll('[data-theme-set]').forEach(b => b.onclick = () => set('theme', b.dataset.themeSet));
document.querySelectorAll('[data-mode]').forEach(b => b.onclick = () => { settle(); set('mode', b.dataset.mode) });
$('fonts').append(...FONTS.map(([n, f]) => { const b = el('button', '', n); b.style.fontFamily = f; b.onclick = () => set('font', n); return b }));
$('theme').onclick = () => { const k = Object.keys(THEMES); set('theme', k[(k.indexOf(S.theme) + 1) % k.length]) };

/* ---------- две страницы и весь экран ---------- */
const twoPages = () => { if (!paged()) return say(L('Две страницы рядом видны только при листании страницами. Его можно включить в окошке «Вид».')); set('two', !S.two); if (S.two && !two) say(L('Для двух страниц здесь мало места. Расширьте окно, закройте панель или уменьшите буквы.')) };
$('bTwo').onclick = twoPages;
let full = false;
const read = $('read'), bars = (top, low) => { read.classList.toggle('top', top); read.classList.toggle('low', low) };
/** На весь экран: остаётся только текст. Кнопки и полоса выезжают, когда мышь у верхнего или нижнего края. */
function bare(on) {
  full = on;
  document.activeElement?.blur();
  bars(false, false);
  read.classList.toggle('full', on); $('bFull').setAttribute('aria-pressed', on);
}
async function fullScreen(on = !full) {
  bare(on);
  try { await window.__TAURI__.window.getCurrentWindow().setFullscreen(on) } catch (e) { say(F('Не получилось: {0}', e)) }
}
$('bFull').onclick = () => fullScreen();
// На Mac весь экран включают и зелёной кнопкой окна, мимо программы.
// Окно меняет размер с анимацией, поэтому проверяем и сразу, и когда она закончится.
let wasFull = false, fullT = [];
async function checkFull() {
  const on = await window.__TAURI__.window.getCurrentWindow().isFullscreen();
  if (on === wasFull) return;
  wasFull = on;
  if (!$('read').hidden && full !== on) bare(on);
}
if (MAC) addEventListener('resize', () => { fullT.forEach(clearTimeout); fullT = [0, 300, 1200].map(ms => setTimeout(checkFull, ms)) });
addEventListener('mousemove', e => {
  if (!full || e.buttons) return;
  const c = read.classList, y = e.clientY;
  bars(y < (c.contains('top') ? 64 : 4), y > innerHeight - (c.contains('low') ? 56 : 4));
});
/** Esc закрывает по одному: сноску, панели, весь экран, две страницы, книгу. Из программы он не выходит. */
function escape() {
  if (!pop.hidden) closeNote();
  else if (!$('toast').hidden) $('toast').hidden = true;
  else if ($('read').hidden) return;
  else if (open_ || !$('pLook').hidden) { if (open_) side(''); lookPanel(false) }
  else if (full) fullScreen(false);
  else if (two) set('two', false);
  else shelf();
}

/* ---------- поиск ---------- */
// Большие и маленькие буквы, е и ё, обычный и неразрывный пробел не различаются. Длина строки при этом не меняется.
const plain = s => [...s].map(c => { const l = c.toLowerCase(); return l === 'ё' ? 'е' : c === '\u00a0' ? ' ' : l.length === c.length ? l : c }).join('');
let texts = null, hits = [], hit = 0, qT;
const MAX = 300;
const clearFind = () => { texts = null; hits = []; $('q').value = ''; $('hits').replaceChildren(); $('cnt').hidden = true; paint([]) };
/** Подсветка не меняет саму страницу, поэтому текст от неё не сдвигается. */
function paint(l, cur) {
  if (!window.Highlight) return;
  const range = h => { const r = document.createRange(), a = letter(blocks[h.b], h.o), z = letter(blocks[h.b], h.o + h.n - 1); if (!a || !z) return null; r.setStart(a.startContainer, a.startOffset); r.setEnd(z.endContainer, z.endOffset); return r };
  CSS.highlights.set('hit', new Highlight(...l.map(range).filter(Boolean)));
  CSS.highlights.set('cur', new Highlight(...[cur && range(cur)].filter(Boolean)));
}
function find() {
  const q = plain($('q').value.trim());
  $('cnt').hidden = !q;
  hits = [];
  if (q) {
    texts ||= blocks.map(e => plain(e.textContent));
    texts.forEach((t, b) => { for (let o = t.indexOf(q); o >= 0; o = t.indexOf(q, o + q.length)) hits.push({ b, o, n: q.length }) });
  }
  // Начинаем с ближайшего совпадения от места чтения, а не с начала книги.
  hit = Math.max(0, hits.findIndex(h => h.b > at.b || h.b === at.b && h.o >= at.o));
  let c = 0;
  $('hits').replaceChildren(...hits.slice(0, MAX).map((h, i) => {
    while (c + 1 < B.toc.length && B.toc[c + 1].b <= h.b) c++;
    const t = blocks[h.b].textContent, from = h.o > 30 ? t.indexOf(' ', h.o - 30) + 1 : 0, a = from > h.o ? h.o : from;
    const e = el('button', '', el('small', '', c ? B.toc[c].t : L(B.toc[0].t)), (a ? '…' : '') + t.slice(a, h.o), el('mark', '', t.slice(h.o, h.o + h.n)), t.slice(h.o + h.n, h.o + h.n + 40) + (t.length > h.o + h.n + 40 ? '…' : ''));
    e.onclick = () => toHit(i);
    return e;
  }), ...(hits.length > MAX ? [el('p', 'more', F('Показаны первые {0}. Остальные листайте стрелками выше.', MAX))] : []));
  count();
  paint(hits.slice(0, 5000));
}
function count(on) {
  $('found').textContent = hits.length ? (on ? F('{0} из {1}', hit + 1, hits.length) : F('Найдено: {0}', hits.length)) : L('Ничего не найдено');
  $('hitP').disabled = $('hitN').disabled = !hits.length;
  $('hits').querySelector('.on')?.classList.remove('on');
  const e = on && hit < MAX && $('hits').children[hit];
  if (e) { e.classList.add('on'); e.scrollIntoView({ block: 'nearest' }) }
}
let started = false;
function toHit(i) {
  if (!hits.length) return;
  hit = (i + hits.length) % hits.length; started = true;
  const h = hits[hit];
  mark('hit');
  go({ b: h.b, o: h.o }, view.clientHeight / 3);
  count(true); paint(hits.slice(0, 5000), h);
}
const nextHit = d => toHit(started ? hit + d : d > 0 ? hit : hit - 1);
$('q').oninput = () => { clearTimeout(qT); qT = setTimeout(() => { started = false; find() }, 180) };
$('q').onkeydown = e => { if (e.key === 'Enter') { e.preventDefault(); if (qT) { clearTimeout(qT); qT = 0; if (!started) find() } nextHit(e.shiftKey ? -1 : 1) } };
$('hitN').onclick = () => nextHit(1);
$('hitP').onclick = () => nextHit(-1);

/* ---------- справка ---------- */
// Какой раздел справки относится к месту, где сейчас пользователь.
const TOPICS = { home: 'shelf', none: 'start', about: 'about', note: 'notes', look: 'look', toc: 'toc', find: 'find', read: 'read' };
const help = p => inv('open_help', { topic: TOPICS[p], theme: S.theme }).catch(e => say(F('Справка не открылась: {0}', e)));
const place = () => $('read').hidden ? $('none').hidden ? 'home' : 'none' : !pop.hidden ? 'note' : !$('pLook').hidden ? 'look' : open_ || 'read';

/* ---------- общее ---------- */
async function pick() { const p = await inv('pick_open'); if (p) open(p) }
const DO = { open: pick, shelf, help: () => help(place()), about: () => help('about') };
document.querySelectorAll('[data-do]').forEach(b => b.onclick = () => DO[b.dataset.do]());
$('yes').onclick = async () => { try { await inv('associate'); ask = false; $('ask').hidden = true } catch (e) { say(F('Не получилось: {0}', e)) } };
$('no').onclick = () => { S.noAsk = true; keep(); $('ask').hidden = true };
addEventListener('keydown', e => {
  const k = e.key, c = e.code, ctrl = MAC ? e.metaKey : e.ctrlKey, stop = f => { e.preventDefault(); f() }, t = e.target;
  if (k === 'F1') return stop(() => e.repeat || DO.help());
  // Обновление страницы, печать и масштаб для программы бессмысленны.
  if (k === 'F5' || k === 'F3' || k === 'F7' || ctrl && ['KeyR', 'KeyP', 'KeyG', 'Digit0'].includes(c)) return e.preventDefault();
  if (MAC && ctrl && c === 'Slash') return stop(() => e.repeat || DO.help());
  if (ctrl && c === 'KeyO') return stop(pick);
  // Удержание Esc не должно закрывать всё подряд.
  if (k === 'Escape') return stop(() => e.repeat || escape());
  if (k === 'F9' || MAC && ctrl && c === 'Digit2') return stop(() => e.repeat || $('read').hidden || twoPages());
  if (k === 'F11' || MAC && ctrl && e.ctrlKey && c === 'KeyF') return stop(() => e.repeat || $('read').hidden || fullScreen());
  if ($('read').hidden || e.altKey) return;
  if (ctrl) {
    if (c === 'KeyF') stop(() => open_ === 'find' ? ($('q').focus(), $('q').select()) : toggle('find'));
    else if (c === 'KeyT') stop(() => toggle('toc'));
    else if (k === '+' || k === '=') stop(() => size(1));
    else if (k === '-') stop(() => size(-1));
    return;
  }
  if (t.tagName === 'INPUT' && t.id !== 'seek' || e.shiftKey) return;
  if (k === 'Enter' && t.dataset.to) return stop(() => follow(t));
  const f = { ArrowRight: () => turn(1), PageDown: () => turn(1), ArrowLeft: () => turn(-1), PageUp: () => turn(-1), ArrowDown: () => step(1), ArrowUp: () => step(-1), Backspace: back, Home: () => { mark(); go({ b: 0, o: 0 }) }, End: () => { mark(); go({ b: B.end, o: 0 }) } }[k];
  if (f) stop(f);
  // Пробел пока ничего не делает: он оставлен для чтения вслух.
  else if (k === ' ' && t.tagName !== 'BUTTON') e.preventDefault();
});
addEventListener('contextmenu', e => { if (!e.target.closest('input') && getSelection().isCollapsed) e.preventDefault() });
let sizeT;
new ResizeObserver(() => { clearTimeout(sizeT); sizeT = setTimeout(layout, 60) }).observe(stage);

(async () => {
  // Книгу могут прислать, пока окно ещё готовится.
  let first = '', ready = false;
  await window.__TAURI__.event.listen('open-file', e => { if (ready) open(e.payload); else first = e.payload });
  const s = await inv('start');
  Object.assign(S, s.settings); appName = s.name; ask = s.ask;
  if (!THEMES[S.theme]) S.theme = 'light';
  // Язык новичка берётся из системы. Кто пользовался программой до появления английского, остаётся на русском.
  LANG = S.lang || (s.settings || (await inv('shelf')).length || (navigator.languages || [navigator.language]).some(l => /^(ru|uk|be|kk)/i.test(l)) ? 'ru' : 'en');
  if (!S.lang) { S.lang = LANG; keep() }
  await words();
  look();
  ready = true; first ||= s.file;
  if (first) await open(first); else await shelf();
})();
