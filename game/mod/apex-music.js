// The music (2.29). Which of Teknah's tracks plays where (the game's music player asks, patch_bundle.js), and the home
// screen's "Now playing" player, above the bottom bar: the track's cover (a CD), its name and artist, a button for the
// next menu track and the music's on/off (which replaces the bottom bar's "Music: On/Off" button).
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
    started(key) { current = key; ended = null; refresh(); },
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
	display: flex; align-items: center; gap: 14px; width: 330px; box-sizing: border-box; padding: 12px 14px 12px 12px;
	border-radius: var(--apx-r-lg, 18px); background: var(--apx-glass, rgba(12, 14, 19, 0.72));
	border: 1px solid var(--apx-line, rgba(255, 255, 255, 0.09)); box-shadow: var(--apx-shadow);
	backdrop-filter: var(--apx-blur, blur(22px)); font-family: var(--apx-font); color: var(--apx-fg, #f3f5f8);
	text-align: left; pointer-events: auto; transition: opacity .25s;
}
#ui .apex-player.gone { opacity: 0; pointer-events: none; }
#ui .apex-player .disc {
	position: relative; flex: none; width: 74px; height: 74px; border-radius: 50%;
	background: #111 url("${COVER}") center / cover; box-shadow: 0 6px 18px rgba(0, 0, 0, .55), 0 0 0 2px rgba(255, 255, 255, .08);
	animation: apex-disc 6s linear infinite; animation-play-state: paused;
}
#ui .apex-player.playing .disc { animation-play-state: running; }
#ui .apex-player .disc::before {   /* the CD's sheen and its rings */
	content: ""; position: absolute; inset: 0; border-radius: 50%;
	background: conic-gradient(from 30deg, rgba(255,255,255,0) 0deg, rgba(255,255,255,.22) 40deg, rgba(255,255,255,0) 90deg,
		rgba(255,255,255,0) 180deg, rgba(255,255,255,.16) 220deg, rgba(255,255,255,0) 270deg),
		repeating-radial-gradient(circle, rgba(0,0,0,0) 0 3px, rgba(0,0,0,.08) 3px 4px);
}
#ui .apex-player .disc::after {    /* the hole */
	content: ""; position: absolute; left: 50%; top: 50%; width: 16px; height: 16px; margin: -8px 0 0 -8px; border-radius: 50%;
	background: #0b0c10; box-shadow: 0 0 0 4px rgba(200, 205, 215, .35), inset 0 1px 2px rgba(0, 0, 0, .8);
}
@keyframes apex-disc { to { transform: rotate(360deg); } }
#ui .apex-player .info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
#ui .apex-player .label {
	display: flex; align-items: center; gap: 7px; font-size: 11px; font-weight: 700; letter-spacing: .16em;
	color: var(--apx-accent, #f20d16); text-transform: uppercase;
}
#ui .apex-player .eq { display: inline-flex; align-items: flex-end; gap: 2px; height: 10px; }
#ui .apex-player .eq i { width: 3px; height: 3px; background: currentColor; border-radius: 1px; }
#ui .apex-player.playing .eq i { animation: apex-eq .9s ease-in-out infinite alternate; }
#ui .apex-player.playing .eq i:nth-child(2) { animation-delay: -.3s; }
#ui .apex-player.playing .eq i:nth-child(3) { animation-delay: -.6s; }
@keyframes apex-eq { from { height: 2px; } to { height: 10px; } }
#ui .apex-player .title {
	font-size: 18px; font-weight: 700; letter-spacing: .02em; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
#ui .apex-player .artist { font-size: 13px; color: var(--apx-fg-muted, rgba(243, 245, 248, .62)); }
#ui .apex-player .controls { display: flex; gap: 6px; margin-top: 6px; }
#ui .apex-player .controls button {
	display: inline-flex; align-items: center; gap: 6px; margin: 0; padding: 5px 11px; border: 1px solid var(--apx-line-strong, rgba(255,255,255,.18));
	border-radius: var(--apx-r-pill, 999px); background: var(--apx-fill, rgba(255,255,255,.055)); color: inherit;
	font: inherit; font-size: 12px; font-weight: 600; letter-spacing: .03em; white-space: nowrap; cursor: pointer; clip-path: none;
}
#ui .apex-player .controls button:hover { background: var(--apx-fill-hover, rgba(255,255,255,.11)); }
#ui .apex-player .controls button img { width: 14px; height: 14px; }
#ui .apex-player .controls .toggle.off { color: var(--apx-fg-subtle, rgba(243,245,248,.36)); }
#ui .apex-player .controls .toggle.off img { opacity: .4; }
#ui .apex-player .controls .skip { padding: 5px 10px; font-size: 13px; }
#ui .apex-player .controls .skip[hidden] { display: none; }
`;

  let player = null;
  const onHome = () => shown('#ui .menu-ui > .main-buttons-container:not(.hidden)')
    && !shown('#ui .apex-shop') && !window.apexGarageOpen;

  function build() {
    const menu = document.querySelector('#ui .menu-ui');
    if (menu == null) return null;
    const box = document.createElement('div');
    box.className = 'apex-player gone';
    box.innerHTML = '<div class="disc"></div><div class="info"><div class="label"><span class="eq"><i></i><i></i><i></i></span>'
      + '<span class="now"></span></div><div class="title"></div><div class="artist"></div><div class="controls">'
      + '<button class="toggle"></button><button class="skip"></button></div></div>';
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
    player.querySelector('.now').textContent = on ? tr('En cours', 'Now playing') : tr('Musique coupée', 'Music off');
    const title = player.querySelector('.title');
    if (title.textContent !== TITLES[key]) title.textContent = TITLES[key];
    player.querySelector('.artist').textContent = ARTIST;
    const toggle = player.querySelector('.toggle');
    const label = on ? tr('Musique : activée', 'Music: On') : tr('Musique : désactivée', 'Music: Off');
    if (toggle.dataset.label !== label) {
      toggle.dataset.label = label;
      toggle.classList.toggle('off', !on);
      toggle.innerHTML = `<img src="images/${on ? 'music_on' : 'music_off'}.svg" alt="">`;
      toggle.append(document.createTextNode(label));
    }
    const skip = player.querySelector('.skip');
    skip.hidden = !on || !MENU.includes(current);
    if (skip.textContent !== '⏭') skip.textContent = '⏭';
    skip.title = tr('Morceau suivant', 'Next track');
  }

  window.addEventListener('DOMContentLoaded', () => {
    document.head.appendChild(document.createElement('style')).textContent = STYLE;
    setInterval(refresh, 250);
  });
})();
