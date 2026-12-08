// Gamepad (2.31): GoofyTrack plays with a controller (Xbox, PlayStation and the others the browser maps as "standard"),
// in a race and in the menus.
//
// Driving: the controller presses the keys of the game's own key bindings (Settings > Keyboard controls, the first key
// of each action), so the game sees a keyboard. The steering stays all-or-nothing, as on a keyboard: the physics is not
// touched and the records, the replays and the rooms stay fair between controller and keyboard players.
//   by default RT / R2 accelerate, LT / L2 brake (and reverse), left stick or D-pad turn, A / ✕ last checkpoint,
//   Y / △ start over, B / ○ cockpit camera, Start pause, View / Share the race's buttons (Quit, Settings, Garage…)
// The buttons, the stick's dead zone and the triggers' threshold are set in Settings > Controller controls (kept in
// localStorage, STORE_KEY).
//
// Menus: a cursor (a red outline) goes from one button to the next in the direction pushed, among the ones that can be
// clicked and are not covered by a window over them.
//   D-pad or left stick move, A / ✕ click, B / ○ back (Escape, or the screen's Back button), LB / RB the previous / next
//   tab, right stick scroll, left / right change a slider or a list
// Paused, the cursor goes over the race's buttons and B or Start goes on driving.
//
// A record set with the controller says so on the leaderboards (padRun, sent with the record: patch_bundle.js,
// "leaderboards: upload"; server/records.js keeps it; the board shows icon() next to the name).
(() => {
  'use strict';

  const french = () => String(window.apexLanguage || navigator.language || '').toLowerCase().startsWith('fr');
  const tr = (fr, en) => (french() ? fr : en);

  // standard mapping
  const B_A = 0, B_B = 1, B_LB = 4, B_RB = 5, B_LT = 6, B_RT = 7, B_START = 9;
  const B_UP = 12, B_DOWN = 13, B_LEFT = 14, B_RIGHT = 15;
  const ANALOG = new Set([B_LT, B_RT]);
  const NAMES_XBOX = ['A', 'B', 'X', 'Y', 'LB', 'RB', 'LT', 'RT', 'View', 'Menu', 'LS', 'RS', '↑', '↓', '←', '→', 'Xbox'];
  const NAMES_PS = ['✕', '○', '□', '△', 'L1', 'R1', 'L2', 'R2', 'Share', 'Options', 'L3', 'R3', '↑', '↓', '←', '→', 'PS'];
  // the game's actions (its key binding ids) and their default keys, if a binding is empty
  const DEFAULT_KEYS = { 0: 'KeyW', 1: 'KeyD', 2: 'KeyS', 3: 'KeyA', 4: 'KeyR', 5: 'KeyT', 6: 'KeyC', 8: 'KeyP' };
  const TURN_LEFT = 3, TURN_RIGHT = 1;
  // the controller's actions in a race: the game's action they press (null: the race's buttons) and their default button
  const ACTIONS = [
    { id: 'accelerate', act: 0, fr: 'Accélérer', en: 'Throttle', button: B_RT, hold: true },
    { id: 'brake', act: 2, fr: 'Freiner / reculer', en: 'Brake / reverse', button: B_LT, hold: true },
    { id: 'checkpoint', act: 4, fr: 'Dernier checkpoint', en: 'Last checkpoint', button: 0 },
    { id: 'restart', act: 5, fr: 'Recommencer du départ', en: 'Start over', button: 3 },
    { id: 'cockpit', act: 6, fr: 'Vue cockpit', en: 'Cockpit camera', button: 1 },
    { id: 'pause', act: 8, fr: 'Pause', en: 'Pause', button: B_START },
    { id: 'menu', act: null, fr: 'Boutons de la course', en: 'Race buttons', button: 8 },
  ];
  const STORE_KEY = 'goofytrack.gamepad';
  const DEFAULTS = { deadZone: 25, trigger: 30 };   // %

  const NAV_STICK = 0.55;                       // the stick moving the cursor
  const REPEAT_FIRST = 380, REPEAT_NEXT = 120;  // ms: a direction held moves the cursor again after this, then every that
  const SCROLL_SPEED = 22;                      // px a frame, right stick fully pushed
  const HINT_MS = 6000;                         // the controls legend stays this long after the last button
  const CAPTURE_MS = 6000;                      // a button to set waits this long for the controller

  // ---------------------------------------------------------------- the settings
  function loadConfig() {
    let saved = {};
    try { saved = JSON.parse(localStorage.getItem(STORE_KEY)) || {}; } catch (e) { /* none */ }
    const config = { deadZone: DEFAULTS.deadZone, trigger: DEFAULTS.trigger, buttons: {} };
    if (Number.isFinite(saved.deadZone)) config.deadZone = Math.min(60, Math.max(5, saved.deadZone));
    if (Number.isFinite(saved.trigger)) config.trigger = Math.min(90, Math.max(5, saved.trigger));
    for (const a of ACTIONS) {
      const b = saved.buttons && saved.buttons[a.id];
      config.buttons[a.id] = Number.isInteger(b) && b >= 0 && b < 32 ? b : a.button;
    }
    return config;
  }
  let config = loadConfig();
  function saveConfig() { try { localStorage.setItem(STORE_KEY, JSON.stringify(config)); } catch (e) { /* storage unavailable */ } }

  let pads = 0, polling = false;
  let prev = [];                 // the buttons on at the last frame
  let held = new Map();          // action -> key code held down for the game
  let holding = {};              // a held action's button is on (with its trigger's hysteresis)
  let steer = 0;
  let raceMenu = false;          // the race's buttons asked for with View, over a race
  let wasPaused = false;
  let current = null;            // the element under the cursor
  let repeat = { dir: null, next: 0 };
  let lastUse = 0;
  let padDrove = -1e9;             // the last time the controller drove (the keys pressed are drawn as a controller)
  let relocateAt = 0;            // when to put the cursor back on the screen that replaced its own
  let capture = null;            // { action, button, until }: a button of the settings waiting for the controller
  let padRun = false, gameUi = null;   // the controller drove in this run

  // ---------------------------------------------------------------- the keys sent to the game
  function keyOf(action) {
    try {
      const keys = window.ApexSettings && window.ApexSettings.manager.getKeyBindings(action);
      if (keys && keys[0]) return keys[0];
      if (keys && keys[1]) return keys[1];
    } catch (e) { /* settings not ready */ }
    return DEFAULT_KEYS[action];
  }
  function keyName(code) {
    if (/^Key[A-Z]$/.test(code)) return code.slice(3).toLowerCase();
    if (/^Digit\d$/.test(code)) return code.slice(5);
    if (code === 'Space') return ' ';
    return code;
  }
  function send(type, code) {
    const target = document.activeElement && document.activeElement !== document.body ? document.activeElement : document.body;
    target.dispatchEvent(new KeyboardEvent(type, { code, key: keyName(code), bubbles: true, cancelable: true }));
  }
  function hold(action, down) {
    if (down === held.has(action)) return;
    if (down) { const code = keyOf(action); held.set(action, code); send('keydown', code); }
    else { send('keyup', held.get(action)); held.delete(action); }
  }
  function tap(action) { const code = keyOf(action); send('keydown', code); send('keyup', code); }
  function tapKey(code) { send('keydown', code); send('keyup', code); }
  function releaseAll() { for (const action of [...held.keys()]) hold(action, false); steer = 0; holding = {}; }

  // ---------------------------------------------------------------- driving, paused or a menu
  const visible = el => el != null && el.getClientRects().length > 0 && getComputedStyle(el).visibility !== 'hidden';
  function paused() {
    const p = document.querySelector('#ui .pause-screen-ui');
    return p != null && !p.classList.contains('fade-out');
  }
  function racing() {
    const ui = document.querySelector('#ui > .game-ui');
    if (!visible(ui) || window.apexSettingsOpen || window.apexGarageOpen || paused()) return false;
    const hit = document.elementFromPoint(innerWidth / 2, innerHeight / 2);
    return hit == null || hit.tagName === 'CANVAS';
  }

  // ---------------------------------------------------------------- the look (the theme's colours: apex-theme.css)
  const PAD_SVG = '<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M7.2 6h9.6a5 5 0 0 1 4.9 4.1l1.1 5.6a2.9 2.9 0 0 1-5 2.5L15.9 16H8.1l-1.9 2.2a2.9 2.9 0 0 1-5-2.5l1.1-5.6A5 5 0 0 1 7.2 6Zm-.1 3.2v1.6H5.5v1.5h1.6v1.6h1.5v-1.6h1.6v-1.5H8.6V9.2H7.1Zm9.4.1a1 1 0 1 0 0 2 1 1 0 0 0 0-2Zm-2 2.1a1 1 0 1 0 0 2 1 1 0 0 0 0-2Z"/></svg>';
  const css = document.createElement('style');
  css.textContent = ''
    + '.apx-pad-focus{outline:2px solid var(--apx-accent,#e00a14)!important;outline-offset:2px!important;'
    + 'box-shadow:inset 0 0 0 2px var(--apx-accent,#e00a14),0 0 0 4px var(--apx-accent-ring,rgba(224,10,20,.55)),0 0 22px rgba(224,10,20,.35)!important}'
    + '.apx-pad-hint,.apx-pad-toast{position:fixed;z-index:2147483000;pointer-events:none;color:var(--apx-fg,#f3f5f8);'
    + 'background:var(--apx-glass-strong,rgba(10,12,17,.9));box-shadow:inset 0 0 0 1px var(--apx-line-strong,rgba(255,255,255,.18)),var(--apx-shadow,0 18px 50px rgba(0,0,0,.45));'
    + 'border-radius:var(--apx-r-md,4px);border-left:3px solid var(--apx-accent,#e00a14);font-family:var(--apx-font-cond,"Barlow Condensed",sans-serif);'
    + 'font-weight:600;font-style:normal;text-transform:uppercase;letter-spacing:.06em;transition:opacity .3s}'
    + '.apx-pad-hint *,.apx-pad-toast *{font-family:inherit!important;font-style:normal!important}'
    + '.apx-pad-hint{right:16px;top:64px;display:flex;gap:16px;align-items:center;padding:8px 14px;font-size:13px;line-height:1}'
    + '.apx-pad-hint.apx-menu{top:auto;right:auto;left:50%;bottom:64px;transform:translateX(-50%)}'
    + '.apx-pad-hint.apx-off{opacity:0}'
    + '.apx-pad-hint span{display:inline-flex;align-items:center;white-space:nowrap}'
    + '.apx-pad-hint b{display:inline-flex;align-items:center;justify-content:center;min-width:22px;height:20px;padding:0 5px;margin-right:7px;box-sizing:border-box;'
    + 'border-radius:var(--apx-r-sm,2px);font-size:11px;letter-spacing:0;color:var(--apx-ink-950,#07080b);background:var(--apx-fg,#f3f5f8)}'
    + '.apx-pad-toast{left:50%;top:18px;transform:translateX(-50%);display:flex;align-items:center;gap:10px;padding:10px 18px;font-size:15px}'
    + '.apx-pad-toast svg,.apx-pad-icon svg{width:18px;height:18px;flex:none}'
    + '.apx-pad-toast svg{color:var(--apx-accent,#e00a14)}'
    + '.apx-pad-icon{display:inline-flex;align-items:center;margin-left:6px;color:var(--apx-fg-dim,rgba(243,245,248,.68));vertical-align:middle}'
    + '.apx-pad-icon svg{width:16px;height:16px}'
    + '.settings-menu-ui .apx-pad-settings-note{opacity:.7}'
    + '.settings-menu-ui .apx-pad-wait{color:var(--apx-accent,#e00a14)!important;box-shadow:inset 0 0 0 1px var(--apx-accent,#e00a14)!important}';
  document.head.appendChild(css);

  // the controller's family, for the names of its buttons
  let family = 'xbox';
  const nameOf = b => (family === 'ps' ? NAMES_PS : NAMES_XBOX)[b] || ('B' + b);
  function detectFamily(pad) {
    if (pad == null) return;
    family = /xbox|045e/i.test(pad.id) ? 'xbox' : /054c|playstation|dualsense|dualshock|wireless controller/i.test(pad.id) ? 'ps' : 'xbox';
  }

  // ---------------------------------------------------------------- the cursor
  const CLICKABLE = 'button,a[href],input,select,textarea,summary,label[for],[role="button"],[role="tab"],[role="option"],[role="checkbox"],[role="switch"],[role="link"],[tabindex]:not([tabindex="-1"])';
  function clickable(el) {
    if (el.matches(CLICKABLE)) return true;
    const style = getComputedStyle(el);
    if (style.cursor !== 'pointer') return false;
    const parent = el.parentElement;
    return parent == null || getComputedStyle(parent).cursor !== 'pointer';   // the outermost of a clickable block only
  }
  function scroller(el) {
    for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) {
      const s = getComputedStyle(p);
      if (/(auto|scroll)/.test(s.overflowY + s.overflowX) && (p.scrollHeight > p.clientHeight + 2 || p.scrollWidth > p.clientWidth + 2)) return p;
    }
    return null;
  }
  // not covered by something else: the point in its middle (or, scrolled out of its list, the list's) is its own.
  // Paused, the pause screen lies over the race's buttons: they stay reachable.
  function reachable(el, r) {
    if (r.width < 4 || r.height < 4) return false;
    if (el.disabled || el.getAttribute('aria-disabled') === 'true' || el.inert) return false;
    let x = r.left + r.width / 2, y = r.top + r.height / 2;
    const box = scroller(el);
    if (box) {
      const b = box.getBoundingClientRect();
      if (x < b.left || x > b.right || y < b.top || y > b.bottom) {
        const hit = document.elementFromPoint(Math.min(Math.max(b.left + b.width / 2, 0), innerWidth - 1), Math.min(Math.max(b.top + b.height / 2, 0), innerHeight - 1));
        return hit != null && box.contains(hit);
      }
    } else if (x < 0 || y < 0 || x > innerWidth || y > innerHeight) return false;
    x = Math.min(Math.max(x, 0), innerWidth - 1); y = Math.min(Math.max(y, 0), innerHeight - 1);
    const hit = document.elementFromPoint(x, y);
    if (hit == null) return false;
    if (el === hit || el.contains(hit) || (hit.tagName === 'LABEL' && hit.control === el)) return true;
    return hit.closest('.pause-screen-ui') != null && el.closest('#ui > .game-ui') != null && !el.closest('.pause-screen-ui');
  }
  function candidates() {
    const list = [];
    for (const el of document.body.querySelectorAll('*')) {
      if (el.closest('.apx-pad-hint,.apx-pad-toast') || el.getClientRects().length === 0) continue;
      if (!clickable(el)) continue;
      const r = el.getBoundingClientRect();
      if (reachable(el, r)) list.push({ el, r });
    }
    return list;
  }
  function setCurrent(el) {
    if (current === el) return;
    if (current) current.classList.remove('apx-pad-focus');
    current = el;
    if (el) {
      el.classList.add('apx-pad-focus');
      el.scrollIntoView({ block: 'nearest', inline: 'nearest' });
      el.dispatchEvent(new PointerEvent('pointerover', { bubbles: true }));
      el.dispatchEvent(new MouseEvent('mouseover', { bubbles: true }));
    }
  }
  function valid(el, list) { return el != null && el.isConnected && list.some(c => c.el === el); }
  // the button to start from: the biggest one (the main button: Play, a window's Confirm…), a field only if
  // nothing else is there
  // a screen's main button goes first when it has one (a track's Play)
  const MAIN = '.play,.apex-settings-nav > .selected,[data-apex-main]';
  function first(list) {
    const main = list.find(c => c.el.matches(MAIN));
    if (main) return main.el;
    let best = null, bestArea = -1;
    for (const c of list) {
      const area = c.r.width * c.r.height * (c.el.matches('input,select,textarea') ? 0.01 : 1);
      if (area < innerWidth * innerHeight * 0.4 && area > bestArea) { bestArea = area; best = c.el; }
    }
    return best || (list[0] && list[0].el) || null;
  }
  // the part of the screen an element belongs to (a window, the settings, the home buttons…): the cursor stays in
  // its part while there is a button that way
  function layer(el) {
    let e = el;
    while (e.parentElement && e.parentElement !== document.body && e.parentElement.id !== 'ui' && !e.parentElement.classList.contains('menu-ui')) e = e.parentElement;
    return e;
  }
  function move(dir) {
    const list = candidates();
    if (list.length === 0) { setCurrent(null); return; }
    if (!valid(current, list)) { setCurrent(first(list)); return; }
    const from = current.getBoundingClientRect();
    const fx = from.left + from.width / 2, fy = from.top + from.height / 2;
    const [dx, dy] = { up: [0, -1], down: [0, 1], left: [-1, 0], right: [1, 0] }[dir];
    const here = layer(current);
    let best = null, bestScore = Infinity;
    for (const c of list) {
      if (c.el === current || c.el.contains(current) || current.contains(c.el)) continue;
      // the distance between the edges along the direction, and the overlap across it
      const along = dx ? (dx > 0 ? c.r.left - from.right : from.left - c.r.right) : (dy > 0 ? c.r.top - from.bottom : from.top - c.r.bottom);
      const cx = c.r.left + c.r.width / 2, cy = c.r.top + c.r.height / 2;
      const centre = (cx - fx) * dx + (cy - fy) * dy;
      const size = dx ? Math.min(from.width, c.r.width) : Math.min(from.height, c.r.height);
      if (centre <= 4 || along < -size / 2) continue;                   // not that way (mostly beyond the current edge)
      const across = dx ? Math.max(0, Math.max(c.r.top, from.top) - Math.min(c.r.bottom, from.bottom)) || (Math.abs(cy - fy) > (from.height + c.r.height) / 2 ? Math.abs(cy - fy) : 0)
                        : Math.max(0, Math.max(c.r.left, from.left) - Math.min(c.r.right, from.right)) || (Math.abs(cx - fx) > (from.width + c.r.width) / 2 ? Math.abs(cx - fx) : 0);
      const score = Math.max(along, 0) + across * 2.5 + Math.abs(dx ? cy - fy : cx - fx) * 0.1 + (layer(c.el) === here ? 0 : 100000);
      if (score < bestScore) { bestScore = score; best = c.el; }
    }
    if (best) setCurrent(best);
  }
  function press(el) {
    const r = el.getBoundingClientRect();
    const at = { bubbles: true, cancelable: true, clientX: r.left + r.width / 2, clientY: r.top + r.height / 2, button: 0 };
    el.dispatchEvent(new PointerEvent('pointerdown', { ...at, pointerType: 'mouse', isPrimary: true }));
    el.dispatchEvent(new MouseEvent('mousedown', at));
    el.dispatchEvent(new PointerEvent('pointerup', { ...at, pointerType: 'mouse', isPrimary: true }));
    el.dispatchEvent(new MouseEvent('mouseup', at));
    el.click();
  }
  function activate() {
    const list = candidates();
    if (!valid(current, list)) { setCurrent(first(list)); return; }
    const el = current;
    if (el.matches('input[type="text"],input[type="search"],input[type="email"],input[type="password"],input[type="number"],input:not([type]),textarea,select')) { el.focus(); return; }
    press(el);
  }
  // left / right on a slider or a list changes it rather than moving the cursor
  function adjust(dir) {
    const el = current;
    if (el == null || (dir !== 'left' && dir !== 'right')) return false;
    const sign = dir === 'right' ? 1 : -1;
    if (el.matches('input[type="range"]')) {
      const min = Number(el.min || 0), max = Number(el.max || 100);
      const step = el.step && el.step !== 'any' ? Number(el.step) : 1;
      el.value = String(Math.min(max, Math.max(min, Number(el.value) + sign * Math.max(step, Math.round((max - min) / 20)))));
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
      return true;
    }
    if (el.matches('select') && el.options.length > 0) {
      el.selectedIndex = (el.selectedIndex + sign + el.options.length) % el.options.length;
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
      return true;
    }
    return false;
  }
  // B: Escape, as the keyboard; if nothing closed with it (the track list, some windows), the screen's own Back or
  // Close button (never a Quit: that would leave a race)
  const BACK_TEXT = /^(?:[←‹<\s]*(?:retour|back|fermer|close|annuler|cancel)|[×✕✖])$/i;
  function backButton(list) {
    let best = null;
    for (const { el } of list) {
      const text = (el.textContent || '').trim();
      const label = (el.getAttribute('aria-label') || el.title || '').trim();
      const cls = String(el.className || '');
      const named = text !== '' ? BACK_TEXT.test(text) : (label !== '' && BACK_TEXT.test(label)) || /(^|[-_\s])(back|close)([-_\s]|$)/i.test(cls);
      if (!named || /quit|exit|leave/i.test(text + label + cls)) continue;
      if (best == null || /back|retour/i.test(text + label + cls)) best = el;
    }
    return best;
  }
  function back() {
    const active = document.activeElement;
    if (active && active.matches && active.matches('input,textarea,select')) { active.blur(); return; }
    // the settings, a step at a time: a setting goes back to its section on the left, a section to the close cross
    // (the game's Cancel), and the cross closes them
    const settings = current && current.isConnected && current.closest('#ui .settings-menu-ui');
    if (settings) {
      const nav = settings.querySelector(':scope > .apex-settings-nav');
      if (nav && current.closest('.settings-menu-ui > .container')) { setCurrent(nav.querySelector('.selected') || nav.firstElementChild); return; }
      const cross = settings.querySelector('.button.cancel');
      if (cross && current !== cross) { setCurrent(cross); return; }
    }
    const before = candidates().map(c => c.el);
    tapKey('Escape');
    setTimeout(() => {
      const after = candidates();
      if (after.length !== before.length || after.some((c, i) => c.el !== before[i])) return;   // something closed
      const button = backButton(after);
      if (button) { setCurrent(button); activate(); }
    }, 350);
  }
  // LB / RB: the tab before / after the one selected, in the screen's tab bar (the settings' sections, the garage's
  // parts, the shop's pages, the track lists…); the cursor stays where it is
  const SELECTED = el => /(^|\s)(selected|active|current|on)(\s|$)/.test(String(el.className)) || el.getAttribute('aria-selected') === 'true';
  function tabBar(list) {
    const groups = new Map();
    for (const c of list) {
      const p = c.el.parentElement;
      if (p == null) continue;
      if (!groups.has(p)) groups.set(p, []);
      groups.get(p).push(c);
    }
    let best = null, bestScore = Infinity;
    for (const [p, items] of groups) {
      if (items.length < 2 || !items.some(c => SELECTED(c.el))) continue;
      const tabby = p.tagName === 'NAV' || p.getAttribute('role') === 'tablist' || /tab|nav/i.test(String(p.className)) || items.some(c => /tab/i.test(String(c.el.className)) || c.el.getAttribute('role') === 'tab');
      const top = Math.min(...items.map(c => c.r.top));
      if (!tabby && top > innerHeight * 0.25) continue;   // an option row (Off / On…), not tabs
      const score = (tabby ? 0 : 10000) + top;
      if (score < bestScore) { bestScore = score; best = items; }
    }
    if (best == null) return null;
    const spreadX = Math.max(...best.map(c => c.r.left)) - Math.min(...best.map(c => c.r.left));
    const spreadY = Math.max(...best.map(c => c.r.top)) - Math.min(...best.map(c => c.r.top));
    return best.sort((a, b) => (spreadX >= spreadY ? a.r.left - b.r.left : a.r.top - b.r.top)).map(c => c.el);
  }
  let lastTab = null;
  function switchTab(step) {
    const tabs = tabBar(candidates());
    if (tabs == null) return;
    // pressed again soon after, from the tab it went to (a scrolled panel, as the settings, lights its tabs only
    // once its scroll is done)
    let i = tabs.findIndex(SELECTED);
    if (lastTab && lastTab.parent === tabs[0].parentElement && performance.now() - lastTab.at < 1500) i = lastTab.index;
    const index = (i + step + tabs.length) % tabs.length;
    const next = tabs[index];
    lastTab = { parent: next.parentElement, index, at: performance.now() };
    const keep = current;
    press(next);
    setTimeout(() => { if (keep && keep !== next && !valid(keep, candidates())) setCurrent(null); }, 200);
  }
  function scroll(x, y) {
    const from = current && current.isConnected ? current : document.elementFromPoint(innerWidth / 2, innerHeight / 2);
    let box = from ? scroller(from) : null;
    if (box == null && from && /(auto|scroll)/.test(getComputedStyle(from).overflowY)) box = from;
    (box || document.scrollingElement).scrollBy(x * SCROLL_SPEED, y * SCROLL_SPEED);
  }

  // ---------------------------------------------------------------- the legend and the toast
  let hint = null, hintMode = null, hintTimer = 0;
  const chip = (button, text) => `<span><b>${nameOf(button)}</b>${text}</span>`;
  const actionButton = id => config.buttons[id];
  function showHint(mode) {
    if (hint == null) { hint = document.createElement('div'); hint.className = 'apx-pad-hint apx-off'; document.body.appendChild(hint); }
    const key = mode + raceMenu + family + JSON.stringify(config.buttons) + french();
    if (hintMode !== key) {
      hintMode = key;
      hint.classList.toggle('apx-menu', mode === 'menu');
      hint.innerHTML = mode === 'race'
        ? chip(actionButton('accelerate'), tr('Accélérer', 'Throttle')) + chip(actionButton('brake'), tr('Freiner', 'Brake'))
          + chip(actionButton('checkpoint'), tr('Dernier checkpoint', 'Last checkpoint')) + chip(actionButton('restart'), tr('Recommencer', 'Start over'))
          + chip(actionButton('menu'), tr('Menu', 'Menu'))
        : mode === 'pause'
          ? chip(B_A, tr('Valider', 'Select')) + chip(B_B, tr('Reprendre', 'Resume'))
          : mode === 'raceMenu'
            ? chip(B_A, tr('Valider', 'Select')) + chip(B_B, tr('Conduire', 'Drive'))
            : chip(B_A, tr('Valider', 'Select')) + chip(B_B, tr('Retour', 'Back')) + `<span><b>${nameOf(B_LB)}</b><b>${nameOf(B_RB)}</b>${tr('Onglets', 'Tabs')}</span>`;
    }
    hint.classList.remove('apx-off');
    clearTimeout(hintTimer);
    hintTimer = setTimeout(() => hint && hint.classList.add('apx-off'), HINT_MS);
  }
  function toast(text) {
    const el = document.createElement('div');
    el.className = 'apx-pad-toast';
    el.innerHTML = PAD_SVG;
    el.appendChild(document.createTextNode(text));
    document.body.appendChild(el);
    setTimeout(() => { el.style.opacity = '0'; }, 2200);
    setTimeout(() => el.remove(), 2700);
  }

  // ---------------------------------------------------------------- the settings menu: "Controller controls"
  // The game's controls section becomes "Keyboard controls"; ours follows it, built as the game builds its own rows
  // (its titles make the menu's tabs on the left: apex-screens.js)
  let settingsSeen = 0;
  let settingsRows = null;   // { [action]: button, deadZone, trigger, status }
  function settingsSection(menu) {
    const container = menu.querySelector(':scope > .container');
    if (container == null || container.querySelector(':scope > .apx-pad-title')) return;
    const titles = [...container.querySelectorAll(':scope > h2')];
    const keyboard = titles.find(h => {
      for (let e = h.nextElementSibling; e && e.tagName !== 'H2'; e = e.nextElementSibling) if (e.classList.contains('key-binding')) return true;
      return false;
    });
    if (keyboard == null) return;
    keyboard.textContent = tr('Commandes clavier', 'Keyboard controls');

    const add = el => { container.appendChild(el); return el; };
    const make = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; };
    add(make('h2', 'apx-pad-title', tr('Commandes manette', 'Controller controls')));
    const status = add(make('div', 'setting apx-pad-settings-note'));
    status.appendChild(make('p'));
    add(make('h3', null, tr('Course', 'Race')));
    settingsRows = { status: status.firstChild };
    // steering: the stick or the D-pad, always
    const steerRow = add(make('div', 'setting key-binding'));
    steerRow.appendChild(make('p', null, tr('Tourner', 'Turn')));
    const steerWrap = steerRow.appendChild(make('div', 'button-wrapper'));
    const steerButton = steerWrap.appendChild(make('button', 'button'));
    steerButton.disabled = true;
    settingsRows.steer = steerButton;
    for (const a of ACTIONS) {
      const row = add(make('div', 'setting key-binding'));
      row.appendChild(make('p', null, tr(a.fr, a.en)));
      const wrap = row.appendChild(make('div', 'button-wrapper'));
      const button = wrap.appendChild(make('button', 'button'));
      button.addEventListener('click', () => {
        if (capture && capture.button === button) { endCapture(); return; }
        endCapture();
        capture = { action: a.id, button, until: performance.now() + CAPTURE_MS };
        button.classList.add('apx-pad-wait');
        button.textContent = readPad() ? tr('Appuie sur un bouton…', 'Press a button…') : tr('Branche la manette…', 'Connect the controller…');
      });
      settingsRows[a.id] = button;
    }
    add(make('h3', null, tr('Sensibilité', 'Sensitivity')));
    const slider = (label, key, min, max) => {
      const row = add(make('div', 'setting'));
      row.appendChild(make('p', null, label));
      const input = row.appendChild(make('input'));
      input.type = 'range'; input.min = String(min); input.max = String(max); input.step = '1'; input.value = String(config[key]);
      const value = row.appendChild(make('span', 'apex-range-value', config[key] + ' %'));
      input.addEventListener('input', () => { config[key] = Number(input.value); value.textContent = input.value + ' %'; saveConfig(); });
      settingsRows[key] = input;
    };
    slider(tr('Zone morte du stick', 'Stick dead zone'), 'deadZone', 5, 60);
    slider(tr('Seuil des gâchettes', 'Trigger threshold'), 'trigger', 5, 90);
    const resetRow = add(make('div', 'setting'));
    resetRow.appendChild(make('p', null, tr('Commandes manette par défaut', 'Default controller controls')));
    const resetWrap = resetRow.appendChild(make('div', 'button-wrapper'));
    const reset = resetWrap.appendChild(make('button', 'button', tr('Réinitialiser', 'Reset')));
    reset.addEventListener('click', () => {
      endCapture();
      config = { deadZone: DEFAULTS.deadZone, trigger: DEFAULTS.trigger, buttons: Object.fromEntries(ACTIONS.map(a => [a.id, a.button])) };
      saveConfig();
      settingsRows.deadZone.value = String(config.deadZone); settingsRows.deadZone.nextElementSibling.textContent = config.deadZone + ' %';
      settingsRows.trigger.value = String(config.trigger); settingsRows.trigger.nextElementSibling.textContent = config.trigger + ' %';
      refreshSettings();
    });
    refreshSettings();
  }
  function refreshSettings() {
    if (settingsRows == null || !settingsRows.status.isConnected) { settingsRows = null; return; }
    const pad = readPad();
    settingsRows.status.textContent = pad
      ? tr('Manette : ', 'Controller: ') + pad.id.replace(/\s*\(.*$/, '')
      : tr('Aucune manette : branche-la puis appuie sur un bouton.', 'No controller: connect it, then press a button.');
    settingsRows.steer.textContent = tr('Stick gauche / croix', 'Left stick / D-pad');
    for (const a of ACTIONS) if (!(capture && capture.action === a.id)) settingsRows[a.id].textContent = nameOf(config.buttons[a.id]);
  }
  function endCapture() {
    if (capture == null) return;
    capture.button.classList.remove('apx-pad-wait');
    capture = null;
    refreshSettings();
  }
  // a button pressed while one of the settings waits: it is that action's; the action that had it takes the old one
  function captured(button) {
    const id = capture.action;
    const old = config.buttons[id];
    for (const a of ACTIONS) if (a.id !== id && config.buttons[a.id] === button) config.buttons[a.id] = old;
    config.buttons[id] = button;
    saveConfig();
    endCapture();
  }
  const settingsWatch = new MutationObserver(() => {
    const menu = document.querySelector('#ui .settings-menu-ui');
    if (menu) settingsSection(menu);
    else if (capture) endCapture();
  });
  window.addEventListener('DOMContentLoaded', () => {
    const ui = document.getElementById('ui');
    if (ui) settingsWatch.observe(ui, { childList: true, subtree: true });
  });

  // ---------------------------------------------------------------- the loop
  function readPad() {
    const list = navigator.getGamepads ? navigator.getGamepads() : [];
    let pad = null;
    for (const p of list) if (p && p.connected && (pad == null || p.timestamp > pad.timestamp)) pad = p;
    return pad;
  }
  function frame() {
    if (!polling) return;
    requestAnimationFrame(frame);
    const pad = readPad();
    if (pad == null) return;
    detectFamily(pad);
    const now = performance.now();
    const trigger = config.trigger / 100;
    const value = i => (pad.buttons[i] ? pad.buttons[i].value : 0);
    const on = pad.buttons.map((b, i) => (ANALOG.has(i) ? b.value > trigger : b.pressed || b.value > 0.5));
    const down = i => on[i] && !prev[i];
    const lx = pad.axes[0] || 0, ly = pad.axes[1] || 0, rx = pad.axes[2] || 0, ry = pad.axes[3] || 0;
    if (on.some(Boolean) || Math.abs(lx) > 0.3 || Math.abs(ly) > 0.3 || Math.abs(rx) > 0.3 || Math.abs(ry) > 0.3) lastUse = now;
    const ui = document.querySelector('#ui > .game-ui');
    if (ui !== gameUi) { gameUi = ui; padRun = false; }   // another game

    // a button of the settings waiting for the controller
    if (capture) {
      if (!capture.button.isConnected || now > capture.until) endCapture();
      else {
        const b = on.findIndex((x, i) => x && !prev[i]);
        prev = on;
        if (b >= 0) captured(b);
        return;
      }
    }
    if (settingsRows && now - settingsSeen > 1000) { settingsSeen = now; refreshSettings(); }

    const inRace = racing();
    const isPaused = paused();
    if (!inRace) raceMenu = false;
    if (inRace && down(config.buttons.menu)) {
      raceMenu = !raceMenu;
      if (raceMenu) { releaseAll(); setCurrent(null); move('down'); }
      else setCurrent(null);
      showHint(raceMenu ? 'raceMenu' : 'race');
    }
    if (isPaused && !wasPaused) {
      // paused: the cursor on the race's buttons (Settings, Garage…; Quit is one push to the left)
      const list = candidates();
      const bar = list.filter(c => c.el.closest('#ui > .game-ui .button-container') && !/quit|exit/i.test(c.el.textContent));   // not on Quit: one A too many would leave
      releaseAll();
      setCurrent(bar.length ? bar.sort((x, y) => x.r.left - y.r.left)[0].el : first(list));
      showHint('pause');
    }
    if (!isPaused && wasPaused && current) setCurrent(null);
    wasPaused = isPaused;
    const driving = inRace && !raceMenu;

    if (driving) {
      if (current) setCurrent(null);
      for (const a of ACTIONS) {
        const b = config.buttons[a.id];
        if (a.hold) {
          // a trigger lets go a little under its threshold (it does not flicker)
          const isOn = ANALOG.has(b) ? value(b) > (holding[a.id] ? trigger * 0.66 : trigger) : on[b];
          holding[a.id] = isOn;
          hold(a.act, isOn);
        } else if (down(b) && a.act != null) {
          if (a.id === 'restart') padRun = false;
          tap(a.act);
        }
      }
      // steering: the D-pad, or the stick past its dead zone (a little less to let go)
      const dz = config.deadZone / 100;
      let s = on[B_LEFT] ? -1 : on[B_RIGHT] ? 1 : 0;
      if (s === 0) s = Math.abs(lx) > (steer !== 0 ? dz * 0.7 : dz) ? Math.sign(lx) : 0;
      steer = s;
      hold(TURN_LEFT, s < 0);
      hold(TURN_RIGHT, s > 0);
      if (s !== 0 || holding.accelerate || holding.brake) padRun = true;
      if (down(config.buttons.accelerate) || down(config.buttons.checkpoint) || down(config.buttons.restart)) showHint('race');
      if (s !== 0 || holding.accelerate || holding.brake) padDrove = now;
      liveControls(now - padDrove < 4000);
    } else {
      if (held.size) releaseAll();
      // the direction pushed, with repeat while held
      let dir = null;
      if (on[B_UP] || ly < -NAV_STICK) dir = 'up';
      else if (on[B_DOWN] || ly > NAV_STICK) dir = 'down';
      else if (on[B_LEFT] || lx < -NAV_STICK) dir = 'left';
      else if (on[B_RIGHT] || lx > NAV_STICK) dir = 'right';
      const mode = isPaused ? 'pause' : raceMenu ? 'raceMenu' : 'menu';
      if (dir == null) repeat.dir = null;
      else if (dir !== repeat.dir) { repeat = { dir, next: now + REPEAT_FIRST }; if (!adjust(dir)) move(dir); showHint(mode); }
      else if (now >= repeat.next) { repeat.next = now + REPEAT_NEXT; if (!adjust(dir)) move(dir); }
      if (down(B_A)) { activate(); showHint(mode); }
      if (down(B_B)) {
        if (raceMenu) { raceMenu = false; setCurrent(null); }
        else if (isPaused) tap(8);
        else back();
      }
      if (down(B_START)) {
        if (ui) tap(8);
        else activate();
      }
      if (down(B_LB)) switchTab(-1);
      if (down(B_RB)) switchTab(1);
      if (Math.abs(rx) > 0.2 || Math.abs(ry) > 0.2) scroll(Math.abs(rx) > 0.2 ? rx : 0, Math.abs(ry) > 0.2 ? ry : 0);
      // the cursor is gone (its screen changed, its window closed): it comes back by itself on the new screen's main
      // button once it is drawn, if the controller is in use
      if (current && (!current.isConnected || !visible(current))) { setCurrent(null); relocateAt = now + 300; }
      if (relocateAt && now >= relocateAt) {
        relocateAt = 0;
        if (current == null && now - lastUse < 15000) { const list = candidates(); if (list.length) setCurrent(first(list)); }
      }
    }
    prev = on;
  }
  function start() {
    if (polling) return;
    polling = true;
    prev = [];
    requestAnimationFrame(frame);
  }
  function stop() {
    polling = false;
    releaseAll();
    setCurrent(null);
    if (hint) hint.classList.add('apx-off');
    refreshSettings();
  }

  window.addEventListener('gamepadconnected', event => {
    pads++;
    detectFamily(event.gamepad);
    toast(tr('Manette connectée', 'Controller connected') + (event.gamepad && event.gamepad.id ? ' : ' + event.gamepad.id.replace(/\s*\(.*$/, '') : ''));
    start();
    refreshSettings();
  });
  window.addEventListener('gamepaddisconnected', () => {
    pads = Math.max(0, pads - 1);
    toast(tr('Manette déconnectée', 'Controller disconnected'));
    if (readPad() == null) stop();
  });
  // the mouse takes over: the cursor goes away
  window.addEventListener('mousemove', event => {
    if (current && performance.now() - lastUse > 300 && (event.movementX || event.movementY)) setCurrent(null);
  }, { passive: true });
  // a start over from the keyboard: the next run is the keyboard's until the controller drives
  window.addEventListener('keydown', event => {
    if (!event.isTrusted) return;
    try { if (window.ApexSettings && window.ApexSettings.manager.checkKeyBinding(event, 5)) padRun = false; } catch (e) { /* settings not ready */ }
  }, true);
  // a controller already connected before the page (some browsers announce it only once a button is pressed)
  if (readPad() != null) start();

  // ---------------------------------------------------------------- the keys pressed, drawn as a controller
  // The game shows the four arrows of the car's controls (in a replay and while driving, apex-hud.js shows or hides
  // them). For a run driven with a controller they become a controller: the triggers light up while the car accelerates
  // or brakes, the stick leans the way it turns. As the physics, they are on or off: a replay only keeps that.
  // A run is a controller's when the server says so (its recording, patch_bundle.js) or when it was uploaded from this PC
  // after being driven with the controller (PAD_RUNS_KEY).
  const PAD_RUNS_KEY = 'goofytrack.gamepad.runs';
  const PAD_RUNS_MAX = 300;
  const padRuns = new Set();
  try { for (const h of JSON.parse(localStorage.getItem(PAD_RUNS_KEY)) || []) padRuns.add(h); } catch (e) { /* none */ }
  // a short hash of a recording (FNV-1a), enough to know it again
  function runHash(text) {
    let h = 0x811c9dc5;
    for (let i = 0; i < text.length; i++) { h ^= text.charCodeAt(i); h = Math.imul(h, 0x01000193); }
    return (h >>> 0).toString(36) + ':' + text.length.toString(36);
  }
  function markPad(recording, fromServer) {
    if (typeof recording !== 'string' || recording === '') return;
    const h = runHash(recording);
    if (padRuns.has(h)) return;
    padRuns.add(h);
    if (fromServer) return;   // the server tells it again each time
    try {
      const own = JSON.parse(localStorage.getItem(PAD_RUNS_KEY)) || [];
      own.push(h);
      localStorage.setItem(PAD_RUNS_KEY, JSON.stringify(own.slice(-PAD_RUNS_MAX)));
    } catch (e) { /* storage unavailable */ }
  }
  const padReplay = new WeakMap();   // a replay's recording -> it is a controller's
  function isPadReplay(entry) {
    const replay = entry && entry.settings && entry.settings.recording;   // the recording (entry.replay is its player)
    if (replay == null || typeof replay !== 'object') return false;
    if (replay.apexPad) return true;
    if (!padReplay.has(replay)) {
      let pad = false;
      try { pad = typeof replay.serialize === 'function' && padRuns.has(runHash(replay.serialize())); } catch (e) { /* not a recording */ }
      padReplay.set(replay, pad);
    }
    return padReplay.get(replay);
  }

  const VIS_SVG = '<svg class="apx-pad-vis-svg" viewBox="0 0 300 200" aria-hidden="true">'
    + '<g class="lt"><rect x="38" y="6" width="78" height="30" rx="9"/><text x="77" y="27">LT</text></g>'
    + '<g class="rt"><rect x="184" y="6" width="78" height="30" rx="9"/><text x="223" y="27">RT</text></g>'
    + '<path class="body" d="M70 46h160c26 0 44 16 50 42l14 62c6 28-24 46-44 26l-30-30H80l-30 30c-20 20-50 2-44-26l14-62c6-26 24-42 50-42Z"/>'
    + '<circle class="well" cx="96" cy="100" r="34"/>'
    + '<path class="arrow left" d="M44 100l14-11v22Z"/><path class="arrow right" d="M148 100l-14-11v22Z"/>'
    + '<circle class="knob" cx="96" cy="100" r="19"/>'
    + '<g class="face"><circle cx="214" cy="80" r="9"/><circle cx="196" cy="98" r="9"/><circle cx="232" cy="98" r="9"/><circle cx="214" cy="116" r="9"/></g>'
    + '</svg>';
  const visCss = document.createElement('style');
  visCss.textContent = ''
    + '.input-visualizer-ui.apx-pad-vis>div{display:none!important}'
    + '.input-visualizer-ui>.apx-pad-vis-svg{display:none}'
    + '.input-visualizer-ui.apx-pad-vis>.apx-pad-vis-svg{display:block;position:absolute;inset:0;width:100%;height:100%;overflow:visible}'
    + '.apx-pad-vis-svg .body{fill:var(--apx-glass-strong,rgba(10,12,17,.9));stroke:var(--apx-line-strong,rgba(255,255,255,.18));stroke-width:2}'
    + '.apx-pad-vis-svg rect{fill:var(--apx-glass-strong,rgba(10,12,17,.9));stroke:var(--apx-line-strong,rgba(255,255,255,.18));stroke-width:2;transition:fill .05s}'
    + '.apx-pad-vis-svg text{fill:var(--apx-fg-dim,rgba(243,245,248,.68));font:700 15px var(--apx-font-cond,"Barlow Condensed",sans-serif);text-anchor:middle;letter-spacing:.05em}'
    + '.apx-pad-vis-svg .on rect{fill:var(--apx-accent,#e00a14);stroke:var(--apx-accent,#e00a14)}'
    + '.apx-pad-vis-svg .on text{fill:#fff}'
    + '.apx-pad-vis-svg .well{fill:var(--apx-ink-950,#07080b);stroke:var(--apx-line,rgba(255,255,255,.09));stroke-width:2}'
    + '.apx-pad-vis-svg .knob{fill:var(--apx-ink-600,#2f3747);stroke:var(--apx-fg-subtle,rgba(243,245,248,.36));stroke-width:2;transition:transform .05s}'
    + '.apx-pad-vis-svg .knob.on{fill:var(--apx-accent,#e00a14);stroke:#fff}'
    + '.apx-pad-vis-svg .arrow{fill:var(--apx-fg-subtle,rgba(243,245,248,.36))}'
    + '.apx-pad-vis-svg .arrow.on{fill:var(--apx-accent,#e00a14)}'
    + '.apx-pad-vis-svg .face circle{fill:none;stroke:var(--apx-line-strong,rgba(255,255,255,.18));stroke-width:2}';
  document.head.appendChild(visCss);
  // draws the controls on the visualizer: as a controller (pad) or the game's arrows
  function drawControls(pad, controls) {
    const vis = document.querySelector('#ui .input-visualizer-ui');
    if (vis == null) return;
    vis.classList.toggle('apx-pad-vis', pad);
    if (!pad) return;
    let svg = vis.querySelector(':scope > .apx-pad-vis-svg');
    if (svg == null) { vis.insertAdjacentHTML('beforeend', VIS_SVG); svg = vis.querySelector(':scope > .apx-pad-vis-svg'); }
    const names = family === 'ps' ? ['L2', 'R2'] : ['LT', 'RT'];
    const lt = svg.querySelector('.lt'), rt = svg.querySelector('.rt');
    if (lt.lastChild.textContent !== names[0]) { lt.lastChild.textContent = names[0]; rt.lastChild.textContent = names[1]; }
    rt.classList.toggle('on', !!controls.up);
    lt.classList.toggle('on', !!controls.down);
    const turn = controls.left && !controls.right ? -1 : controls.right && !controls.left ? 1 : 0;
    const knob = svg.querySelector('.knob');
    knob.style.transform = 'translateX(' + (turn * 20) + 'px)';
    knob.classList.toggle('on', turn !== 0);
    svg.querySelector('.arrow.left').classList.toggle('on', turn < 0);
    svg.querySelector('.arrow.right').classList.toggle('on', turn > 0);
  }
  let replaySeen = 0;
  // a replay's frame (patch_bundle.js): the run watched, and its controls
  function replayInput(entry, controls) {
    replaySeen = performance.now();
    drawControls(isPadReplay(entry), controls || {});
  }
  // while driving: a controller while it drives (the arrows the game lit, read back)
  function liveControls(padDriving) {
    if (performance.now() - replaySeen < 500) return;
    const vis = document.querySelector('#ui .input-visualizer-ui');
    if (vis == null) return;
    const lit = c => vis.querySelector(':scope > .arrow-' + c)?.classList.contains('active');
    drawControls(padDriving, { up: lit('up'), down: lit('down'), left: lit('left'), right: lit('right') });
  }

  window.ApexGamepad = {
    markPad,
    replayInput,
    connected: () => readPad() != null,
    racing,
    // the run being uploaded was driven with the controller (patch_bundle.js, "leaderboards: upload")
    padRun: () => padRun,
    // the leaderboards' mark of a record set with a controller
    icon() {
      const span = document.createElement('span');
      span.className = 'apx-pad-icon';
      span.title = tr('Record fait à la manette', 'Set with a controller');
      span.innerHTML = PAD_SVG;
      return span;
    },
    // for testing without a controller
    _move: move, _activate: activate, _back: back, _current: () => current, _candidates: () => candidates().map(c => c.el), _tabs: () => tabBar(candidates()),
  };
})();
