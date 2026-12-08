// Liveries: three car designs kept per profile, picked in the garage. The garage only paints the car: its
// "Switch Profile" button becomes "Liveries", its Save no longer opens the name and flag window (that lives
// on the profile card, apex-account.js), and the cars parked beside the player's are its other liveries.
//
// Picking a livery puts it on the car at once (saved like the garage's Save, so the leaderboards show it);
// the garage's Save writes the car to the livery picked. An empty slot starts as a copy of the car.
//
// Stored in localStorage, synced with the account (apex-account.js):
//   goofytrack.liveries   { [profile token]: { active: 0..2, slots: [car style or null, ×3], names: [name or null, ×3] } }
//
// patch_bundle.js has the garage call garage(api) when it opens (api: get, set, save, dirty, parked, click; null
// when it closes), saved(token, style) after each Save, open() from its Liveries button and parked(i) for
// the cars beside the player's.
//
// The wing colour (Paint tab, fifth picker): until it is moved the wings take the pattern and the primary
// colour as before (wingHex null), the picker showing the colour the pattern mostly gives them; moved, it is
// the wings' own colour, and its "Auto" button goes back to the pattern. The garage's paint panel calls
// wingPicker(panel, element, picker) once, wingStyle(panel, style, picker) on each car it builds and
// wingShow(panel, style, picker) when it is handed a car; the panel keeps apxWing and apxWingHex.
//
// The helmet colour (Paint tab, sixth picker), made the same way: until it is moved the helmet keeps the colour
// its body gives it (helmetHex null: grey, the MP4/7A's yellow, the R26's blue), the picker showing it; moved, it
// is the helmet's own, and its "Origine" button goes back. helmetPicker, helmetStyle and helmetShow, called with
// the wing's; the panel keeps apxHelmetHex. Greyed out on the Laguna, whose driver cannot be seen.
(() => {
  'use strict';

  const KEY = 'goofytrack.liveries';
  const SLOTS = 3;
  const GAME = 'polytrack_v5_prod_';
  const french = () => String(window.apexLanguage || navigator.language || '').toLowerCase().startsWith('fr');
  const tr = (fr, en) => (french() ? fr : en);

  const readAll = () => { try { const v = JSON.parse(localStorage.getItem(KEY)); return v && typeof v === 'object' ? v : {}; } catch (e) { return {}; } };
  const writeAll = all => { try { localStorage.setItem(KEY, JSON.stringify(all)); } catch (e) { /* storage full */ } };

  // the profile picked in the game: { token, carStyle }
  function profile() {
    const picked = parseInt(localStorage.getItem(GAME + 'user_slot'), 10);
    for (const slot of [picked, 0, 1, 2]) {
      try {
        const p = Number.isInteger(slot) ? JSON.parse(localStorage.getItem(GAME + 'user_' + slot)) : null;
        if (p && typeof p.token === 'string') return p;
      } catch (e) { /* not a profile */ }
    }
    return null;
  }

  // the liveries of the profile picked, the first one being its car the first time
  function entry() {
    const p = profile();
    if (p == null) return null;
    const all = readAll();
    let e = all[p.token];
    if (!e || !Array.isArray(e.slots)) e = { active: 0, slots: [] };
    e.slots = Array.from({ length: SLOTS }, (_, i) => (typeof e.slots[i] === 'string' ? e.slots[i] : null));
    e.names = Array.from({ length: SLOTS }, (_, i) => (typeof e.names?.[i] === 'string' && e.names[i] ? e.names[i] : null));
    if (!(e.active >= 0 && e.active < SLOTS)) e.active = 0;
    // the car changed elsewhere (another PC, an older version): it is the livery picked
    if (typeof p.carStyle === 'string' && e.slots[e.active] !== p.carStyle) e.slots[e.active] = p.carStyle;
    if (JSON.stringify(all[p.token]) !== JSON.stringify(e)) { all[p.token] = e; writeAll(all); }
    return { token: p.token, ...e };
  }
  function store(e) {
    const all = readAll();
    all[e.token] = { active: e.active, slots: e.slots, names: e.names };
    writeAll(all);
  }

  // ---------------------------------------------------------------- the game's car thumbnails
  const CAR_THUMBNAIL = 3787, CAR_STYLE = 8724;     // webpack ids of PolyTrack 0.6.3
  let gameRequire = null;
  const gameModule = id => {
    if (gameRequire == null) window.webpackChunk.push([[Symbol('apex-livery')], {}, r => { gameRequire = r; }]);
    return gameRequire(id);
  };
  const thumbnail = style => gameModule(CAR_THUMBNAIL).F(gameModule(CAR_STYLE).A.deserializeSafe(style), { addCancelCallback() {} });

  // ---------------------------------------------------------------- the wing colour
  // the share of the secondary colour on the wings, by pattern (null until its picture is read): rows of the
  // front and rear wings in the patterns' texture space (build_patterns.js), across the width they cover
  const wingShare = new Map();
  const WING_AREAS = [[12, 90, 80, 940], [885, 1005, 345, 675]];   // [y0, y1, x0, x1] of 1024
  let wingPanel = null;   // { panel, picker } of the garage open
  function share(pattern) {
    if (wingShare.has(pattern)) return wingShare.get(pattern);
    wingShare.set(pattern, null);
    const url = gameModule(CAR_STYLE).A.patterns[pattern]?.url;
    if (url == null) return null;
    const img = new Image();
    img.addEventListener('load', () => {
      const size = 128, canvas = document.createElement('canvas');
      canvas.width = canvas.height = size;
      const g = canvas.getContext('2d', { willReadFrequently: true });
      g.drawImage(img, 0, 0, size, size);
      const data = g.getImageData(0, 0, size, size).data;
      let sum = 0, n = 0;
      for (const [y0, y1, x0, x1] of WING_AREAS)
        for (let y = Math.floor(y0 * size / 1024); y < Math.ceil(y1 * size / 1024); y++)
          for (let x = Math.floor(x0 * size / 1024); x < Math.ceil(x1 * size / 1024); x++) { sum += data[(y * size + x) * 4 + 1]; n++; }
      wingShare.set(pattern, sum / n / 255);
      // the picker of the garage open shows it, if it follows this pattern
      const w = wingPanel;
      if (w != null && w.panel.apxWingHex == null && w.panel.apxWingStyle?.pattern === pattern) show(w.panel, w.picker, autoHex(w.panel.apxWingStyle));
    });
    img.src = url;
    return null;
  }
  // the colour the pattern mostly gives the wings
  const autoHex = style => ((share(style.pattern) ?? 0) >= 0.5 ? style.secondaryHex : style.primaryHex);

  let showing = false;   // the picker is being set here: its change is not the player's
  function show(panel, picker, hex) {
    if (panel.apxWingTarget === hex && panel.apxWingShown != null) return;
    showing = true;
    try {
      panel.apxWingShown = null;
      picker.color = new picker.color.constructor(hex);
      panel.apxWingShown = picker.color.getHex();   // as the picker gives it back (it keeps HSV)
      panel.apxWingTarget = hex;
    } finally { showing = false; }
  }
  const markAuto = panel => panel.apxWingAuto?.classList.toggle('selected', panel.apxWingHex == null);
  // an icon's pattern keeps its colours, and its wings the pattern (patch_bundle.js, ICONS): the Primary, Secondary
  // and Wing pickers are greyed out while it is on the car, a note over them saying why, their colours kept for the
  // other patterns
  function lockPaint(panel, style) {
    const locked = gameModule(CAR_STYLE).A.isIcon?.(style.pattern) ?? false;
    const name = locked ? window.ApexRarity?.info(style.pattern)?.name : null;
    // (an icon, or a pattern that keeps its colours as they do: the Laguna GT Monaco GP's white, the Calibra's blue)
    const icon = window.ApexRarity?.info(style.pattern)?.rarity === 'icon';
    const text = icon ? tr(`Couleur d'origine de l'Icône « ${name} » : elle fait partie du design et ne se change pas.`,
      `The original colour of the Icon "${name}": it is part of the design and cannot be changed.`)
      : tr(`Couleur d'origine du motif « ${name} » : elle fait partie du design et ne se change pas.`,
        `The original colour of the pattern "${name}": it is part of the design and cannot be changed.`);
    for (const box of [panel.apxPrimaryBox, panel.apxPrimaryBox?.nextElementSibling, panel.apxWingBox]) {
      if (box == null) continue;
      box.classList.toggle('apx-locked', locked);
      let note = box.querySelector(':scope > .apx-lock-note');
      if (locked && note == null) { note = document.createElement('div'); note.className = 'apx-lock-note'; box.appendChild(note); }
      if (note != null) note.textContent = locked ? '🔒 ' + text : '';
    }
  }

  // ---------------------------------------------------------------- the helmet
  // build_car.js's helmet materials (linear), by body: the car's own, the MP4/7A, the R26, the Laguna, the Calibra
  const HELMET_LINEAR = [[0.85, 0.85, 0.85], [0.95, 0.62, 0.0], [0.03, 0.12, 0.48], [0.85, 0.85, 0.85], [0.85, 0.85, 0.85]];
  const NO_DRIVER = [3, 4];   // the road coupés, the Laguna and the Calibra (patch_bundle.js, ROAD_WINGS)
  const toSrgb = v => Math.round(255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - 0.055));
  const helmetDefault = body => { const c = HELMET_LINEAR[body] ?? HELMET_LINEAR[0]; return toSrgb(c[0]) << 16 | toSrgb(c[1]) << 8 | toSrgb(c[2]); };
  let helmetShowing = false;   // the picker is being set here: its change is not the player's
  function showHelmet(panel, picker, hex) {
    if (panel.apxHelmetTarget === hex && panel.apxHelmetShown != null) return;
    helmetShowing = true;
    try {
      panel.apxHelmetShown = null;
      picker.color = new picker.color.constructor(hex);
      panel.apxHelmetShown = picker.color.getHex();   // as the picker gives it back (it keeps HSV)
      panel.apxHelmetTarget = hex;
    } finally { helmetShowing = false; }
  }
  function markHelmet(panel, style) {
    panel.apxHelmetAuto?.classList.toggle('selected', panel.apxHelmetHex == null);
    const box = panel.apxHelmetBox;
    if (box == null) return;
    const locked = NO_DRIVER.includes(style.body ?? 0);
    box.classList.toggle('apx-locked', locked);
    let note = box.querySelector(':scope > .apx-lock-note');
    if (locked && note == null) { note = document.createElement('div'); note.className = 'apx-lock-note'; box.appendChild(note); }
    if (note != null) note.textContent = locked ? tr('Pas de pilote visible sur cette carrosserie : le casque ne se voit pas.', 'No driver can be seen on this body: the helmet does not show.') : '';
  }

  // ---------------------------------------------------------------- the garage
  let garage = null;
  let bypass = false;          // the next click on the button opens the game's profiles (profile card)
  let panel = null;

  const css = document.createElement('style');
  // the game's styles come later (the garage's chunk): hence !important
  css.textContent = '#ui .customization-ui > .profile-button-container{display:none!important}'   // name and flag: the profile card's
    + '.livery-ui .slot .name .badge{margin-left:10px;font-size:18px;opacity:.6}'
    // the pencil that renames a livery, and the field it opens in place of the name
    // (#ui is pointer-events:none and only the game's .button takes clicks: the pencil and the field must say so)
    + '.livery-ui .slot{position:relative}'
    + '.livery-ui .slot .apx-rename{position:absolute;z-index:2;right:14px;top:14px;width:34px;height:34px;padding:0;border:none;border-radius:8px;cursor:pointer;'
    + 'pointer-events:auto;font-size:17px;line-height:34px;color:#cfd3da;background:rgba(255,255,255,.08)}'
    + '.livery-ui .slot .apx-rename:hover{color:#fff;background:rgba(255,255,255,.18)}'
    + '.livery-ui .slot.apx-renaming .name-container{visibility:hidden}'
    + '.livery-ui .slot input.apx-livery-name{position:absolute;z-index:2;left:110px;right:14px;top:50%;transform:translateY(-50%);box-sizing:border-box;padding:4px 8px;'
    + 'pointer-events:auto;-webkit-user-select:text;user-select:text;font:inherit;font-size:24px;font-weight:700;'
    + 'color:#fff;background:rgba(0,0,0,.55);border:2px solid var(--accent-color,#e10600);border-radius:8px;outline:none}'
    // the wing picker's Auto button, in its title
    + '#ui .customization-panel-ui .color h2{position:relative}'
    + '#ui .customization-panel-ui .color h2 .apx-wing-auto{position:absolute;right:0;top:50%;transform:translateY(-50%);margin:0;padding:2px 8px;'
    + 'font:inherit;font-size:12px;letter-spacing:.06em;color:#cfd3da;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.25);border-radius:6px;cursor:pointer}'
    + '#ui .customization-panel-ui .color h2 .apx-wing-auto:hover{background:rgba(255,255,255,.16)}'
    + '#ui .customization-panel-ui .color h2 .apx-wing-auto.selected{color:#fff;background:var(--accent-color,#e10600);border-color:transparent}'
    // a picker an icon's pattern locks (lockPaint)
    + '#ui .customization-panel-ui .color{position:relative}'
    + '#ui .customization-panel-ui .color.apx-locked{pointer-events:none}'
    + '#ui .customization-panel-ui .color.apx-locked>:not(.apx-lock-note){opacity:.3;filter:grayscale(1)}'
    + '#ui .customization-panel-ui .color>.apx-lock-note{display:none}'
    + '#ui .customization-panel-ui .color.apx-locked>.apx-lock-note{display:flex;align-items:center;justify-content:center;position:absolute;inset:30px 8px 8px;'
    + 'padding:10px;border-radius:8px;text-align:center;font-size:14px;line-height:1.3;color:#fff;background:rgba(8,40,44,.88);box-shadow:inset 0 0 0 1px #22e6c8}';
  document.head.appendChild(css);

  // ---------------------------------------------------------------- another livery while driving (2.26)
  // F3 shows the profile's three liveries over the track: the one picked goes on the car at once and becomes the
  // profile's car, as in the garage (the leaderboards show it); a room sees it too (apex-room.js). Not in a GP or an
  // endurance room: everybody keeps the car they started with.
  const SWITCH_KEY = 'F3';
  let liveCar = null, liveSeen = 0, quick = null;
  const driving = () => liveCar != null && performance.now() - liveSeen < 1000;
  function closeQuick() { quick?.remove(); quick = null; }
  function switchTo(i) {
    const e = entry(), style = e && e.slots[i];
    closeQuick();
    if (style == null) return;
    e.active = i;
    store(e);
    try {
      const CarStyle = gameModule(CAR_STYLE).A, carStyle = CarStyle.deserializeSafe(style);
      const game = window.GoofyGame;
      if (game) {
        game.profiles.setCarStyle(carStyle);
        const p = game.profiles.getCurrentUserProfile();
        Promise.resolve(game.api?.submitUserProfile(p.token, p.nickname, p.countryCode, p.carStyle)).catch(err => console.warn('GoofyTrack livery: PolyTrack server', err));
      }
      liveCar?.setCarStyle(carStyle);
      window.ApexRoom?.carStyle?.(style);
    } catch (err) { console.warn('GoofyTrack livery: switch', err); }
  }
  function openQuick() {
    const ui = document.getElementById('ui');
    if (ui == null || viewing != null) return;
    closeQuick();
    quick = document.createElement('div');
    quick.className = 'apx-quick-livery';
    const card = quick.appendChild(document.createElement('div'));
    card.className = 'card';
    card.appendChild(document.createElement('div')).className = 'title';
    card.lastChild.textContent = tr('Changer de voiture', 'Change car');
    const locked = window.ApexRoom?.carLocked?.();
    if (locked) {
      card.appendChild(document.createElement('p')).textContent = tr('Pas pendant une endurance ni un tournoi officiel : chacun garde la voiture du départ.', 'Not during an endurance race or an official tournament: everybody keeps the car they started with.');
    } else {
      const e = entry();
      const row = card.appendChild(document.createElement('div'));
      row.className = 'slots';
      (e ? e.slots : []).forEach((style, i) => {
        const b = row.appendChild(document.createElement('button'));
        b.className = 'slot' + (i === e.active ? ' active' : '');
        b.disabled = style == null;
        const img = b.appendChild(document.createElement('img'));
        if (style != null) thumbnail(style).then(url => { img.src = url; }).catch(() => {});
        b.appendChild(document.createElement('span')).textContent = (i + 1) + '. ' + (e.names[i] || tr('Livrée ', 'Livery ') + (i + 1));
        b.addEventListener('click', () => switchTo(i));
      });
      card.appendChild(document.createElement('p')).textContent = tr('Touches 1, 2, 3 · F3 ou Échap pour fermer. Les livrées se préparent dans le garage.', 'Keys 1, 2, 3 · F3 or Escape to close. Liveries are made in the garage.');
    }
    quick.addEventListener('click', event => { if (event.target === quick) closeQuick(); });
    ui.appendChild(quick);
  }
  window.addEventListener('keydown', event => {
    if (event.code === SWITCH_KEY && !event.repeat) {
      if (quick != null) { event.preventDefault(); closeQuick(); return; }
      if (!driving() || panel != null) return;
      event.preventDefault();
      openQuick();
      return;
    }
    if (quick == null) return;
    const digit = /^Digit([123])$/.exec(event.code) || /^Numpad([123])$/.exec(event.code);
    if (event.code === 'Escape') { event.preventDefault(); event.stopImmediatePropagation(); closeQuick(); }
    else if (digit) { event.preventDefault(); event.stopImmediatePropagation(); if (!window.ApexRoom?.carLocked?.()) switchTo(Number(digit[1]) - 1); }
  }, true);
  css.textContent += '#ui .apx-quick-livery{position:absolute;inset:0;z-index:103;display:flex;align-items:center;justify-content:center;pointer-events:auto;background:rgba(8,10,14,.45)}'
    + '#ui .apx-quick-livery .card{display:flex;flex-direction:column;gap:12px;max-width:calc(100% - 32px);padding:18px 20px;border-radius:12px;color:#f3f5f8;background:rgba(10, 12, 17,.95);box-shadow:inset 0 0 0 1px rgba(255,255,255,.09),0 18px 50px rgba(0,0,0,.45)}'
    + '#ui .apx-quick-livery .title{font-size:20px;font-weight:800}'
    + '#ui .apx-quick-livery p{margin:0;font-size:13px;color:rgba(243,245,248,.7)}'
    + '#ui .apx-quick-livery .slots{display:flex;gap:10px;flex-wrap:wrap}'
    + '#ui .apx-quick-livery .slot{display:flex;flex-direction:column;align-items:center;gap:6px;width:150px;padding:8px;border:none;border-radius:10px;cursor:pointer;font:inherit;font-size:14px;font-weight:600;color:#f3f5f8;background:rgba(255,255,255,.06)}'
    + '#ui .apx-quick-livery .slot:hover{background:rgba(255,255,255,.12)}'
    + '#ui .apx-quick-livery .slot.active{box-shadow:inset 0 0 0 2px var(--accent-color,#e10600)}'
    + '#ui .apx-quick-livery .slot:disabled{opacity:.35;cursor:default}'
    + '#ui .apx-quick-livery .slot img{width:134px;height:84px;object-fit:contain}';

  // ---------------------------------------------------------------- the garage while driving (2.26)
  // The toolbar's Garage button, the in-game menu (apex-account.js) or F4 open the real garage over the game: the game
  // is paused (the car held, its sound off, its interface hidden) and comes back as it was when the garage is left,
  // with the car saved there. Not during a race (a Race room, apex-room.js) nor a special tournament's time trial. In a
  // room, the run starts again on the way back (a run paused for the garage is not a run).
  const GARAGE_KEY = 'F4';
  let over = null;                     // { car, hidden: [elements of the game's interface] } while the garage is up
  const garageAllowed = () => over == null && !window.apexGarageOpen && driving() && typeof window.apexOpenGarage === 'function'
    && !window.ApexRoom?.garageLocked?.() && !window.ApexTournament?.active?.();
  // A visit (2.27): another player's car, from their profile (apex-account.js, "Explore their garage"). The same garage,
  // from the menus too, showing their car (ApexLivery.garage: api.show, which leaves the garage unchanged, so nothing
  // is saved) with your liveries put away and only a "Back" bar on screen: the camera turns round the car as usual.
  let viewing = null;                  // { style, name, back } during a visit
  // A showcase (2.27): the player's own garage, their car and the two other liveries parked beside it, with none of the
  // garage's interface: the crates open there (apex-economy.js puts its scene on top, opened(); leave() goes back).
  // { showcase: true, opened, back }
  const viewAllowed = () => over == null && !window.apexGarageOpen && typeof window.apexOpenGarage === 'function'
    && !window.ApexRoom?.garageLocked?.() && !window.ApexTournament?.active?.();
  function openGarageOver(view = null) {
    if (view != null ? !viewAllowed() : !garageAllowed()) return false;
    const ui = document.getElementById('ui'), car = driving() ? liveCar : null;
    closeQuick();
    const before = ui ? [...ui.children].filter(e => e.style.display !== 'none') : [];
    over = { car, hidden: [] };
    viewing = view;
    window.apexGarageOpen = true;
    if (car != null) try { car.isPaused = true; car.audioVolume = 0; } catch (e) { /* not a car */ }
    window.ApexRoom?.muteRemotes?.(true);
    window.apexOpenGarage(() => {
      // the game's interface waits under the garage
      for (const e of before) if (e.isConnected) { e.style.display = 'none'; over.hidden.push(e); }
      if (viewing?.showcase) { ui?.classList.add('apex-garage-visit'); try { viewing.opened?.(); } catch (e) { console.warn('GoofyTrack garage: showcase', e); } }
      else if (viewing != null) visitBar();
    }, () => {
      const was = over, seen = viewing;
      over = null;
      viewing = null;
      window.apexGarageOpen = false;
      ui?.classList.remove('apex-garage-visit');
      ui?.querySelector(':scope > .apx-visit-bar')?.remove();
      for (const e of was.hidden) e.style.display = '';
      window.ApexRoom?.muteRemotes?.(false);
      if (was.car != null) {
        try {
          const style = window.GoofyGame?.profiles.getCurrentUserProfile().carStyle;
          if (style) { was.car.setCarStyle(style); window.ApexRoom?.carStyle?.(style.serialize()); }
          was.car.audioVolume = 1;
        } catch (e) { console.warn('GoofyTrack garage: back to the game', e); }
        window.ApexRoom?.garageClosed?.();
      }
      if (seen?.back) setTimeout(seen.back, 0);
    });
    return true;
  }
  // the visit's bar: whose garage, and Back (the garage's own Quit, hidden: nothing changed, so it asks nothing)
  function visitBar() {
    const ui = document.getElementById('ui');
    if (ui == null) return;
    ui.classList.add('apex-garage-visit');
    const bar = document.createElement('div');
    bar.className = 'apx-visit-bar';
    // the back button in a glass box, like the game's toolbars (the theme's .button)
    const tools = bar.appendChild(document.createElement('div'));
    tools.className = 'tools';
    const back = tools.appendChild(document.createElement('button'));
    back.className = 'button back';
    back.innerHTML = '<img class="button-icon" src="images/ui/back.svg" alt=""> ';
    back.append(document.createTextNode(tr('Retour au profil', 'Back to the profile')));
    back.addEventListener('click', leaveVisit);
    const title = bar.appendChild(document.createElement('div'));
    title.className = 'title';
    // as the editor's title: the name large, the flag beside it
    title.appendChild(document.createElement('div')).className = 'name';
    title.firstChild.textContent = tr('Garage de ', 'Garage of ') + (viewing.name || '?');
    if (viewing.info?.country) {
      const img = title.appendChild(document.createElement('img'));
      img.className = 'flag';
      img.src = 'images/countries/' + viewing.info.country + '.svg';
      img.alt = '';
      img.title = viewing.info.countryName || '';
    }
    const hint = bar.appendChild(document.createElement('div'));
    hint.className = 'hint';
    hint.textContent = tr('Glissez pour tourner autour de la voiture', 'Drag to turn round the car');
    ui.appendChild(bar);
  }
  function leaveVisit() {
    garage?.click();
    garage?.clean();                   // the panel counts the car shown as a change: nothing of it is kept
    document.querySelector('#ui .customization-ui > .top > button')?.click();
  }
  // Escape leaves the visit
  window.addEventListener('keydown', event => {
    if (viewing == null || viewing.showcase || event.key !== 'Escape') return;   // a showcase's scene has its own Escape
    event.preventDefault();
    event.stopImmediatePropagation();
    leaveVisit();
  }, true);
  const visitStyle = document.createElement('style');
  visitStyle.textContent = '#ui .customization-ui > .top > .apx-hidden-save{display:none!important}'
    + '#ui.apex-garage-visit .customization-ui > .top,'
    + '#ui.apex-garage-visit .customization-ui > .profile-button-container,'
    + '#ui.apex-garage-visit .customization-ui > .save-message,'
    + '#ui.apex-garage-visit .customization-ui > .customization-panel-ui{display:none!important}'
    + '#ui .apx-visit-bar{position:absolute;left:calc(16px + var(--safe-area-horizontal,0px));right:calc(16px + var(--safe-area-horizontal,0px));top:16px;z-index:20;display:flex;align-items:center;gap:18px;pointer-events:none;font-family:var(--apx-font,sans-serif);color:#f3f5f8}'
    + '#ui .apx-visit-bar .tools{display:flex;padding:10px;border-radius:var(--apx-r-lg,14px);background-color:var(--apx-glass,rgba(10, 12, 17,.72));-webkit-backdrop-filter:var(--apx-blur);backdrop-filter:var(--apx-blur);box-shadow:inset 0 0 0 1px var(--apx-line,rgba(255,255,255,.09));pointer-events:auto}'
    + '#ui .apx-visit-bar .tools .button{margin:0;font-size:18px;padding:8px 14px}'
    + '#ui .apx-visit-bar .tools .button>img.button-icon{width:20px;height:20px}'
    + '#ui .apx-visit-bar .title{font-size:24px;font-weight:800;text-shadow:0 2px 10px rgba(0,0,0,.6)}'
    + '#ui .apx-visit-bar .hint{margin-left:auto;font-size:14px;color:rgba(243,245,248,.8);text-shadow:0 1px 6px rgba(0,0,0,.7)}';
  document.head.appendChild(visitStyle);
  // the toolbar's Garage button: greyed out where the garage cannot open
  setInterval(() => {
    const allowed = garageAllowed() || over != null;
    for (const b of document.querySelectorAll('#ui .apex-garage-button')) {
      b.disabled = !allowed;
      b.title = allowed ? tr('Garage (F4) : le jeu est mis en pause', 'Garage (F4): the game is paused') : tr('Pas pendant une course ni un tournoi', 'Not during a race or a tournament');
    }
  }, 500);
  window.addEventListener('keydown', event => {
    if (event.code !== GARAGE_KEY || event.repeat || over != null) return;
    if (openGarageOver()) event.preventDefault();
  }, true);
  // a car style with the parts its account does not own put back to the basics (2.27: the items are won in the
  // crates; those of the cars driven before were taken back): the first of each kind, the F1's own body
  const PARTS = [['pattern', 1], ['rims', 2], ['exhaust', 3], ['wing', 19], ['body', 20]];
  function stripStyle(style) {
    const owned = window.ApexRarity?.owned;
    if (typeof style !== 'string' || style === '' || owned == null || window.ApexAccount?.inventory == null) return style;
    try {
      const bytes = [...atob(style.replace(/-/g, '+').replace(/_/g, '/'))].map(c => c.charCodeAt(0));
      let changed = false;
      for (const [kind, at] of PARTS) {
        if (at >= bytes.length) continue;
        const index = kind === 'wing' ? bytes[at] & 127 : bytes[at];
        // the icons have their own lock (the account's unlocks): left as they are
        if (owned(kind, index) || window.ApexRarity.info?.(index, kind)?.unlock != null) continue;
        bytes[at] = kind === 'wing' ? bytes[at] & 128 : 0;
        changed = true;
      }
      return changed ? btoa(String.fromCharCode(...bytes)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '') : style;
    } catch (e) { return style; }
  }
  // every car of this PC: the profile's (worn at once), its liveries, the other profiles' and their liveries
  function stripAll() {
    if (window.ApexAccount?.inventory == null) return false;
    let changed = false;
    const p = profile(), now = p?.carStyle, fixed = stripStyle(now);
    if (fixed !== now && window.ApexGarage.wear(fixed)) changed = true;
    const all = readAll();
    for (const e of Object.values(all)) {
      if (!Array.isArray(e?.slots)) continue;
      e.slots = e.slots.map(s => { const f = stripStyle(s); if (f !== s) changed = true; return f; });
    }
    writeAll(all);
    for (let i = 0; i < 3; i++) {
      try {
        const other = JSON.parse(localStorage.getItem(GAME + 'user_' + i));
        if (other == null || other.token === p?.token || typeof other.carStyle !== 'string') continue;
        const f = stripStyle(other.carStyle);
        if (f !== other.carStyle) { other.carStyle = f; localStorage.setItem(GAME + 'user_' + i, JSON.stringify(other)); changed = true; }
      } catch (e) { /* not a profile */ }
    }
    return changed;
  }
  window.ApexGarage = {
    open: () => openGarageOver(),
    allowed: garageAllowed,
    // another player's car (a serialized car style), from their profile; back: called once the visit is left
    view: (style, name, back, info = {}) => typeof style === 'string' && style !== '' && openGarageOver({ style, name, back, info }),
    // the player's own cars, the garage's interface hidden (opened: once it is up; back: once it is left)
    showcase: (opened, back) => openGarageOver({ showcase: true, opened, back }),
    leave: () => { if (viewing != null) leaveVisit(); },
    viewAllowed,
    stripStyle,
    stripAll,
    // a car style put on the profile's car, its livery picked taking it (2.27, apex-economy.js: an item just won,
    // "Équiper"); false when the game is not ready
    wear(style) {
      try {
        const game = window.GoofyGame;
        if (game == null || typeof style !== 'string' || style === '') return false;
        const carStyle = gameModule(CAR_STYLE).A.deserializeSafe(style);
        game.profiles.setCarStyle(carStyle);
        const p = game.profiles.getCurrentUserProfile();
        Promise.resolve(game.api?.submitUserProfile(p.token, p.nickname, p.countryCode, p.carStyle)).catch(err => console.warn('GoofyTrack livery: PolyTrack server', err));
        liveCar?.setCarStyle(carStyle);
        window.ApexRoom?.carStyle?.(style);
        const e = entry();
        if (e != null) { e.slots[e.active] = style; store(e); }
        return true;
      } catch (err) { console.warn('GoofyTrack livery: wear', err); return false; }
    },
  };

  function close() {
    if (panel == null) return;
    panel.remove();
    panel = null;
    window.removeEventListener('keydown', onKey, true);
  }
  function onKey(event) {
    if (event.code !== 'Escape' || event.target?.classList?.contains('apx-livery-name')) return;   // the name field's own Escape
    event.preventDefault();
    event.stopImmediatePropagation();   // not the garage's own Escape (exit)
    close();
  }

  function pick(i) {
    const e = entry();
    if (garage == null || e == null) return;
    if (i !== e.active) {
      if (garage.dirty()) garage.save();          // the changes made go to the livery they were made on
      const now = entry();
      now.active = i;
      if (now.slots[i] == null) now.slots[i] = garage.get();
      store(now);
      garage.set(now.slots[i]);
    }
    garage.save();
    garage.parked();
    close();
    historyStart();                    // another livery: its own history
  }

  const NAME_LENGTH = 24;
  const nameOf = (e, i) => e.names[i] || tr('Livrée ', 'Livery ') + (i + 1);
  // the pencil beside a livery: its name becomes a field, Enter or leaving it keeps the name, Escape gives up
  function renameButton(slot, i) {
    const pencil = document.createElement('button');
    pencil.className = 'apx-rename';
    pencil.textContent = '✎';
    pencil.title = tr('Renommer la livrée', 'Rename the livery');
    pencil.addEventListener('click', event => {
      event.stopPropagation();
      const e = entry();
      if (e == null) return;
      const field = document.createElement('input');
      Object.assign(field, { className: 'apx-livery-name', type: 'text', value: e.names[i] || '', placeholder: nameOf(e, i), maxLength: NAME_LENGTH, spellcheck: false });
      let done = false;
      const finish = keep => {
        if (done) return;
        done = true;
        if (keep) {
          const now = entry();
          if (now != null) { now.names[i] = field.value.trim().slice(0, NAME_LENGTH) || null; store(now); }
        }
        if (panel != null) open();   // drawn again, with the new name
      };
      field.addEventListener('keydown', event => {
        event.stopPropagation();   // not the game's keys (the garage's Escape, driving keys)
        if (event.key === 'Enter') finish(true);
        if (event.key === 'Escape') finish(false);
      });
      field.addEventListener('blur', () => finish(true));
      field.addEventListener('click', event => event.stopPropagation());
      field.addEventListener('mousedown', event => event.stopPropagation());
      // over the name, not inside the livery's button (a field in a button loses its clicks)
      slot.classList.add('apx-renaming');
      slot.appendChild(field);
      pencil.remove();
      field.focus();
      field.select();
    });
    slot.appendChild(pencil);
  }

  // the window, made like the game's profile list (its styles)
  function open() {
    if (bypass) { bypass = false; return false; }
    const e = entry();
    if (garage == null || e == null) return false;
    close();
    const ui = document.getElementById('ui');
    panel = document.createElement('div');
    panel.className = 'profile-selection-ui livery-ui';
    const background = document.createElement('div');
    background.className = 'background';
    background.addEventListener('click', close);
    const box = document.createElement('div');
    box.className = 'container';
    const top = document.createElement('div');
    top.className = 'top-bar';
    const title = document.createElement('h2');
    title.textContent = tr('Livrées', 'Liveries');
    top.appendChild(title);
    box.appendChild(top);

    for (let i = 0; i < SLOTS; i++) {
      const style = i === e.active ? garage.get() : e.slots[i];   // the car as it is now, saved or not
      const slot = document.createElement('div');
      slot.className = 'slot';
      const button = document.createElement('button');
      button.className = 'button main' + (i === e.active ? ' selected' : '');
      button.addEventListener('click', () => { garage?.click(); pick(i); });
      const images = document.createElement('div');
      images.className = 'image-container';
      const placeholder = document.createElement('img');
      placeholder.className = 'placeholder show';
      placeholder.src = 'images/car_thumbnail_placeholder.png';
      images.appendChild(placeholder);
      if (style != null) {
        const img = document.createElement('img');
        thumbnail(style).then(url => { if (!url) return; img.src = url; placeholder.classList.remove('show'); img.classList.add('show'); }).catch(() => {});
        images.appendChild(img);
      }
      const names = document.createElement('div');
      names.className = 'name-container';
      const name = document.createElement('span');
      name.className = 'name' + (style == null ? ' empty' : '');
      name.textContent = style == null ? tr('Vide : nouvelle livrée', 'Empty: new livery') : nameOf(e, i);
      if (i === e.active) {
        const badge = document.createElement('span');
        badge.className = 'badge';
        badge.textContent = tr('sur la voiture', 'on the car');
        name.appendChild(badge);
      }
      // its body and its pattern, each in the colour of its rarity (apex-rarity.js): the livery is known at a glance
      const parts = style == null ? null : window.ApexRarity?.partsOf?.(style);
      const shown = parts == null ? [] : [parts.body, parts.pattern].filter(p => p != null);
      if (shown.length > 0) {
        const line = document.createElement('span');
        line.className = 'pattern';
        line.title = shown.map(p => `${p.name} · ${p.rarityName}`).join('\n');
        shown.forEach((p, k) => {
          if (k > 0) {
            const sep = line.appendChild(document.createElement('span'));
            sep.className = 'sep';
            sep.textContent = ' · ';
          }
          const part = line.appendChild(document.createElement('span'));
          part.style.color = p.color;
          part.textContent = p.name;
        });
        name.appendChild(line);
      }
      names.appendChild(name);
      button.append(images, names);
      slot.appendChild(button);
      if (style != null) renameButton(slot, i);
      box.appendChild(slot);
    }

    const bottom = document.createElement('div');
    bottom.className = 'bottom-bar';
    const closeButton = document.createElement('button');
    closeButton.className = 'button';
    closeButton.innerHTML = '<img class="button-icon" src="images/cancel.svg"> ';
    closeButton.append(document.createTextNode(tr('Fermer', 'Close')));
    closeButton.addEventListener('click', () => { garage?.click(); close(); });
    bottom.appendChild(closeButton);
    box.appendChild(bottom);

    panel.append(background, box);
    ui.appendChild(panel);
    window.addEventListener('keydown', onKey, true);
    return true;
  }

  // ---------------------------------------------------------------- saved as it is made, undo and redo (2.29)
  // While the garage is open (not a visit nor a showcase) the car is watched: once a change has settled (SETTLE ms
  // with no other, so a colour dragged is one step) it is saved (the garage's own Save, its "Car saved!" shown) and
  // kept in the history. Annuler / Remettre, in the garage's top bar (and Ctrl+Z / Ctrl+Y), walk that history, each
  // step saved too. Picking another livery starts a new history.
  const SETTLE = 700, HISTORY = 60;
  let history = null;                  // { steps: [styles], at, pending, since, undo, redo } while the garage is up
  function historyStart() {
    if (garage == null) { history = null; return; }
    let now = null;
    try { now = garage.get(); } catch (e) { /* not built yet */ }
    history = { steps: now == null ? [] : [now], at: now == null ? -1 : 0, pending: null, since: 0, undo: history?.undo, redo: history?.redo };
    historyButtons();
  }
  const historyOn = () => garage != null && history != null && (viewing == null) && document.querySelector('#ui .customization-ui') != null;
  function historyTick() {
    if (!historyOn()) return;
    if (history.undo == null || !history.undo.isConnected) historyButtons();
    let now;
    try { now = garage.get(); } catch (e) { return; }
    if (history.at < 0) { history.steps = [now]; history.at = 0; historyButtons(); return; }
    if (now === history.steps[history.at]) {
      history.pending = null;
      if (garage.dirty()) garage.save();     // back to the step kept (a colour put back as it was): saved as it is
      return;
    }
    if (now !== history.pending) { history.pending = now; history.since = performance.now(); return; }
    if (performance.now() - history.since < SETTLE) return;
    // settled: a new step (the steps undone before it are dropped), saved
    history.steps.splice(history.at + 1);
    history.steps.push(now);
    if (history.steps.length > HISTORY) history.steps.shift();
    history.at = history.steps.length - 1;
    history.pending = null;
    garage.save();
    historyButtons();
  }
  function historyGo(by) {
    if (!historyOn()) return;
    const to = history.at + by;
    if (to < 0 || to >= history.steps.length) return;
    garage.click();
    history.at = to;
    history.pending = null;
    garage.set(history.steps[to]);
    garage.save();
    historyButtons();
  }
  // the two buttons, after the garage's own (Exit, Save, Default)
  function historyButtons() {
    if (history == null) return;
    const top = document.querySelector('#ui .customization-ui > .top');
    if (top == null) return;
    // the garage's own Save: of no use any more (saved as it is made, "Car saved!" shown at the bottom)
    top.querySelector(':scope > button > img[src$="save.svg"]')?.parentElement.classList.add('apx-hidden-save');
    const make =(cls, icon, label, title, by) => {
      let b = top.querySelector(':scope > .' + cls);
      if (b == null) {
        b = document.createElement('button');
        b.className = 'button ' + cls;
        b.innerHTML = `<img class="button-icon" src="images/${icon}.svg"> `;
        b.append(document.createTextNode(label));
        b.title = title;
        b.addEventListener('click', () => historyGo(by));
        const right = top.querySelector(':scope > .button.right');
        right ? top.insertBefore(b, right) : top.appendChild(b);
      }
      return b;
    };
    history.undo = make('apx-undo', 'undo', tr('Annuler', 'Undo'), tr('Annuler la dernière modification (Ctrl+Z)', 'Undo the last change (Ctrl+Z)'), -1);
    history.redo = make('apx-redo', 'redo', tr('Remettre', 'Redo'), tr('Remettre la modification annulée (Ctrl+Y)', 'Redo the change undone (Ctrl+Y)'), 1);
    history.undo.disabled = !(history.at > 0);
    history.redo.disabled = !(history.at >= 0 && history.at < history.steps.length - 1);
  }
  setInterval(historyTick, 150);
  // leaving (Exit, Escape) right after a change: saved first, so the garage asks nothing
  const flush = () => { if (historyOn() && garage.dirty()) { garage.save(); history.pending = null; } };
  document.addEventListener('click', event => {
    if (event.target?.closest?.('#ui .customization-ui > .top > button:first-child')) flush();
  }, true);
  window.addEventListener('keydown', event => { if (event.code === 'Escape' && !document.querySelector('#ui .livery-ui')) flush(); }, true);
  window.addEventListener('keydown', event => {
    if (!historyOn() || !(event.ctrlKey || event.metaKey) || event.altKey || event.target?.closest?.('input, textarea')) return;
    const key = event.key.toLowerCase();
    const by = key === 'z' ? (event.shiftKey ? 1 : -1) : key === 'y' ? 1 : 0;
    if (by === 0) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    historyGo(by);
  }, true);

  window.ApexLivery = {
    // the car being driven, every frame (patch_bundle.js): F3 works while it is fresh
    drivingCar(car) { liveCar = car; liveSeen = performance.now(); },
    // the garage's camera, every frame (patch_bundle.js): the picture shifted right by half the left panel, so the
    // car sits in the middle of the space left free (eased, as the panel changes from one tab to another)
    frame(camera) {
      if (camera?.setViewOffset == null) return;
      const w = window.innerWidth, h = window.innerHeight;
      const side = document.querySelector('#ui .customization-panel-ui > :is(.options-panel, .color-panel):not(.hidden)');
      const goal = side != null ? Math.max(0, side.getBoundingClientRect().right) / 2 : 0;
      const at = camera.apexShift ?? goal;
      const shift = Math.abs(goal - at) < 0.5 ? goal : at + (goal - at) * 0.2;
      if (shift === camera.apexShift && w === camera.apexW && h === camera.apexH) return;
      camera.apexShift = shift; camera.apexW = w; camera.apexH = h;
      camera.setViewOffset(w, h, -shift, 0, w, h);
      camera.updateProjectionMatrix();
    },
    garage(api) {
      garage = api;
      if (api == null) { close(); wingPanel = null; history = null; return; }
      entry();
      if (viewing != null && !viewing.showcase) try { api.show(viewing.style); } catch (e) { console.warn('GoofyTrack garage: the visited car', e); }
      history = null;
      setTimeout(historyStart, 0);     // once the garage's interface is up
    },
    open,
    label: () => tr('Livrées', 'Liveries'),
    // after the garage's Save: the car is the livery picked
    saved(token, style) {
      const e = entry();
      if (e == null || e.token !== token) return;
      e.slots[e.active] = style;
      store(e);
    },
    // the car parked at place i beside the player's: the other liveries (null: none there)
    parked(i) {
      if (viewing != null && !viewing.showcase) return null;    // a visit: the other player's car alone
      const e = entry();
      return e == null || i >= SLOTS || i === e.active ? null : e.slots[i];
    },
    // the profile card's "Switch profile": the game's own profile list, through the garage's button
    switchProfile() { bypass = true; },
    wingLabel: () => tr('Aileron', 'Wing'),
    // the wing picker's box: its Auto button (the pattern's colours)
    wingPicker(panel, element, picker) {
      wingPanel = { panel, picker };
      const button = document.createElement('button');
      button.className = 'apx-wing-auto selected';
      button.textContent = 'Auto';
      button.title = tr('L\'aileron prend le motif et la couleur principale', 'The wings take the pattern and the primary colour');
      button.addEventListener('click', () => {
        garage?.click();
        panel.apxWingHex = null;
        panel.apxWingTarget = undefined;
        panel.apxWingShown = null;
        picker.color = picker.color;   // the panel builds the car again (wingStyle), now with the pattern's wings
      });
      element.querySelector('h2')?.appendChild(button);
      panel.apxWingAuto = button;
      panel.apxWingBox = element;
      panel.apxPrimaryBox = element.parentElement?.firstElementChild;   // Primary, the first of the left column
      for (let i = 0; i < gameModule(CAR_STYLE).A.patterns.length; i++) share(i);   // read before they are picked
    },
    // the car the panel built: its wing, and the colour the picker was moved to
    wingStyle(panel, style, picker) {
      if (picker != null && panel.apxWingShown != null && picker.color.getHex() !== panel.apxWingShown) {
        panel.apxWingHex = picker.color.getHex();
        panel.apxWingShown = panel.apxWingHex;
        panel.apxWingTarget = panel.apxWingHex;
      }
      style.wing = panel.apxWing ?? 0;
      style.wingHex = panel.apxWingHex ?? null;
      style.body = panel.apxBody ?? 0;
      panel.apxWingStyle = style;
      if (picker != null && style.wingHex == null && !showing) show(panel, picker, autoHex(style));
      markAuto(panel);
      lockPaint(panel, style);
    },
    // the car handed to the panel (it has set apxWing and apxWingHex from it)
    wingShow(panel, style, picker) {
      if (picker == null) return;
      panel.apxWingStyle = style;
      panel.apxWingTarget = undefined;
      show(panel, picker, style.wingHex ?? autoHex(style));
      markAuto(panel);
      lockPaint(panel, style);
    },
    bodyLabel: () => tr('Carrosserie', 'Body'),
    helmetLabel: () => tr('Casque', 'Helmet'),
    // the helmet picker's box: its Origine button (the body's helmet colour)
    helmetPicker(panel, element, picker) {
      const button = document.createElement('button');
      button.className = 'apx-wing-auto selected';
      button.textContent = tr('Origine', 'Default');
      button.title = tr('Le casque garde la couleur d\'origine de la carrosserie', 'The helmet keeps the colour the body gives it');
      button.addEventListener('click', () => {
        garage?.click();
        panel.apxHelmetHex = null;
        panel.apxHelmetTarget = undefined;
        panel.apxHelmetShown = null;
        picker.color = picker.color;   // the panel builds the car again (helmetStyle), now with the body's helmet
      });
      element.querySelector('h2')?.appendChild(button);
      panel.apxHelmetAuto = button;
      panel.apxHelmetBox = element;
    },
    // the car the panel built (wingStyle has put its body on): the colour the picker was moved to
    helmetStyle(panel, style, picker) {
      if (picker != null && panel.apxHelmetShown != null && picker.color.getHex() !== panel.apxHelmetShown) {
        panel.apxHelmetHex = picker.color.getHex();
        panel.apxHelmetShown = panel.apxHelmetHex;
        panel.apxHelmetTarget = panel.apxHelmetHex;
      }
      style.helmetHex = panel.apxHelmetHex ?? null;
      if (picker != null && style.helmetHex == null && !helmetShowing) showHelmet(panel, picker, helmetDefault(style.body ?? 0));
      markHelmet(panel, style);
    },
    // the car handed to the panel (it has set apxHelmetHex from it)
    helmetShow(panel, style, picker) {
      if (picker == null) return;
      panel.apxHelmetTarget = undefined;
      showHelmet(panel, picker, style.helmetHex ?? helmetDefault(style.body ?? 0));
      markHelmet(panel, style);
    },
  };
})();
