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
        container.scrollTop = offset(container, h) - 8;   // at once: a smooth scroll does not always run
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
    // "7 décembre 2026" -> "7/12/26" in the list (the version's page keeps the date in full)
    const MONTHS = ['janvier', 'février', 'mars', 'avril', 'mai', 'juin', 'juillet', 'août', 'septembre', 'octobre', 'novembre', 'décembre'];
    const shortDate = text => {
      const m = /^(\d{1,2})\s+(\S+)\s+(\d{4})$/.exec(text.trim());
      const month = m ? MONTHS.indexOf(m[2].toLowerCase()) : -1;
      return month < 0 ? text : `${m[1]}/${month + 1}/${m[3].slice(2)}`;
    };
    versions.forEach(d => {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'apex-notes-tab';
      const v = d.querySelector('summary .version'), t = d.querySelector('summary .title'), when = d.querySelector('summary .date');
      const top = b.appendChild(document.createElement('b'));
      top.textContent = v ? v.textContent : '';
      if (when) top.appendChild(document.createElement('small')).textContent = shortDate(when.textContent);
      b.appendChild(document.createElement('span')).textContent = t ? t.textContent : '';
      b.addEventListener('click', () => pick(d));
      nav.appendChild(b);
    });
    panel.classList.add('apex-notes-split');
    panel.appendChild(nav);
    pick(versions.find(d => d.open) || versions[0]);
  }

  // ---------------------------------------------------------------- a track's page (2.30, as the Figma screen)
  // A header (back, the track's name); the track in a large card (its map in a corner, its name, its author and
  // environment), its numbers in tiles (length, your record, the best time in violet), the author in a card of the
  // same kind with the date under it. The length is measured by apex-hud.js when a run of this track is finished.
  const french = () => String(window.apexLanguage || navigator.language || '').toLowerCase().startsWith('fr');
  const tr = (fr, en) => (french() ? fr : en);
  const ENVIRONMENTS = { summer: ['Été', 'Summer'], winter: ['Hiver', 'Winter'], desert: ['Désert', 'Desert'], riviera: ['Riviera', 'Riviera'] };
  const setText = (node, text) => { if (node.textContent !== text) node.textContent = text; };
  function make(parent, tag, cls, before = null) {
    let node = parent.querySelector(':scope > .' + cls.split(' ')[0]);
    if (!node) { node = document.createElement(tag); node.className = cls; parent.insertBefore(node, before); }
    return node;
  }
  // the board's scope (2.30): the world, your friends, your country, among the times the board loaded
  let boardScope = 'world', boardCountry = null, friendNames = null, friendsAsked = false;
  function boardScopes(board) {
    if (!board) return;
    let bar = board.querySelector(':scope > .apex-board-scope');
    if (!bar) {
      bar = document.createElement('div');
      bar.className = 'apex-board-scope';
      for (const [k, fr, en] of [['world', 'Mondial', 'World'], ['friends', 'Amis', 'Friends'], ['country', 'Pays', 'Country']]) {
        const b = bar.appendChild(document.createElement('button'));
        b.type = 'button';
        b.dataset.scope = k;
        b.textContent = tr(fr, en);
        b.addEventListener('click', () => { boardScope = k; boardScopes(board); });
      }
      board.insertBefore(bar, board.querySelector(':scope > .container'));
    }
    for (const b of bar.children) b.classList.toggle('active', b.dataset.scope === boardScope);
    if (boardScope === 'friends' && !friendsAsked) {
      friendsAsked = true;
      Promise.resolve(window.ApexAccount?.friends?.()).then(out => {
        friendNames = new Set((out?.friends || []).map(f => String(f.nickname || '').toLowerCase()));
        boardScopes(board);
      }).catch(() => { friendNames = new Set(); });
    }
    const rows = board.querySelectorAll(':scope > .container > button.main');
    // Pays: the countries of the times loaded, one picked (yours when it is there)
    const flagOf = row => (row.querySelector('.name-container > img')?.getAttribute('src') || '').match(/([a-z-]+).svg$/i)?.[1] || null;
    const countries = [...new Set([...rows].map(flagOf).filter(Boolean))];
    const own = window.ApexAccount?.profile?.()?.countryCode;
    if (!countries.includes(boardCountry)) boardCountry = countries.includes(own) ? own : countries[0] || null;
    let chips = board.querySelector(':scope > .apex-board-countries');
    if (boardScope === 'country' && countries.length) {
      if (!chips) { chips = document.createElement('div'); chips.className = 'apex-board-countries'; board.insertBefore(chips, board.querySelector(':scope > .container')); }
      const keyOf = countries.join(',') + '|' + boardCountry;
      if (chips.dataset.key !== keyOf) {
        chips.dataset.key = keyOf;
        chips.textContent = '';
        let names = null;
        try { names = new Intl.DisplayNames([tr('fr', 'en')], { type: 'region' }); } catch (e) { /* codes only */ }
        for (const c of countries) {
          const b = chips.appendChild(document.createElement('button'));
          b.type = 'button';
          b.className = c === boardCountry ? 'active' : '';
          b.innerHTML = '<img alt="" src="images/countries/' + c + '.svg">';
          let label = c.toUpperCase();
          try { label = names?.of(c.toUpperCase()) || label; } catch (e) { /* not a region */ }
          b.append(label);
          b.addEventListener('click', () => { boardCountry = c; boardScopes(board); });
        }
      }
    } else chips?.remove();
    const code = boardCountry;
    let shown = 0;
    for (const row of rows) {
      const name = row.querySelector('.name')?.textContent.trim().toLowerCase() || '';
      const keep = boardScope === 'world' || (boardScope === 'friends' && row.classList.contains('self'))
        || (boardScope === 'friends' && friendNames != null && friendNames.has(name))
        || (boardScope === 'country' && !!code && flagOf(row) === code);
      if (row.hidden !== !keep) row.hidden = !keep;
      if (keep) shown++;
    }
    let empty = board.querySelector(':scope > .apex-board-empty');
    const message = boardScope === 'world' || shown > 0 || !rows.length ? '' : boardScope === 'friends'
      ? (friendNames == null ? tr('Chargement de vos amis…', 'Loading your friends…') : tr('Aucun ami dans ce classement.', 'No friend on this board.'))
      : tr('Aucun pays dans ce classement.', 'No country on this board.');
    if (message && !empty) { empty = document.createElement('p'); empty.className = 'apex-board-empty'; board.insertBefore(empty, board.querySelector(':scope > .container')); }
    if (empty) { if (message) setText(empty, message); else empty.remove(); }
  }
  function trackPage(page) {
    const side = page.querySelector(':scope > .side-panel'), board = page.querySelector(':scope > .leaderboard-ui');
    const name = side?.querySelector(':scope > h2')?.textContent.trim();
    if (!side || !name) return;
    // the header: back (the board's own Back, now hidden) and the name
    const head = make(page, 'div', 'apex-track-head', page.firstChild);
    if (!head.firstChild) {
      const back = head.appendChild(document.createElement('button'));
      back.type = 'button';
      back.className = 'button back';
      back.innerHTML = '<img class="button-icon" src="images/ui/back.svg" alt="">';
      back.addEventListener('click', () => page.querySelector('.leaderboard-ui > .button-wrapper > .back')?.click());
      head.appendChild(document.createElement('h1'));
    }
    setText(head.querySelector('h1'), name);
    // under the name in the card: its author and environment
    const env = side.querySelector(':scope > .thumbnail > img.environment')?.getAttribute('src')?.split('/').pop()?.replace('.svg', '');
    const sub = make(side, 'div', 'apex-track-sub', side.querySelector(':scope > .thumbnail'));
    setText(sub, ENVIRONMENTS[env] ? tr(...ENVIRONMENTS[env]) : '');
    boardScopes(board);
    // the runs started from here: their track, for its length
    for (const b of side.querySelectorAll(':scope > button.play, :scope > button.watch')) if (!b.dataset.apexPick) {
      b.dataset.apexPick = '1';
      b.addEventListener('click', () => { window.apexTrackPick = side.querySelector(':scope > h2')?.textContent.trim(); }, true);
    }
    // the tiles: length, your record, the best time of the board
    const stats = make(side, 'div', 'apex-track-stats', side.querySelector(':scope > .track-author'));
    if (!stats.firstChild) for (const k of ['length', 'record', 'best']) {
      const tile = stats.appendChild(document.createElement('div'));
      tile.className = 'tile ' + k;
      tile.appendChild(document.createElement('span')).className = 'label';
      tile.appendChild(document.createElement('b')).className = 'value';
    }
    let lengths = {};
    try { lengths = JSON.parse(localStorage.getItem('apexTrackLength') || '{}') || {}; } catch (e) { /* none yet */ }
    const metres = Number(lengths[name]);
    const record = side.querySelector(':scope > .personal-best > div:first-child > span')?.textContent.trim();
    const best = board?.querySelector('.container > button.main:first-of-type > .left > p:not(.position)')?.textContent.trim();
    const fill = (k, label, value, title = '') => {
      const tile = stats.querySelector('.' + k);
      setText(tile.querySelector('.label'), label);
      setText(tile.querySelector('.value'), value || '—');
      if (tile.title !== title) tile.title = title;
    };
    fill('length', tr('Longueur', 'Length'), metres > 0 ? (metres / 1000).toFixed(1).replace('.', tr(',', '.')) + ' km' : null,
      metres > 0 ? tr('Mesurée sur votre tour le plus court', 'Measured on your shortest run') : tr('Bouclez la piste une fois pour la mesurer', 'Finish the track once to measure it'));
    fill('record', tr('Ton record', 'Your record'), record && !/^-+$/.test(record) ? record : null);
    fill('best', tr('Meilleur temps', 'Best time'), best);
    // the author's card and the date: their labels
    const card = side.querySelector(':scope > .track-author');
    if (card && card.dataset.apexLabel !== tr('Auteur', 'Author')) card.dataset.apexLabel = tr('Auteur', 'Author');
    // the whole card opens the author's profile, once apex-account.js found their account
    if (card && !card.dataset.apexOpen) {
      card.dataset.apexOpen = '1';
      card.addEventListener('click', event => {
        const span = card.querySelector(':scope > span.apex-author');
        if (span && event.target !== span && !span.contains(event.target)) span.click();
      });
    }
    const date = side.querySelector(':scope > .last-modified');
    if (date && date.dataset.apexLabel !== tr('Créée le', 'Created')) date.dataset.apexLabel = tr('Créée le', 'Created');
  }

  const watch = new MutationObserver(() => {
    const menu = document.querySelector('#ui .settings-menu-ui');
    if (menu) settingsNav(menu);
    const notes = document.querySelector('#ui .apex-notes');
    if (notes) notesNav(notes);
    const track = document.querySelector('#ui .track-info-ui');
    if (track) trackPage(track);
  });
  window.addEventListener('DOMContentLoaded', () => {
    const ui = document.getElementById('ui');
    if (ui) watch.observe(ui, { childList: true, subtree: true, characterData: true });
  });
})();
