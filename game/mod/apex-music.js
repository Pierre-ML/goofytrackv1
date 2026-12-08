// The music (2.29). Which of Teknah's tracks plays where (the game's music player asks, patch_bundle.js), and the home
// screen's "Now playing" player (at the foot of the right column, apex-home.js): the soundtrack's cover, the track's
// name and artist, how far it has played, play / pause (the music's on/off, in place of the bottom bar's "Music: On/Off"
// button) and the next menu track.
//   "EMPTY"        the Boutique (and its crates)
//   "SPACING OUT"  the garage and the car customization screen (from the menus or over the game)
//   "RÉSULTATS"    a race's results: the finish screen (any mode), the end of a multiplayer session, the podium, and in
//                  a race room from one's own finish to the next session (apex-room.js)
//   "WAITING"      the track selection menu (after Play) and the page of the track picked
//   "Vroum Vroum" and "GALACTIV" everywhere else: a random one when the menus' music starts, the other one when it ends
(() => {
  'use strict';

  const french = () => String(window.apexLanguage || navigator.language || '').toLowerCase().startsWith('fr');
  const tr = (fr, en) => (french() ? fr : en);

  const ARTIST = 'Teknah';
  const COVER = 'images/goofytrack_ost_cover.png';
  const TITLES = { music: 'Vroum Vroum', galactiv: 'GALACTIV', shop: 'EMPTY', garage: 'SPACING OUT', results: 'RÉSULTATS', waiting: 'WAITING' };
  const MENU = ['music', 'galactiv'];          // the menus' tracks, played one after the other (not looped)
  const STORAGE_KEY = 'goofytrack_music_enabled';

  // on/off: the player's own setting; the first time, the game's (its "Music: On/Off" button, whose key ends the same)
  let on = (() => {
    try {
      const saved = localStorage.getItem(STORAGE_KEY);
      if (saved != null) return saved !== 'false';
      for (let i = 0; i < localStorage.length; i++) {
        const key = localStorage.key(i);
        if (key && key.endsWith('is_music_enabled')) return localStorage.getItem(key) !== 'false';
      }
    } catch (e) { /* storage unavailable */ }
    return true;
  })();

  let current = null;      // the track playing (or last played)
  let ended = null;        // a menu track that has played to its end (or was skipped): the other one comes next
  let clock = null;        // where the track playing is: { context, at, duration } (patch_bundle.js), for the progress bar

  const shown = selector => document.querySelector(selector) != null;
  const results = () => shown('#ui:not(.apex-spectating) .time-announcer-ui, #ui .session-end-ui, #ui .apex-show.podium')
    || !!window.ApexRoom?.musicResults?.();

  window.ApexMusic = {
    enabled: () => on,
    // the scenes that kept the music off: the garage (always) and a race (over its results only)
    allowed(scene) { return on && (scene === 'garage' || (scene === 'race' && results())); },
    // the track wanted now, among those loaded (has(key))
    pick(has) {
      const screen = [
        [shown('#ui .apex-shop'), 'shop'],
        [window.apexGarageOpen || shown('#ui .customization-ui'), 'garage'],
        [results(), 'results'],
        [shown('#ui .track-selection-ui:not(.hidden), #ui .track-info-ui'), 'waiting'],
      ].find(([wanted, key]) => wanted && has(key));
      if (screen) return screen[1];
      const menu = MENU.filter(has);
      if (menu.length === 0) return 'music';
      if (menu.includes(current)) return ended === current ? (menu.find(k => k !== current) ?? current) : current;
      return menu[Math.floor(Math.random() * menu.length)];
    },
    once: key => MENU.includes(key),
    started(key, timing) { current = key; ended = null; clock = timing || null; refresh(); },
    ended(key) { if (key === current) ended = key; },
    next() { if (MENU.includes(current)) ended = current; },
    set(value) {
      on = !!value;
      try { localStorage.setItem(STORAGE_KEY, String(on)); } catch (e) { /* storage unavailable */ }
      refresh();
    },
    title: key => TITLES[key] || TITLES.music,
    get playing() { return current; },       // for the console
  };

  // ---------------------------------------------------------------- the "Now playing" player (home screen)
  const STYLE = `
#ui .apex-player {
	position: absolute; left: calc(16px + var(--safe-area-horizontal, 0px)); bottom: 64px; z-index: 2;
	display: flex; flex-wrap: wrap; align-items: center; column-gap: 14px; row-gap: 12px; width: 360px; box-sizing: border-box; padding: 14px 16px;
	border-radius: var(--apx-r-md, 6px); background: rgba(10, 12, 17, 0.86); box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09));
	font-family: var(--apx-font); color: var(--apx-fg, #f3f5f8); text-align: left; pointer-events: auto; transition: opacity .25s;
}
#ui .apex-player.gone { opacity: 0; pointer-events: none; }
#ui .apex-player .cover {   /* the soundtrack's cover, square */
	flex: none; width: 64px; height: 64px; border-radius: var(--apx-r-sm, 3px);
	background: #111 url("${COVER}") center / cover; box-shadow: 0 6px 18px rgba(0, 0, 0, .45), inset 0 0 0 1px rgba(255, 255, 255, .08);
}
#ui .apex-player .info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
#ui .apex-player .label {
	display: flex; align-items: center; gap: 7px; font-family: var(--apx-font-cond, inherit); font-size: 12px; font-weight: 600;
	letter-spacing: .16em; text-transform: uppercase; color: var(--apx-fg-muted, rgba(243, 245, 248, .62));
}
#ui .apex-player .eq { display: inline-flex; align-items: flex-end; gap: 2px; height: 10px; color: var(--apx-accent, #e00a14); }
#ui .apex-player .eq i { width: 3px; height: 3px; background: currentColor; border-radius: 1px; }
#ui .apex-player.playing .eq i { animation: apex-eq .9s ease-in-out infinite alternate; }
#ui .apex-player.playing .eq i:nth-child(2) { animation-delay: -.3s; }
#ui .apex-player.playing .eq i:nth-child(3) { animation-delay: -.6s; }
@keyframes apex-eq { from { height: 2px; } to { height: 10px; } }
#ui .apex-player .title {
	font-family: var(--apx-font-cond, inherit); font-size: 22px; font-weight: 700; line-height: 1.1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
#ui .apex-player .artist { font-size: 13px; color: var(--apx-fg-muted, rgba(243, 245, 248, .62)); }
#ui .apex-player .controls { flex: none; display: flex; align-items: center; gap: 8px; }
#ui .apex-player .controls button {
	display: inline-flex; align-items: center; justify-content: center; width: 38px; height: 38px; margin: 0; padding: 0; border: none;
	border-radius: var(--apx-r-sm, 3px); background: rgba(255, 255, 255, .06); box-shadow: inset 0 0 0 1px rgba(255, 255, 255, .16);
	color: var(--apx-fg, #f3f5f8); cursor: pointer; clip-path: none; transition: background .15s, transform .15s;
}
#ui .apex-player .controls button:hover { background: rgba(255, 255, 255, .14); }
#ui .apex-player .controls button svg { width: 16px; height: 16px; }
#ui .apex-player .controls .toggle { width: 48px; height: 48px; border-radius: 50%; background: var(--apx-fg, #f3f5f8); color: #0a0c11; box-shadow: none; }
#ui .apex-player .controls .toggle:hover { background: #fff; transform: scale(1.05); }
#ui .apex-player .controls .toggle svg { width: 20px; height: 20px; }
#ui .apex-player .controls .skip[hidden] { display: none; }
#ui .apex-player .progress { flex: 1 0 100%; display: flex; align-items: center; gap: 10px; font-size: 12px; font-variant-numeric: tabular-nums; color: var(--apx-fg-muted, rgba(243, 245, 248, .62)); }
#ui .apex-player .progress .bar { position: relative; flex: 1; height: 4px; border-radius: 2px; background: rgba(255, 255, 255, .14); overflow: hidden; }
#ui .apex-player .progress .bar i { position: absolute; left: 0; top: 0; bottom: 0; width: 0; background: var(--apx-accent, #e00a14); }
#ui .apex-player:not(.playing) .progress { opacity: .45; }
`;

  let player = null;
  const onHome = () => shown('#ui .menu-ui > .main-buttons-container:not(.hidden)')
    && !shown('#ui .apex-shop') && !window.apexGarageOpen;
  const ICON = {
    play: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 4l13 8-13 8z" fill="currentColor"/></svg>',
    pause: '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="6" y="5" width="4" height="14" rx="1" fill="currentColor"/><rect x="14" y="5" width="4" height="14" rx="1" fill="currentColor"/></svg>',
    next: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M16 5h2v14h-2z" fill="currentColor"/><path d="M4 5l11 7-11 7z" fill="currentColor"/></svg>',
  };
  const clockText = s => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;

  function build() {
    const menu = document.querySelector('#ui .menu-ui');
    if (menu == null) return null;
    const box = document.createElement('div');
    box.className = 'apex-player gone';
    box.innerHTML = '<div class="cover"></div><div class="info"><div class="label"><span class="eq"><i></i><i></i><i></i></span>'
      + '<span class="now"></span></div><div class="title"></div><div class="artist"></div></div>'
      + `<div class="controls"><button class="toggle"></button><button class="skip">${ICON.next}</button></div>`
      + '<div class="progress"><span class="at">0:00</span><div class="bar"><i></i></div><span class="length">0:00</span></div>';
    box.querySelector('.toggle').addEventListener('click', () => { window.ApexMusic.set(!on); });
    box.querySelector('.skip').addEventListener('click', () => { window.ApexMusic.next(); });
    menu.appendChild(box);
    return box;
  }

  function refresh() {
    if (player == null || !player.isConnected) player = build();
    if (player == null) return;
    player.classList.toggle('gone', !onHome());
    const key = current && TITLES[current] ? current : 'music';
    player.classList.toggle('playing', on && current != null);
    player.querySelector('.now').textContent = on ? tr('En lecture', 'Now playing') : tr('Musique coupée', 'Music off');
    const title = player.querySelector('.title');
    if (title.textContent !== TITLES[key]) title.textContent = TITLES[key];
    player.querySelector('.artist').textContent = ARTIST;
    // play / pause: the music's on/off
    const toggle = player.querySelector('.toggle');
    const state = on ? 'on' : 'off';
    if (toggle.dataset.state !== state) {
      toggle.dataset.state = state;
      toggle.innerHTML = on ? ICON.pause : ICON.play;
      toggle.title = on ? tr('Couper la musique', 'Turn the music off') : tr('Remettre la musique', 'Turn the music on');
    }
    const skip = player.querySelector('.skip');
    skip.hidden = !on || !MENU.includes(current);
    skip.title = tr('Morceau suivant', 'Next track');
    // how far the track has played (a looped one starts again)
    let at = 0, length = clock?.duration || 0;
    if (on && clock?.context && length > 0) at = Math.max(0, clock.context.currentTime - clock.at) % length;
    player.querySelector('.progress .bar i').style.width = length > 0 ? `${(at / length) * 100}%` : '0%';
    player.querySelector('.progress .at').textContent = clockText(at);
    player.querySelector('.progress .length').textContent = clockText(length);
  }

  window.addEventListener('DOMContentLoaded', () => {
    document.head.appendChild(document.createElement('style')).textContent = STYLE;
    setInterval(refresh, 250);
  });
})();
