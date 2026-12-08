// The home screen of 2.30 ("Pit Wall TV", the Figma design): the menu becomes a list on the left (apex-theme.css),
// and a column on the right shows what is going on: the tournament running, the friends online, and the music's
// "Now playing" player (apex-music.js builds it; it is moved into the column, at its foot).
// A bar runs across the top: the profile (apex-account.js) on the left; on the right the rankings (apex-rankings.js),
// the Goofy Coins (apex-economy.js), the friends and the settings (the game's own button, clicked for it). Each
// module still makes its own element: this one only moves them into the bar. Quit is the last entry of the list.
(() => {
  'use strict';

  const french = () => String(window.apexLanguage || navigator.language || '').toLowerCase().startsWith('fr');
  const tr = (fr, en) => (french() ? fr : en);
  const SERVER = () => String(window.GOOFY_SERVER || 'https://goofytrack.onrender.com/');
  const el = (parent, tag, cls, text) => {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    if (parent) parent.appendChild(e);
    return e;
  };
  const svg = (parent, path, cls = 'icon') => {
    const s = el(parent, 'span', cls);
    s.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${path}</svg>`;
    return s;
  };
  const ICON = {
    prev: '<path d="M6 5h2v14H6z" fill="currentColor"/><path d="M20 5L9 12l11 7z" fill="currentColor"/>',
    next: '<path d="M16 5h2v14h-2z" fill="currentColor"/><path d="M4 5l11 7-11 7z" fill="currentColor"/>',
    play: '<path d="M7 4l13 8-13 8z" fill="currentColor"/>',
    pause: '<rect x="6" y="5" width="4" height="14" rx="1" fill="currentColor"/><rect x="14" y="5" width="4" height="14" rx="1" fill="currentColor"/>',
    volume: '<path d="M4 9v6h4l5 4V5L8 9z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="M16 9a4 4 0 0 1 0 6" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>',
    mute: '<path d="M4 9v6h4l5 4V5L8 9z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="M17 9l4 6M21 9l-4 6" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>',
    shuffle: '<path d="M16 3h5v5M4 20L21 3M21 16v5h-5M15 15l6 6M4 4l5 5" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>',
    people: '<circle cx="9" cy="8" r="3.5" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M2.5 20c.6-3.6 3.2-5.5 6.5-5.5s5.9 1.9 6.5 5.5" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/><path d="M15.5 4.8a3.5 3.5 0 0 1 0 6.4M18 14.8c2 .7 3.2 2.4 3.5 5.2" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>',
    chevron: '<path d="M6 9l6 6 6-6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>',
    note: '<path d="M9 18V5l11-2v13" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/><circle cx="6" cy="18" r="3" fill="none" stroke="currentColor" stroke-width="1.9"/><circle cx="17" cy="16" r="3" fill="none" stroke="currentColor" stroke-width="1.9"/>',
  };

  // ---------------------------------------------------------------- the column: tournament, friends, player
  const remaining = ms => {
    const m = Math.max(0, Math.floor(ms / 60000)), d = Math.floor(m / 1440), h = Math.floor((m % 1440) / 60);
    return d > 0 ? `${d} j ${String(h).padStart(2, '0')} h` : h > 0 ? `${h} h ${String(m % 60).padStart(2, '0')}` : `${m % 60} min`;
  };
  const formatTime = ms => { const s = ms / 1000; return `${Math.floor(s / 60)}:${(s % 60).toFixed(3).padStart(6, '0')}`; };
  let side = null, tournaments = null, friends = null;
  function panel(parent, title, colour, right) {
    const p = el(parent, 'section', 'panel');
    const h = el(p, 'div', 'head');
    const t = el(h, 'div', 'title');
    el(t, 'span', 'mark').style.background = colour;
    el(t, 'span', null, title);
    if (right) h.appendChild(right);
    return p;
  }
  function renderSide() {
    if (side == null || !side.isConnected) return;
    side.querySelectorAll(':scope > .panel').forEach(p => p.remove());
    // the tournament ending first
    const t = tournaments?.find(x => !x.done);
    if (t) {
      const live = el(null, 'span', 'live', 'LIVE');
      const p = panel(side, tr('TOURNOI EN COURS', 'TOURNAMENT ON'), 'var(--apx-accent)', live);
      el(p, 'div', 'big', t.trackName);
      el(p, 'div', 'sub', tr(`Tournoi chrono · fin dans ${remaining(Date.parse(t.end) - Date.now())}`, `Time trial · ends in ${remaining(Date.parse(t.end) - Date.now())}`));
      const rows = el(p, 'div', 'rows');
      t.entries.slice(0, 3).forEach((e, n) => {
        const r = el(rows, 'div', 'row' + (t.self?.position === n + 1 ? ' self' : ''));
        el(r, 'span', 'pos', String(n + 1));
        el(r, 'span', 'name', String(e.nickname).toUpperCase());
        el(r, 'span', 'time' + (n === 0 ? ' best' : ''), n === 0 ? formatTime(e.frames) : '+' + ((e.frames - t.entries[0].frames) / 1000).toFixed(3));
      });
      if (!t.entries.length) el(rows, 'div', 'sub', tr('Pas encore de temps : à toi de jouer.', 'No time yet: your turn.'));
      const go = el(p, 'button', 'wide', tr('VOIR LE TOURNOI', 'SEE THE TOURNAMENT'));
      go.addEventListener('click', () => window.ApexTournament?.open?.());
    }
    // the friends online
    if (friends) {
      const on = friends.filter(f => f.online);
      const p = panel(side, tr('AMIS EN LIGNE', 'FRIENDS ONLINE'), '#4ff0a1', el(null, 'span', 'count', `${on.length} / ${friends.length}`));
      if (!on.length) el(p, 'div', 'sub pad', tr('Aucun ami en ligne pour l\'instant.', 'No friend online right now.'));
      for (const f of on.slice(0, 3)) {
        const r = el(p, 'div', 'friend');
        // the player's own car in their frame, and their name with flag and marks (apex-account.js)
        const car = el(r, 'img', 'car');
        const w = el(r, 'div', 'words');
        const name = el(w, 'div', 'name');
        if (window.ApexAccount?.avatar) { window.ApexAccount.avatar(car, f); window.ApexAccount.nameTag(name, f); }
        else { car.src = 'images/car_thumbnail_placeholder.png'; name.textContent = f.nickname; }
        el(w, 'div', 'sub', f.state === 'hosting' ? tr('Héberge une room', 'Hosting a room') : f.state === 'room' ? tr('Dans une room', 'In a room') : f.state === 'playing' ? tr('En jeu', 'Playing') : tr('Au menu', 'In the menus'));
        if (f.room) { const j = el(r, 'button', 'join', tr('REJOINDRE', 'JOIN')); j.addEventListener('click', () => window.ApexAccount.joinRoom(f.room)); }
      }
      const all = el(p, 'button', 'link', tr('Tous mes amis', 'All my friends'));
      all.addEventListener('click', () => window.ApexAccount?.openFriends?.());
    }
    friendsCount();
    adoptPlayer();
  }
  // the music's player (apex-music.js) goes to the foot of the column
  function adoptPlayer() {
    const p = document.querySelector('#ui .menu-ui > .apex-player');
    if (p && side?.isConnected) side.appendChild(p);
    else if (side?.isConnected) { const q = side.querySelector(':scope > .apex-player'); if (q && q !== side.lastElementChild) side.appendChild(q); }
  }
  async function refresh() {
    try {
      const r = await fetch(SERVER() + 'tournaments', { cache: 'no-store' });
      if (r.ok) tournaments = (await r.json()).tournaments || [];
    } catch (e) { /* offline */ }
    try { const f = await window.ApexAccount?.friends?.(); friends = f?.friends ?? null; } catch (e) { /* not logged in */ }
    renderSide();
  }

  // ---------------------------------------------------------------- the top bar
  // a button of the bar: a div (the theme paints the home screen's last button), an icon and a word
  function barButton(cls, icon, label, action) {
    const b = el(null, 'div', 'apex-bar-button ' + cls);
    b.setAttribute('role', 'button');
    b.tabIndex = 0;
    if (icon.startsWith('<')) svg(b, icon); else el(b, 'img', 'icon').src = icon;
    el(b, 'span', 'label', label);
    b.addEventListener('click', action);
    b.addEventListener('keydown', event => { if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); action(); } });
    return b;
  }
  // the game's Quit button (in the bottom bar, the app only): the list's Quit entry clicks it
  const gameQuit = menu => menu.querySelector(':scope > .button-bar > button:has(> img[src$="quit.svg"])');
  function friendsCount() {
    const b = document.querySelector('#ui .apex-friends-button');
    if (b == null) return;
    const on = friends ? friends.filter(f => f.online).length : null;
    const count = b.querySelector('.online');
    count.hidden = on == null;
    count.textContent = on == null ? '' : String(on);
    count.classList.toggle('none', !on);
  }
  function topBar(menu) {
    let bar = menu.querySelector(':scope > .apex-topbar');
    if (bar == null) {
      bar = el(menu, 'div', 'apex-topbar');
      el(bar, 'div', 'left');
      el(bar, 'div', 'right');
    }
    const [left, right] = bar.children;
    const profile = menu.querySelector('.apex-profile');
    if (profile && profile.parentNode !== left) left.appendChild(profile);
    if (profile && !profile.querySelector(':scope > .chev')) svg(profile, ICON.chevron, 'chev');
    let friendsButton = right.querySelector('.apex-friends-button');
    if (friendsButton == null) {
      friendsButton = barButton('apex-friends-button', ICON.people, tr('Amis', 'Friends'), () => window.ApexAccount?.openFriends?.());
      el(friendsButton, 'span', 'online').hidden = true;
    }
    const settings = right.querySelector('.apex-settings-button')
      || barButton('apex-settings-button', 'images/settings.svg', tr('Paramètres', 'Settings'), () => menu.querySelector(':scope > .main-buttons-container > [data-apex-role="settings"]')?.click());
    // in this order, each moved only if out of place (the bar is watched)
    const items = [menu.querySelector('.apex-rankings-button'), menu.querySelector('.apex-coins-button'), friendsButton, settings].filter(Boolean);
    items.forEach((item, n) => { if (right.children[n] !== item) right.insertBefore(item, right.children[n] || null); });
    friendsCount();
  }

  // ---------------------------------------------------------------- set up on the home screen
  function setUp() {
    const menu = document.querySelector('#ui .menu-ui');
    if (menu == null) return;
    menu.classList.add('apex-home');
    // a Market entry in the menu, next to the shop
    const buttons = menu.querySelector(':scope > .main-buttons-container');
    // each entry named, for its place in the list (apex-theme.css): Play first, then the rest
    const ROLES = [['play.svg', 'play'], ['multiplayer.svg', 'multiplayer'], ['customize.svg', 'garage'], ['editor.svg', 'editor'], ['settings.svg', 'settings']];
    for (const b of buttons?.children || []) {
      const src = b.querySelector(':scope > img')?.getAttribute('src') || '';
      const role = b.classList.contains('apex-shop-tile') ? 'shop' : b.classList.contains('apex-market-tile') ? 'market' : ROLES.find(([f]) => src.endsWith(f))?.[1];
      if (role && b.dataset.apexRole !== role) b.dataset.apexRole = role;
    }
    if (buttons && !buttons.querySelector('.apex-market-tile')) {
      const m = document.createElement('button');
      m.className = 'button button-image apex-market-tile';
      svg(m, '<path d="M3 9l2-5h14l2 5M4 9h16v11H4zM9 20v-6h6v6" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/>', 'market-icon');
      el(m, 'p', null, tr('Marché', 'Market'));
      m.addEventListener('click', () => window.ApexEconomy?.open?.('market'));
      m.dataset.apexRole = 'market';
      buttons.appendChild(m);
    }
    topBar(menu);
    // Quit, last in the list under the Editor (the app only: the game's button is there)
    if (buttons && gameQuit(menu) && !buttons.querySelector('.apex-quit-tile')) {
      const q = document.createElement('button');
      q.className = 'button button-image apex-quit-tile';
      el(q, 'img').src = 'images/quit.svg';
      el(q, 'p', null, tr('Quitter', 'Quit'));
      q.addEventListener('click', () => gameQuit(menu)?.click());
      q.dataset.apexRole = 'quit';
      buttons.appendChild(q);
    }
    if (side == null || !side.isConnected) {
      side = el(menu, 'aside', 'apex-home-side');
      refresh();
    }
    adoptPlayer();
  }
  const watch = new MutationObserver(() => {
    const menu = document.querySelector('#ui .menu-ui');
    if (menu && (!menu.classList.contains('apex-home') || !menu.querySelector(':scope > .apex-home-side') || menu.querySelector(':scope > .apex-player')
      || !menu.querySelector(':scope > .apex-topbar') || menu.querySelector(':scope > .apex-profile, :scope > .apex-coins-button, :scope > .apex-rankings-button')
      || (gameQuit(menu) && !menu.querySelector('.apex-quit-tile'))
      || menu.querySelector(':scope > .main-buttons-container > .button-image:not([data-apex-role])'))) setUp();
  });
  window.addEventListener('DOMContentLoaded', () => {
    const ui = document.getElementById('ui');
    if (ui) watch.observe(ui, { childList: true, subtree: true });
    setUp();
  });
  setInterval(() => { if (document.querySelector('#ui .menu-ui .apex-home-side')) refresh(); }, 60000);
  window.addEventListener('apex-economy', () => renderSide());
  window.ApexHome = { refresh };
})();
