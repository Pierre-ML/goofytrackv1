// 2.30, screens laid out as in the Figma design, where the layout needs more than CSS (apex-theme.css does the rest):
// - Settings: a list of the categories on the left (one per section title of the settings); a click scrolls to it,
//   and the one in view is lit while scrolling.
// - Patch notes: the versions in a list on the left, the notes of the one picked on the right.
(() => {
  'use strict';

  // ---------------------------------------------------------------- settings: the categories on the left
  function settingsNav(menu) {
    const container = menu.querySelector(':scope > .container');
    if (!container) return;
    const titles = [...container.querySelectorAll(':scope > h2')];
    let nav = menu.querySelector(':scope > .apex-settings-nav');
    const key = titles.map(h => h.textContent.trim()).join('|');
    if (nav && nav.dataset.key === key) return;
    if (!nav) {
      nav = document.createElement('nav');
      nav.className = 'apex-settings-nav';
      menu.appendChild(nav);
      container.addEventListener('scroll', () => light(menu), { passive: true });
    }
    nav.dataset.key = key;
    nav.textContent = '';
    titles.forEach((h, i) => {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'apex-settings-tab' + (i === 0 ? ' selected' : '');
      b.textContent = h.textContent.trim();
      b.addEventListener('click', () => {
        container.scrollTo({ top: offset(container, h) - 8, behavior: 'smooth' });
        nav.querySelectorAll('.apex-settings-tab').forEach(x => x.classList.toggle('selected', x === b));
      });
      nav.appendChild(b);
    });
  }
  // where a title is in the scrolled panel, whatever the panel's position
  const offset = (container, h) => h.getBoundingClientRect().top - container.getBoundingClientRect().top + container.scrollTop;
  function light(menu) {
    const container = menu.querySelector(':scope > .container'), nav = menu.querySelector(':scope > .apex-settings-nav');
    if (!container || !nav) return;
    const titles = [...container.querySelectorAll(':scope > h2')];
    let current = 0;
    titles.forEach((h, i) => { if (offset(container, h) <= container.scrollTop + 40) current = i; });
    if (container.scrollTop + container.clientHeight >= container.scrollHeight - 4) current = titles.length - 1;
    [...nav.children].forEach((b, i) => b.classList.toggle('selected', i === current));
  }

  // ---------------------------------------------------------------- patch notes: the versions on the left
  function notesNav(notes) {
    const list = notes.querySelector('.panel > .list'), panel = notes.querySelector('.panel');
    if (!list || !panel) return;
    const versions = [...list.querySelectorAll(':scope > details')];
    if (!versions.length || panel.querySelector(':scope > .apex-notes-nav')?.childElementCount === versions.length) return;
    panel.querySelector(':scope > .apex-notes-nav')?.remove();
    const nav = document.createElement('nav');
    nav.className = 'apex-notes-nav';
    const pick = d => {
      versions.forEach(x => { x.open = x === d; });
      [...nav.children].forEach((b, i) => b.classList.toggle('selected', versions[i] === d));
      list.scrollTop = 0;
    };
    versions.forEach(d => {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'apex-notes-tab';
      const v = d.querySelector('summary .version'), t = d.querySelector('summary .title');
      b.appendChild(document.createElement('b')).textContent = v ? v.textContent : '';
      b.appendChild(document.createElement('span')).textContent = t ? t.textContent : '';
      b.addEventListener('click', () => pick(d));
      nav.appendChild(b);
    });
    panel.classList.add('apex-notes-split');
    panel.appendChild(nav);
    pick(versions.find(d => d.open) || versions[0]);
  }

  const watch = new MutationObserver(() => {
    const menu = document.querySelector('#ui .settings-menu-ui');
    if (menu) settingsNav(menu);
    const notes = document.querySelector('#ui .apex-notes');
    if (notes) notesNav(notes);
  });
  window.addEventListener('DOMContentLoaded', () => {
    const ui = document.getElementById('ui');
    if (ui) watch.observe(ui, { childList: true, subtree: true });
  });
})();
