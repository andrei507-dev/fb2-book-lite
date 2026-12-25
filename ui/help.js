'use strict';
/* Окно справки. Раздел, имя и версию программы передаёт Rust (app/src/help.rs). */
{
  const box = document.getElementById('page'), list = document.getElementById('topics');
  const { topic, theme, name, version } = window.HELP || {};
  if (name) document.title += ' – ' + name;
  document.querySelector('[data-app]').textContent = name;
  document.querySelector('[data-ver]').textContent = version;
  document.querySelectorAll(MAC ? '.win' : '.mac').forEach(e => e.remove());
  document.querySelectorAll('kbd').forEach(e => e.textContent = keys(e.textContent));
  const parts = [...box.children], tabs = parts.map(s => {
    const b = document.createElement('button');
    b.textContent = s.querySelector('h1').textContent;
    b.onclick = () => window.showTopic(s.id.slice(2));
    list.append(b);
    return b;
  });
  const mark = () => {
    let n = 0;
    parts.forEach((s, i) => { if (s.offsetTop - box.offsetTop <= box.scrollTop + 60) n = i });
    tabs.forEach((b, i) => { b.classList.toggle('on', i === n); b.setAttribute('aria-current', i === n) });
  };
  window.showTopic = (id, theme) => {
    if (theme) document.documentElement.dataset.theme = theme;
    document.getElementById('h-' + id)?.scrollIntoView(); mark(); box.focus({ preventScroll: true }) };
  box.addEventListener('scroll', mark);
  addEventListener('resize', mark);
  addEventListener('keydown', e => {
    if (e.key === 'Escape') window.__TAURI__.core.invoke('close_help');
    if (e.key === 'F1' || e.key === 'F5' || (MAC ? e.metaKey : e.ctrlKey) && e.code === 'KeyR') e.preventDefault();
  });
  addEventListener('contextmenu', e => { if (getSelection().isCollapsed) e.preventDefault() });
  window.showTopic(topic || 'start', theme);
}
