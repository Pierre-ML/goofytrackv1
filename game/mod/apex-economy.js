// The Goofy Coins (GC, 2.27) and the Boutique. A "Boutique" tile on the home screen (before Play) opens the shop, a
// screen of its own; the balance stays on the home screen too (the gold pill at the top right, under the rankings).
// The server keeps the coins, draws the crates and decides what each thing is worth (server/economy.js); this only
// shows it and says what happened:
//   - Crates: buy one (Épique, Légendaire), or open a free one (of the day, of the week, the Secret one of a special
//     tournament); a click on a crate shows its odds. It opens in the pit lane of the Monaco
//     GP (showScene): a click opens the crate, three cards fly out face down, and the player turns them over one by one,
//     each with the show of its rarity (the rarer, the longer and the brighter; the stands go dark for the rarest),
//     then may put the item on the car at once. A new item goes to the garage (apex-rarity.js stops locking it); one
//     already owned is a duplicate (fragments, for the Making tab, only when the server has them on: rules.making);
//   - Recycling: the copies of an item drawn again; three of them mix into one card (opened as a crate is), with
//     better odds than a crate's and never of a lower rarity (server/economy.js, scrap());
//   - Making: the items not owned yet, made with fragments (hidden while the server has them off);
//   - Earning: how coins are won, with the day's counts.
// Every item is shown as it looks: the player's own car wearing it (ApexAccount.carImage, seen from where the part is).
// The gains are announced as they come (ApexAlert, apex-account.js): with each presence (the day's visit, a badge, a
// race paid on another player's report, a tournament), and at once for a race (apex-room.js) or a track finished
// alone (finished(), called by apex-hud.js at the finish line). A crate waiting to be opened is announced like a badge
// won (checkCrates).
(() => {
  'use strict';

  const french = () => String(window.apexLanguage || navigator.language || '').toLowerCase().startsWith('fr');
  const tr = (fr, en) => (french() ? fr : en);
  const number = n => Math.round(n).toLocaleString(french() ? 'fr-FR' : 'en-GB');
  const plural = (n, one, many) => (n > 1 ? many : one);
  const RANKS = ['common', 'rare', 'veryRare', 'epic', 'legendary', 'mythic'];
  const KINDS = { body: () => tr('Carrosserie', 'Body'), pattern: () => tr('Motif', 'Pattern'), wing: () => tr('Aileron', 'Wing'),
    exhaust: () => tr('Échappement', 'Exhaust'), rims: () => tr('Jantes', 'Rims') };
  const KIND_ICONS = { body: '🏎️', pattern: '🎨', wing: '🪽', exhaust: '💨', rims: '🛞' };

  const el = (parent, tag, cls, text) => {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    if (parent) parent.appendChild(e);
    return e;
  };
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const eco = () => window.ApexAccount?.economy ?? null;
  const rarityOf = r => window.ApexRarity?.RARITIES?.[r] ?? { fr: r, en: r, color: '#9aa1ab' };
  const rarityName = r => tr(rarityOf(r).fr, rarityOf(r).en);
  const making = e => e?.rules?.making === true;      // the fragments and the Making tab (off on the server for now)
  // an item by id ('pattern:12'): its name, kind and rarity
  function itemOf(id) {
    const [kind, index] = String(id).split(':');
    const i = window.ApexRarity?.info(Number(index), kind);
    return i == null ? null : { id, kind, index: Number(index), ...i };
  }

  // ---------------------------------------------------------------- the items, as they look
  // The player's car (the profile picked in the game) with the item on it, drawn by the game's own thumbnail renderer,
  // from where the part shows best. Car style bytes: 1 pattern, 2 rims, 3 exhaust, 19 wing (its high bit is something
  // else, kept), 20 body; a style saved before the wings and bodies is shorter: filled with zeros (the F1's own).
  const VIEWS = {
    body: { position: [-1000, 550, 800], look: [0, 0.2, 0], zoom: 0.5 },
    pattern: { position: [-1000, 550, 800], look: [0, 0.2, 0], zoom: 0.5 },
    wing: { position: [900, 600, -1000], look: [0, 0.5, -1.5], zoom: 0.7 },
    exhaust: { position: [500, 420, -1000], look: [0, 0.35, -1.6], zoom: 0.72 },
    rims: { position: [-1000, 150, 250], look: [0, 0.3, 1.62], zoom: 1.1 },
  };
  const BYTE = { pattern: 1, rims: 2, exhaust: 3, wing: 19, body: 20 };
  const DEFAULT_STYLE = 'AAAAAEAlX____xMTE2ZmZg';     // the game's first car
  const fromBase64 = s => Uint8Array.from(atob(String(s).replace(/-/g, '+').replace(/_/g, '/')), c => c.charCodeAt(0));
  const toBase64 = b => btoa(String.fromCharCode(...b)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  function previewStyle(kind, index) {
    let base = null;
    try { base = fromBase64(window.ApexAccount?.profile?.()?.carStyle || DEFAULT_STYLE); } catch (e) { base = fromBase64(DEFAULT_STYLE); }
    if (base.length < 10) base = fromBase64(DEFAULT_STYLE);
    const b = new Uint8Array(Math.max(base.length, 21));
    b.set(base);
    if (kind === 'wing') b[19] = (b[19] & 128) | (index & 127);
    else if (BYTE[kind] != null) b[BYTE[kind]] = index;
    return toBase64(b);
  }
  // a picture of the item: its kind's sign until the car is drawn (the game's models may not be loaded yet: tried again)
  const pictures = new IntersectionObserver(entries => {
    for (const entry of entries) if (entry.isIntersecting) { pictures.unobserve(entry.target); drawPicture(entry.target); }
  });
  function itemPicture(parent, kind, index, lazy = false) {
    const pic = el(parent, 'div', 'pic');
    pic.dataset.kind = kind;
    pic.dataset.index = index;
    el(pic, 'span', 'sign', KIND_ICONS[kind] || '✨');
    if (lazy) pictures.observe(pic); else drawPicture(pic);
    return pic;
  }
  async function drawPicture(pic, tries = 0) {
    if (!window.ApexAccount?.carImage) return;
    const kind = pic.dataset.kind, url = await window.ApexAccount.carImage(previewStyle(kind, Number(pic.dataset.index)), VIEWS[kind] || VIEWS.body);
    if (url == null) { if (tries < 4 && pic.isConnected) setTimeout(() => drawPicture(pic, tries + 1), 1500); return; }
    pic.textContent = '';
    el(pic, 'img').src = url;
    pic.classList.add('drawn');
  }

  // ---------------------------------------------------------------- the gains, announced
  function reasonText(n) {
    switch (n.reason) {
      case 'login': return tr(`Connexion du jour · série de ${n.streak} ${plural(n.streak, 'jour', 'jours')}`, `Daily visit · ${n.streak}-day streak`);
      case 'badge': return tr('Palier de badge atteint', 'Badge tier reached');
      case 'finish': return tr('Arrivée', 'Finish');
      case 'firstFinish': return tr('Première arrivée sur cette piste', 'First finish on this track');
      case 'weekly': return tr('Piste de la semaine bouclée · coffre gratuit !', 'Track of the Week finished · free crate!');
      case 'record': return tr('Nouveau record perso', 'New personal best');
      case 'race': return tr(`Course : P${n.place} sur ${n.grid}`, `Race: P${n.place} of ${n.grid}`);
      case 'tournament': return tr(`Tournoi ${n.track || ''} : P${n.place}` + (n.secret ? ' · coffre secret !' : ''), `Tournament ${n.track || ''}: P${n.place}` + (n.secret ? ' · secret crate!' : ''));
      case 'gift': return tr('Cadeau de l\'équipe GoofyTrack', 'A gift from the GoofyTrack team');
      case 'sale': return tr(`Vendu au Marché : ${itemOf(n.item)?.name ?? n.item}`, `Sold on the Market: ${itemOf(n.item)?.name ?? n.item}`);
      default: return '';
    }
  }
  function announce(news) {
    const list = (news || []).filter(n => n && n.coins > 0);
    if (!list.length || !window.ApexAlert) return;
    const total = list.reduce((s, n) => s + n.coins, 0);
    const texts = [...new Set(list.map(reasonText).filter(Boolean))];
    window.ApexAlert({ kind: 'coins', title: `+${number(total)} GC`, text: texts.slice(0, 2).join(' · ') + (texts.length > 2 ? ' …' : ''),
      action: overlay == null && onHome() ? [tr('Boutique', 'Shop'), () => open()] : null });
  }
  const onHome = () => document.querySelector('#ui .menu-ui > .main-buttons-container:not(.hidden)') != null;

  // ---------------------------------------------------------------- a crate to open, announced (2.27)
  // Like a badge won (apex-account.js, announceBadge): a notice at the top of the screen, even in a race, when a free
  // crate comes (the Track of the Week, the regular crate back after its hour; not the coins reaching a crate's price
  // any more, 2.29); and once as the game starts if one is waiting. A click opens the shop from the home screen. It waits for the other notices to go.
  let known = null;                    // { free, daily, coins } as last seen, null until the first balance of the session
  const CRATE_TOAST_MS = 6500;
  function checkCrates(e) {
    if (e == null || opening) { if (e) known = { free: e.free, secret: e.secret, daily: e.daily, coins: e.coins }; return; }
    let what = null;
    if (e.secret > 0 && (known == null || e.secret > (known.secret || 0))) what = ['secret', e.secret];
    else if (e.free > 0 && (known == null || e.free > known.free)) what = ['weekly', e.free];
    else if (e.daily && (known == null || !known.daily)) what = ['daily', 0];
    // (no notice any more for the coins reaching a crate's price: 2.29)
    known = { free: e.free, secret: e.secret, daily: e.daily, coins: e.coins };
    if (what) announceCrate(...what);
  }
  function announceCrate(type, free, tries = 0) {
    const ui = document.getElementById('ui');
    if (ui == null) return;
    // one notice at a time: after the badges' and the gains'
    if (tries < 20 && ui.querySelector(':scope > .apex-badge-toast, :scope > .apex-alert, :scope > .apex-crate-toast')) { setTimeout(() => announceCrate(type, free, tries + 1), 1000); return; }
    const toast = el(ui, 'div', 'apex-badge-toast apex-crate-toast');
    toast.setAttribute('role', 'status');
    el(el(toast, 'div', 'mark'), 'span', 'gift', CRATES.find(c => c[0] === type)?.[3] || '📦');
    const text = el(toast, 'div', 'text');
    el(text, 'div', 'title', tr('Coffre à ouvrir !', 'A crate to open!'));
    const name = CRATES.find(c => c[0] === type)?.[1]?.() || '';
    el(text, 'div', 'name', free > 1 ? `${name} ×${free}` : name);
    el(text, 'div', 'sub', type === 'weekly' ? tr('Offert pour la Piste de la semaine · cliquez pour l\'ouvrir', 'Given for the Track of the Week · click to open it')
      : type === 'secret' ? tr('Gagné en tournoi spécial · cliquez pour l\'ouvrir', 'Won in a special tournament · click to open it')
      : type === 'daily' ? tr('Gratuit, un par heure · cliquez pour l\'ouvrir', 'Free, one an hour · click to open it')
      : tr(`Vous avez ${number(eco()?.coins || 0)} GC · cliquez pour l'ouvrir`, `You have ${number(eco()?.coins || 0)} GC · click to open it`));
    const dismiss = () => toast.remove();
    toast.addEventListener('click', () => {
      dismiss();
      if (onHome()) open('crates');    // from the home screen only
    });
    setTimeout(() => toast.classList.add('gone'), CRATE_TOAST_MS);
    setTimeout(dismiss, CRATE_TOAST_MS + 600);
  }

  // a track finished alone (apex-hud.js); a race's laps are paid with the race (apex-room.js)
  function finished(track) {
    if (window.ApexAccount?.name == null || window.ApexAccount?.economy == null) return;
    if (window.ApexRoom && window.ApexRoom.raceActive && window.ApexRoom.raceActive()) return;
    let trackId = null;
    try { trackId = track.getTrackData().getId(); } catch (e) { return; }
    if (typeof trackId !== 'string') return;
    window.ApexAccount.economyCall('POST', '/account/finish', { trackId })
      .then(out => announce(out.gains))
      .catch(e => console.warn('Apex coins: finish not sent', e.message));
  }

  // ---------------------------------------------------------------- the home screen: the Boutique tile and the balance
  // a shop's bag, solid white and as big as the game's tile icons (a coin cut out of it)
  const SHOP_ICON = 'data:image/svg+xml,' + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">'
    + '<path fill="#fff" fill-rule="evenodd" d="M2.4 8.4h19.2l-1.45 12.9A2 2 0 0 1 18.16 23H5.84a2 2 0 0 1-1.99-1.7z'
    + 'M12 11.9a3.5 3.5 0 1 0 0 7a3.5 3.5 0 1 0 0-7z"/><path fill="#fff" d="M11.2 13.4h1.6v4h-1.6z"/>'
    + '<path d="M7.3 10.6V6.3a4.7 4.7 0 0 1 9.4 0v4.3" fill="none" stroke="#fff" stroke-width="2.3" stroke-linecap="round"/></svg>');
  function addHome() {
    const menu = document.querySelector('#ui .menu-ui');
    if (menu == null) return;
    // the tile, before Play (the tiles before it keep their place: apex-tournament.js finds Multiplayer as the 4th)
    const tiles = menu.querySelector(':scope > .main-buttons-container');
    if (tiles != null && tiles.querySelector(':scope > .apex-shop-tile') == null && tiles.lastElementChild != null) {
      const tile = document.createElement('button');
      tile.className = 'button-image apex-shop-tile';
      el(tile, 'img').src = SHOP_ICON;
      el(tile, 'p', null, tr('Boutique', 'Shop'));
      el(tile, 'span', 'dot');
      tile.addEventListener('click', () => open());
      tiles.insertBefore(tile, tiles.lastElementChild);
    }
    if (menu.querySelector('.apex-coins-button') == null) {   // it may sit in the home's top bar (apex-home.js)
      const button = el(menu, 'div', 'apex-coins-button');
      button.setAttribute('role', 'button');
      button.tabIndex = 0;
      el(button, 'span', 'icon', '🪙');
      el(button, 'span', 'label');
      el(button, 'span', 'dot');
      button.addEventListener('click', () => toggleMenu());
      button.addEventListener('keydown', event => { if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); toggleMenu(); } });
    }
    updateButton();
  }
  // the balance's drop-down (2.27): the way to the shop
  function closeMenu() {
    document.querySelector('#ui .menu-ui > .apex-coins-menu')?.remove();
    document.querySelector('#ui .menu-ui .apex-coins-button')?.classList.remove('open');
    document.removeEventListener('pointerdown', outside, true);
    document.removeEventListener('keydown', menuKey, true);
  }
  function outside(event) { if (!event.target.closest?.('.apex-coins-menu, .apex-coins-button')) closeMenu(); }
  function menuKey(event) { if (event.key === 'Escape') { event.preventDefault(); event.stopImmediatePropagation(); closeMenu(); } }
  function toggleMenu() {
    const menu = document.querySelector('#ui .menu-ui'), button = menu?.querySelector('.apex-coins-button');
    if (button == null) return;
    if (menu.querySelector(':scope > .apex-coins-menu')) { closeMenu(); return; }
    const e = eco(), drop = el(menu, 'div', 'apex-coins-menu');
    drop.setAttribute('role', 'menu');
    // what the player has, then the way to the shop
    const head = el(drop, 'div', 'head');
    if (e != null) {
      el(head, 'div', 'coins', `🪙 ${number(e.coins)} Goofy Coins`);
      if (making(e)) el(head, 'div', 'frags', `◆ ${number(e.frags)} ${plural(e.frags, 'fragment', 'fragments')}`);
      if (e.daily) el(head, 'div', 'free', tr('☀️ Votre coffre régulier vous attend', '☀️ Your regular crate is waiting'));
      if (e.secret > 0) el(head, 'div', 'free', tr(`❔ ${e.secret > 1 ? e.secret + ' coffres secrets vous attendent' : 'Un coffre secret vous attend'}`, `❔ ${e.secret > 1 ? e.secret + ' secret crates are' : 'A secret crate is'} waiting`));
      if (e.free > 0) el(head, 'div', 'free', tr(`🎁 ${e.free > 1 ? e.free + ' coffres gratuits vous attendent' : 'Un coffre gratuit vous attend'}`, `🎁 ${e.free > 1 ? e.free + ' free crates are' : 'A free crate is'} waiting`));
    } else el(head, 'div', 'off', window.ApexAccount?.name == null ? tr('Connectez-vous pour gagner des Goofy Coins.', 'Log in to earn Goofy Coins.')
      : tr('Le serveur GoofyTrack ne donne pas encore votre solde.', 'The GoofyTrack server does not give your balance yet.'));
    const go = el(drop, 'button', 'go', tr('Accéder à la boutique', 'Go to the shop'));
    go.setAttribute('role', 'menuitem');
    go.addEventListener('click', () => { closeMenu(); open(); });
    // under the balance, wherever it stands (the top bar of apex-home.js)
    const b = button.getBoundingClientRect(), m = menu.getBoundingClientRect();
    drop.style.top = `${b.bottom - m.top + 8}px`;
    drop.style.right = `${m.right - b.right}px`;
    button.classList.add('open');
    document.addEventListener('pointerdown', outside, true);
    document.addEventListener('keydown', menuKey, true);
    go.focus({ preventScroll: true });
  }
  function updateButton() {
    const e = eco(), free = (e?.free || 0) > 0 || (e?.secret || 0) > 0 || !!e?.daily;
    const button = document.querySelector('#ui .menu-ui .apex-coins-button');
    if (button != null) {
      const label = e == null ? '– GC' : `${number(e.coins)} GC`;   // the balance, not known yet (logged out, server not answering)
      if (button.querySelector('.label').textContent !== label) button.querySelector('.label').textContent = label;
      button.classList.toggle('free', free);
      button.title = free ? tr('Un coffre gratuit vous attend', 'A free crate is waiting') : tr('Vos Goofy Coins', 'Your Goofy Coins');
    }
    document.querySelector('#ui .menu-ui .apex-shop-tile')?.classList.toggle('free', free);
  }

  // ---------------------------------------------------------------- the Boutique
  let overlay = null, tab = 'crates', opening = false;
  function close() {
    if (overlay == null || opening) return;
    overlay.remove();
    overlay = null;
    document.removeEventListener('keydown', onKey, true);
  }
  function onKey(event) {
    if (event.key !== 'Escape' || scene != null || document.querySelector('#ui .apex-account') != null) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    close();
  }
  function open(which = null) {
    if (which) tab = which;
    if (overlay != null) { render(); return; }
    closeMenu();
    overlay = el(document.getElementById('ui'), 'div', 'apex-shop');
    // its own decor: gold light from above, coins drifting
    const decor = el(overlay, 'div', 'decor');
    for (let i = 0; i < 7; i++) el(decor, 'span', 'coin c' + i, 'GC');
    el(overlay, 'div', 'page');
    document.addEventListener('keydown', onKey, true);
    render();
    // the latest balance (another PC may have spent some)
    if (window.ApexAccount?.name != null) window.ApexAccount.economyCall('GET', '/account/economy').then(() => render()).catch(() => {});
  }

  function render() {
    if (overlay == null) return;
    const page = overlay.querySelector('.page');
    const scroll = page.querySelector('.content')?.scrollTop || 0;
    page.textContent = '';
    const top = el(page, 'div', 'top');
    // the header (2.30, as the Figma screen): the square arrow, BOUTIQUE, the tabs, the wallet
    const back = el(top, 'button', 'button back');
    back.innerHTML = '<img class="button-icon" src="images/ui/back.svg" alt="">';
    back.title = tr('Retour', 'Back');
    back.addEventListener('click', close);
    el(top, 'div', 'heading', tr('Boutique', 'Shop'));
    const e = eco();
    const tabs = el(top, 'div', 'nav');
    const wallet = el(top, 'div', 'wallet');
    if (e != null) {
      const coins = el(wallet, 'span', 'coins');
      el(coins, 'img').src = 'images/ui/coin-gold.svg';
      el(coins, 'b', null, number(e.coins));
      el(coins, 'small', null, 'GC');
      if (making(e)) el(wallet, 'span', 'frags', `◆ ${number(e.frags)} ${plural(e.frags, 'fragment', 'fragments')}`);
    }
    if (tab === 'craft' && !making(e)) tab = 'crates';
    const ready = scrapReady(e);
    for (const [id, label] of [['crates', tr('Coffres', 'Crates')], ['market', tr('Marché', 'Market')], ['scrap', tr('Recyclage', 'Recycling') + (ready ? ` · ${ready}` : '')], ...(making(e) ? [['craft', tr('Fabrication', 'Making')]] : []), ['earn', tr('Gagner des GC', 'Earn GC')]]) {
      const b = el(tabs, 'button', id === tab ? 'on' : null, label);
      b.addEventListener('click', () => { tab = id; render(); });
    }
    const body = el(page, 'div', 'content');
    if (window.ApexAccount?.name == null) {
      el(body, 'div', 'message', tr('Connectez-vous à votre compte GoofyTrack (badge en haut à gauche) pour gagner des GC et ouvrir des coffres.',
        'Log in to your GoofyTrack account (badge at the top left) to earn GC and open crates.'));
    } else if (e == null) {
      el(body, 'div', 'message', tr('Le serveur GoofyTrack ne répond pas encore : réessayez dans un instant.', 'The GoofyTrack server is not answering yet: try again in a moment.'));
    } else if (tab === 'crates') renderCrates(body, e);
    else if (tab === 'market') renderMarket(body, e);
    else if (tab === 'craft') renderCraft(body, e);
    else if (tab === 'scrap') renderScrap(body, e);
    else renderEarn(body, e);
    body.scrollTop = scroll;
  }

  const CRATES = [
    ['daily', () => tr('Coffre régulier', 'Regular crate'), () => tr('3 cartes · gratuit, un par heure', '3 cards · free, one an hour'), '☀️'],
    ['epic', () => tr('Coffre épique', 'Epic crate'), () => tr('3 cartes, dont une épique ou mieux', '3 cards, one of them epic or better'), '💜'],
    ['legendary', () => tr('Coffre légendaire', 'Legendary crate'), () => tr('3 cartes, dont une épique ou mieux · plus de légendaires et de mythiques', '3 cards, one epic or better · more legendaries and mythics'), '👑'],
    ['weekly', () => tr('Coffre de la semaine', 'Crate of the week'), () => tr('3 cartes, dont une rare ou mieux · gagné en bouclant la Piste de la semaine', '3 cards, one rare or better · won by finishing the Track of the Week'), '🎁'],
    ['scrap', () => tr('Recyclage', 'Recycling'), () => '', '♻️'],
    ['bundle', () => tr('Pack Calibra de Coyotte', 'Coyotte\'s Calibra pack'), () => '', '🏎️'],
    ['secret', () => tr('Coffre secret', 'Secret crate'), () => tr('3 cartes, dont une légendaire ou mieux · gagné en jouant un tournoi spécial', '3 cards, one legendary or better · won by playing a special tournament'), '❔'],
  ];
  // the crates' colours (crateArt)
  const CRATE_COLOURS = { bundle: '#ff3d3d', scrap: '#3fe08a', daily: '#b97a45', epic: '#a65cff', legendary: '#f7c21a', weekly: '#22e6c8', secret: '#dfe6f0' };
  // can this crate be opened now
  const openable = (type, e, rule) => (type === 'daily' ? !!e.daily : type === 'weekly' ? e.free > 0 : type === 'secret' ? e.secret > 0 : e.coins >= rule.price);
  const freeCount = (type, e) => (type === 'weekly' ? e.free : type === 'secret' ? e.secret : 0);
  // the time until the next regular crate (the server's dailyNext: an hour after the last one; midnight UTC on an
  // older server)
  function untilTomorrow() {
    const now = new Date(), e = eco();
    const next = e?.dailyNext ?? Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate() + 1), m = Math.max(1, Math.ceil((next - now) / 60000));
    return m >= 60 ? `${Math.floor(m / 60)} h ${String(m % 60).padStart(2, '0')}` : `${m} min`;
  }
  // a crate in 3D, in the colour of its kind (CSS 3D: six faces in perspective): its box, a band and a sign on the
  // front, its lid (hinged at the back: it opens), the light inside
  function crateArt(parent, type) {
    const art = el(parent, 'div', 'apx-crate-art ' + type);
    art.style.setProperty('--c', CRATE_COLOURS[type] || '#f7c21a');
    el(art, 'div', 'light');
    const crate = el(art, 'div', 'crate3d');
    const box = el(crate, 'div', 'part box');
    for (const side of ['back', 'left', 'right', 'bottom', 'inside', 'front']) {
      const face = el(box, 'div', 'f ' + side);
      if (side === 'front' || side === 'back') el(face, 'div', 'band');
      if (side === 'front') el(face, 'div', 'sign', CRATES.find(c => c[0] === type)?.[3] || '📦');
    }
    const lid = el(crate, 'div', 'part lid');
    for (const side of ['under', 'back', 'left', 'right', 'front', 'top']) {
      const face = el(lid, 'div', 'f ' + side);
      if (side === 'front' || side === 'back' || side === 'top') el(face, 'div', 'band');
    }
    return art;
  }
  // ---------------------------------------------------------------- À la une (2.28): a pack of the shop, featured
  // above the crates, as the home screen shows the Track of the Week: the car, its rims and its pattern, each as it
  // looks, and the pack's price (server/economy.js, BUNDLES: only the items not owned yet are added)
  const FEATURED = {
    key: 'calibra',
    name: () => tr('Pack Calibra de Coyotte', 'Coyotte\'s Calibra pack'),
    what: () => tr('L\'Opel Calibra 2.0 16V de 1996 de Coyotte, ses jantes et son bleu Ceramic Blue : les trois pièces mythiques d\'un coup.',
      'Coyotte\'s 1996 Opel Calibra 2.0 16V, its rims and its Ceramic Blue: the three mythic parts at once.'),
    // each item as it shows best: the Calibra in its blue on its rims, the rims close up on it, the blue on the F1
    shots: {
      'body:4': { body: 4, pattern: 44, rims: 21, view: { position: [-1000, 550, 800], look: [0, 0.15, 0], zoom: 0.42 } },
      'rims:21': { body: 4, pattern: 44, rims: 21, view: { position: [-1000, 150, 250], look: [0, 0.10, 1.16], zoom: 2.6 } },
      'pattern:44': { body: 0, pattern: 44, rims: 0, view: VIEWS.body },
    },
  };
  function shotStyle({ body, pattern, rims }) {
    const b = new Uint8Array(21);
    b.set(fromBase64(DEFAULT_STYLE));
    b[BYTE.pattern] = pattern; b[BYTE.rims] = rims; b[BYTE.body] = body;
    return toBase64(b);
  }
  async function drawShot(pic, shot, tries = 0) {
    const url = await window.ApexAccount?.carImage?.(shotStyle(shot), shot.view);
    if (url == null) { if (tries < 4 && pic.isConnected) setTimeout(() => drawShot(pic, shot, tries + 1), 1500); return; }
    pic.textContent = '';
    el(pic, 'img').src = url;
    pic.classList.add('drawn');
  }
  let confirming = 0;                  // until when the pack's button asks for a second click (5000 GC is a lot)
  function renderFeatured(body, e) {
    const rule = e.rules?.bundles?.[FEATURED.key];
    if (rule == null) return false;
    const card = el(body, 'div', 'featured hero');
    card.style.setProperty('--rarity', rarityOf('mythic').color);
    const info = el(card, 'div', 'info');
    const badges = el(info, 'div', 'badges');
    el(badges, 'span', 'badge', tr('À la une', 'Featured'));
    el(badges, 'span', 'badge kicker', tr('Pack mythique · 3 pièces', 'Mythic pack · 3 parts'));
    el(info, 'div', 'title', FEATURED.name());
    el(info, 'div', 'what', FEATURED.what());
    const stage = el(card, 'div', 'stage');
    const mainShot = FEATURED.shots[rule.items[0]];
    if (mainShot) drawShot(el(stage, 'div', 'pic'), mainShot);
    const shots = el(card, 'div', 'shots');
    const owned = rule.items.filter(id => e.inv.includes(id));
    rule.items.forEach((id, n) => {
      const it = itemOf(id), shot = FEATURED.shots[id], have = owned.includes(id);
      const tile = el(shots, 'div', 'shot' + (n === 0 ? ' main' : '') + (have ? ' owned' : ''));
      const pic = el(tile, 'div', 'pic');
      el(pic, 'span', 'sign', KIND_ICONS[it?.kind] || '✨');
      if (shot) drawShot(pic, shot);
      const label = el(tile, 'div', 'label');
      el(label, 'span', 'kind', (KINDS[it?.kind]?.() || '') + (have ? ' · ' + tr('déjà à vous', 'already yours') : ''));
      el(label, 'span', 'name', it?.name || id);
    });
    const all = owned.length === rule.items.length;
    if (owned.length && !all) el(info, 'div', 'have', tr(`Vous avez déjà ${owned.length} des pièces : le pack vous donne celles qui manquent.`,
      `You already own ${owned.length} of the parts: the pack gives you the ones missing.`));
    const asking = !all && confirming > Date.now();
    const act = el(info, 'div', 'act');
    const buy = el(act, 'button', 'buy' + (asking ? ' asking' : ''));
    if (!all) el(buy, 'img').src = 'images/ui/coin.svg';
    el(buy, 'span', null, all ? tr('Déjà à vous', 'Already yours') : asking ? tr(`Confirmer · ${number(rule.price)} GC`, `Confirm · ${number(rule.price)} GC`) : tr(`Acheter · ${number(rule.price)} GC`, `Buy · ${number(rule.price)} GC`));
    buy.disabled = all || e.coins < rule.price;
    if (!all) el(act, 'div', e.coins < rule.price ? 'short' : 'enough', e.coins < rule.price ? tr(`Il vous manque ${number(rule.price - e.coins)} GC`, `${number(rule.price - e.coins)} GC short`)
      : tr(`Vous avez ${number(e.coins)} GC`, `You have ${number(e.coins)} GC`));
    buy.addEventListener('click', () => {
      if (confirming <= Date.now()) {
        confirming = Date.now() + 5000;
        render();
        setTimeout(() => { if (confirming && confirming <= Date.now()) { confirming = 0; render(); } }, 5100);
        return;
      }
      confirming = 0;
      buyBundle(FEATURED.key);
    });
    return true;
  }
  async function buyBundle(key) {
    if (opening) return;
    opening = true;
    let out;
    try { out = await window.ApexAccount.economyCall('POST', '/account/bundle', { bundle: key }); } catch (err) {
      opening = false;
      window.ApexAlert?.({ kind: 'coins', title: tr('Pack non acheté', 'Pack not bought'), text: err.message });
      render();
      return;
    }
    updateButton();
    showScene('bundle', out);           // opened as a crate is: its cards turned over one by one
  }

  let picked = null;                   // the crate whose odds are shown (a click on it)
  function renderCrates(body, e) {
    renderFeatured(body, e);
    const section = el(body, 'div', 'section');
    el(section, 'span', 'name', tr('Coffres', 'Crates'));
    el(section, 'span', 'sub', tr('3 cartes par coffre · les communs ne sortent jamais', '3 cards a crate · commons never come out'));
    const row = el(body, 'div', 'crates');
    const shown = CRATES.filter(([type]) => e.rules?.chests?.[type] != null);   // the Secret one too, even with none won yet
    row.style.setProperty('--n', shown.length);
    if (!shown.some(([type]) => type === picked)) picked = shown[0]?.[0] ?? null;
    for (const [type, name, what] of shown) {
      const rule = e.rules.chests[type];
      const free = rule.price === 0;
      const card = el(row, 'div', 'crate ' + type + (type === picked ? ' picked' : ''));
      card.addEventListener('click', event => {
        if (event.target.closest('button') || picked === type) return;
        picked = type;
        row.querySelectorAll(':scope > .crate').forEach(c => c.classList.toggle('picked', c === card));
        showOdds(body.querySelector(':scope > .odds'), e);
      });
      const can0 = openable(type, e, rule);
      const tag = type === 'daily' && can0 ? tr('Gratuit', 'Free') : freeCount(type, e) > 0 ? tr(`${freeCount(type, e)} à ouvrir`, `${freeCount(type, e)} to open`) : null;
      if (tag) el(card, 'span', 'tag' + (type === 'daily' ? ' free' : ''), tag);
      crateArt(el(card, 'div', 'art'), type);
      el(card, 'div', 'name', name());
      el(card, 'div', 'what', what());
      const can = openable(type, e, rule);
      const label = type === 'daily' ? (can ? tr('Ouvrir', 'Open') : tr(`Revient dans ${untilTomorrow()}`, `Back in ${untilTomorrow()}`))
        : free ? (freeCount(type, e) > 0 ? tr(`Ouvrir (${freeCount(type, e)})`, `Open (${freeCount(type, e)})`) : tr('Aucun pour l\'instant', 'None yet')) : `${number(rule.price)} GC`;
      // Light (white) to open one given, red with the coin to pay, dark when there is none
      const b = el(card, 'button', 'buy' + (free ? ' free' : '') + (can && free ? ' light' : '') + (!free ? ' pay' : ''));
      if (!free) el(b, 'img').src = 'images/ui/coin.svg';
      el(b, 'span', null, label);
      b.disabled = !can;
      b.addEventListener('click', () => openCrate(type));
    }
    showOdds(el(body, 'div', 'odds'), e);
    el(body, 'div', 'note', tr('Les communs sont à tout le monde. Chaque carte peut sortir, même une pièce que vous avez déjà : 3 fois la même se recyclent en une nouvelle carte (onglet Recyclage).',
      'Commons are everybody\'s. Any card can come out, even an item you already own: 3 of the same recycle into a new card (Recycling tab).'));
  }
  // the odds of each card of the crate picked
  function showOdds(odds, e) {
    if (odds == null) return;
    odds.textContent = '';
    const name = CRATES.find(c => c[0] === picked)?.[1]?.() || '';
    el(odds, 'span', 'title', tr(`Chances · ${name}`, `Odds · ${name}`));
    for (const [r, pct] of Object.entries(e.rules?.chests?.[picked]?.odds || e.rules?.odds || {})) {
      const chip = el(odds, 'span', 'chip', `${rarityName(r)} ${String(pct).replace('.', tr(',', '.'))} %`);
      chip.style.setProperty('--rarity', rarityOf(r).color);
    }
    odds.classList.remove('swap');
    void odds.offsetWidth;
    odds.classList.add('swap');
  }
  // the crates' items owned
  function collection(e) {
    const list = (window.ApexRarity?.catalogue?.() || []).filter(i => !i.unlock && !i.reward && i.rarity !== 'common');
    return { total: list.length, have: list.filter(i => e.inv.includes(i.id)).length };
  }

  // A crate opened (2.27): a scene of its own over the shop, in the pit lane of the Monaco GP (images/crate_stands.jpg,
  // a picture of the track's own pits). The crate drops in; a click opens it: it shakes, its lid flies off, a light
  // comes out and three cards fly out of it, face down, all alike. A click on a card turns it over, with the show of
  // its rarity (the rarer, the longer and the brighter: the stands go dark for a legendary, darker for a mythic); a card
  // turned over can be put on the car at once (Équiper). Once all three are turned: open another, or leave (the cards
  // fly away).
  let scene = null;                    // { root, type, busy, cards } while a crate is open
  // three copies mixed into one card: opened like a crate
  async function openScrap(id) {
    if (opening) return;
    opening = true;
    let out;
    try { out = await window.ApexAccount.economyCall('POST', '/account/scrap', { item: id }); } catch (err) {
      opening = false;
      window.ApexAlert?.({ kind: 'coins', title: tr('Recyclage impossible', 'Not recycled'), text: err.message });
      render();
      return;
    }
    updateButton();
    showScene('scrap', out);
  }
  async function openCrate(type) {
    if (opening) return;
    opening = true;
    let out;
    try { out = await window.ApexAccount.economyCall('POST', '/account/chest', { type }); } catch (err) {
      opening = false;
      window.ApexAlert?.({ kind: 'coins', title: tr('Coffre non ouvert', 'Crate not opened'), text: err.message });
      render();
      return;
    }
    updateButton();
    showScene(type, out);
  }

  function showScene(type, out) {
    const ui = document.getElementById('ui');
    if (ui == null) { opening = false; return; }
    const root = el(ui, 'div', 'apex-crate-scene');
    scene = { root, type, busy: false, cards: [] };
    const bar = el(root, 'div', 'bar');
    const tools = el(bar, 'div', 'tools');
    const back = el(tools, 'button', 'button back');
    back.innerHTML = '<img class="button-icon" src="images/back.svg" alt=""> ';
    back.append(document.createTextNode(tr('Retour', 'Back')));
    back.addEventListener('click', leaveScene);
    el(bar, 'div', 'title');
    el(bar, 'div', 'wallet');
    el(root, 'div', 'shade');           // the stands going dark (legendary, mythic)
    el(root, 'div', 'stage');           // the crate
    el(root, 'div', 'shock');           // the flash of the rarest
    el(root, 'div', 'cards');
    el(root, 'div', 'hint');
    el(root, 'div', 'actions');
    document.addEventListener('keydown', sceneKey, true);
    dropCrate(type, out);
  }
  function sceneKey(event) {
    if (scene == null || event.key !== 'Escape') return;
    event.preventDefault();
    event.stopImmediatePropagation();
    leaveScene();
  }
  function sceneHeader() {
    if (scene == null) return;
    const e = eco(), name = CRATES.find(c => c[0] === scene.type)?.[1]?.() || '';
    scene.root.querySelector('.bar .title').textContent = name;
    scene.root.querySelector('.bar .wallet').textContent = e == null ? '' : `🪙 ${number(e.coins)} GC` + (making(e) ? `   ◆ ${number(e.frags)}` : '');
  }
  const hintText = text => { if (scene) scene.root.querySelector(':scope > .hint').textContent = text; };

  // the crate drops onto the pit lane and waits for its click
  async function dropCrate(type, out) {
    if (scene == null) return;
    Object.assign(scene, { type, out, busy: true, cards: [] });
    opening = true;
    sceneHeader();
    const root = scene.root, stage = root.querySelector('.stage');
    root.querySelector('.cards').textContent = '';
    root.querySelector('.actions').textContent = '';
    root.classList.remove('dim', 'deep', 'flash', 'leaving');
    hintText('');
    stage.textContent = '';
    const art = crateArt(stage, type);
    art.classList.add('arrive');
    await sleep(800);
    if (scene == null) return;
    art.classList.remove('arrive');
    art.classList.add('waiting');
    scene.busy = false;
    hintText(tr('Cliquez sur le coffre pour l\'ouvrir', 'Click the crate to open it'));
    art.addEventListener('click', () => openBox(art), { once: true });
  }

  // the crate opens: it shakes, the lid flies off, the light comes out, then the three cards, face down
  const CARD_OUT_MS = 700, CARD_GAP_MS = 170;
  async function openBox(art) {
    if (scene == null || scene.busy) return;
    scene.busy = true;
    hintText('');
    art.classList.remove('waiting');
    art.classList.add('shake');
    await sleep(650);
    if (scene == null) return;
    art.classList.remove('shake');
    art.classList.add('opened');
    await sleep(350);
    const root = scene.root, cards = root.querySelector('.cards'), items = scene.out.items || [];
    cards.style.setProperty('--count', items.length);
    const from = art.getBoundingClientRect(), fx = from.left + from.width / 2, fy = from.top + from.height * 0.35;
    const equip = typeof window.ApexGarage?.wear === 'function';
    for (const [n, g] of items.entries()) {
      const i = itemOf(g.id);
      const slot = el(cards, 'div', 'slot');
      slot.style.setProperty('--n', n);
      const card = el(slot, 'div', 'card');
      card.style.setProperty('--rarity', rarityOf(g.rarity).color);
      card.style.setProperty('--tilt', [-5, 2, 6, -3, 4][n % 5] + 'deg');
      const inner = el(card, 'div', 'inner');
      const backFace = el(inner, 'div', 'face back');
      el(backFace, 'img', 'logo').src = 'images/logo.svg';   // the GoofyTrack logo, in white
      el(backFace, 'div', 'mark', '?');
      const front = el(inner, 'div', 'face front');
      itemPicture(front, i?.kind, i?.index ?? 0);
      el(front, 'div', 'tier', rarityName(g.rarity));
      el(front, 'div', 'name', i?.name || g.id);
      el(front, 'div', 'kind', KINDS[i?.kind]?.() || '');
      el(front, 'div', 'tag', !g.duplicate ? tr('NOUVEAU', 'NEW') : g.frags ? tr(`Doublon · +${g.frags} fragments`, `Duplicate · +${g.frags} fragments`) : g.copies ? tr(`Déjà à vous · ${Math.min(g.copies, scrapNeed())}/${scrapNeed()} pour le recyclage`, `Already yours · ${Math.min(g.copies, scrapNeed())}/${scrapNeed()} to recycle`) : tr('Déjà à vous', 'Already yours'));
      el(card, 'div', 'fx');
      const entry = { card, slot, g, item: i, turned: false, button: null };
      if (equip && i != null) {
        entry.button = el(slot, 'button', 'equip', tr('Équiper', 'Equip'));
        entry.button.addEventListener('click', () => wear(entry));
      }
      scene.cards.push(entry);
      card.addEventListener('click', () => turn(entry));
    }
    // out of the crate, one by one: from its mouth to their places, in an arc (all placed first: none moves after)
    for (const { card } of scene.cards) {
      if (scene == null) return;
      const to = card.getBoundingClientRect();
      card.style.setProperty('--fx', `${fx - (to.left + to.width / 2)}px`);
      card.style.setProperty('--fy', `${fy - (to.top + to.height / 2)}px`);
      card.classList.add('out');
      await sleep(CARD_GAP_MS);
    }
    await sleep(CARD_OUT_MS);
    if (scene == null) return;
    art.classList.add('spent');        // the crate sinks away behind the cards
    scene.busy = false;
    hintText(tr('Cliquez sur une carte pour la retourner', 'Click a card to turn it over'));
    const all = el(root.querySelector('.actions'), 'button', 'buy ghost', tr('Tout retourner', 'Turn them all'));
    all.addEventListener('click', async () => {
      all.disabled = true;
      for (const entry of scene?.cards || []) if (!entry.turned) await turn(entry);
    });
  }

  // a card turned over: the rarer, the longer it glows and trembles before it turns, and the slower it turns
  const CHARGE_MS = { common: 300, rare: 300, veryRare: 600, epic: 1000, legendary: 1500, mythic: 2200 };
  let turning = Promise.resolve();
  function turn(entry) {
    // one card at a time, in the order they were clicked
    turning = turning.then(() => turnOne(entry)).catch(e => console.warn('Apex coins: card', e));
    return turning;
  }
  async function turnOne(entry) {
    if (scene == null || entry.turned || !scene.cards.includes(entry)) return;
    entry.turned = true;
    const { card, g } = entry, root = scene.root, rank = RANKS.indexOf(g.rarity);
    scene.busy = true;
    hintText('');
    card.classList.add(g.rarity, g.duplicate ? 'dup' : 'new', 'charge');
    // the stands go dark: a little for a legendary, a lot for a mythic
    if (rank >= RANKS.indexOf('legendary')) root.classList.add('dim');
    if (g.rarity === 'mythic') root.classList.add('deep');
    await sleep(CHARGE_MS[g.rarity] ?? 300);
    if (scene == null) return;
    card.classList.remove('charge');
    card.classList.add('flipped');
    if (rank >= RANKS.indexOf('legendary')) {
      root.style.setProperty('--flash', rarityOf(g.rarity).color);
      const r = card.getBoundingClientRect();
      root.style.setProperty('--x', `${r.left + r.width / 2}px`);
      root.style.setProperty('--y', `${r.top + r.height / 2}px`);
      root.classList.remove('flash');
      void root.offsetWidth;
      root.classList.add('flash');
    }
    await sleep(rank >= RANKS.indexOf('legendary') ? 1400 : rank >= RANKS.indexOf('epic') ? 800 : 500);
    if (scene == null) return;
    root.classList.remove('dim', 'deep');
    entry.slot.classList.add('shown');  // its Équiper button
    scene.busy = false;
    if (scene.cards.every(c => c.turned)) finishScene();
    else hintText(tr('Cliquez sur une carte pour la retourner', 'Click a card to turn it over'));
  }

  // Équiper: the item goes on the profile's car (its livery picked), as in the garage
  function wear(entry) {
    const i = entry.item;
    if (i == null || !window.ApexGarage?.wear?.(previewStyle(i.kind, i.index))) {
      window.ApexAlert?.({ kind: 'coins', title: tr('Impossible pour l\'instant', 'Not possible now'), text: tr('Mettez la pièce depuis le garage.', 'Put the item on from the garage.') });
      return;
    }
    // one item of a kind on the car: the other cards of that kind can be put on again
    for (const other of scene?.cards || []) {
      if (other.button == null || other.item?.kind !== i.kind) continue;
      other.button.textContent = other === entry ? tr('Équipé ✓', 'Equipped ✓') : tr('Équiper', 'Equip');
      other.button.classList.toggle('worn', other === entry);
    }
  }

  function finishScene() {
    if (scene == null) return;
    const type = scene.type, actions = scene.root.querySelector('.actions');
    opening = false;
    sceneHeader();
    updateButton();
    hintText('');
    actions.textContent = '';
    // another crate of the same kind, if there is one to open
    const e = eco(), rule = e?.rules?.chests?.[type];
    const can = rule && openable(type, e, rule);
    if (can) {
      const again = el(actions, 'button', 'buy', freeCount(type, e) > 0 ? tr(`Ouvrir le suivant (${freeCount(type, e)})`, `Open the next one (${freeCount(type, e)})`)
        : tr(`Ouvrir un autre coffre · ${number(rule.price)} GC`, `Open another crate · ${number(rule.price)} GC`));
      again.addEventListener('click', async () => {
        if (scene == null || scene.busy) return;
        again.disabled = true;
        let out;
        try { out = await window.ApexAccount.economyCall('POST', '/account/chest', { type }); } catch (err) {
          again.disabled = false;
          window.ApexAlert?.({ kind: 'coins', title: tr('Coffre non ouvert', 'Crate not opened'), text: err.message });
          return;
        }
        updateButton();
        await cardsAway();
        dropCrate(type, out);
      });
    }
    const done = el(actions, 'button', 'buy ghost', tr('Quitter', 'Leave'));
    done.addEventListener('click', leaveScene);
  }

  // the cards fly away, one after the other
  async function cardsAway() {
    if (scene == null) return;
    scene.busy = true;
    scene.root.querySelector('.actions').textContent = '';
    hintText('');
    if (scene.cards.length) {
      scene.root.classList.add('leaving');
      await sleep(900);
    }
    if (scene) scene.busy = false;
  }
  async function leaveScene() {
    if (scene == null || scene.busy) return;
    await cardsAway();
    if (scene == null) return;
    document.removeEventListener('keydown', sceneKey, true);
    const root = scene.root;
    scene = null;
    opening = false;
    root.classList.add('gone');
    setTimeout(() => root.remove(), 400);
    render();
    updateButton();
  }

  function renderCraft(body, e) {
    el(body, 'div', 'note', tr('Les fragments viennent des pièces que vous aviez déjà. Fabriquez ici celles qui vous manquent.',
      'Fragments come from items you already had. Make the ones you miss here.'));
    const list = (window.ApexRarity?.catalogue?.() || []).filter(i => !i.unlock && !i.reward && i.rarity !== 'common' && !e.inv.includes(i.id));
    if (!list.length) { el(body, 'div', 'message', tr('Vous avez toutes les pièces des coffres. Bravo !', 'You own every crate item. Well done!')); return; }
    for (const r of RANKS) {
      const of = list.filter(i => i.rarity === r);
      if (!of.length) continue;
      const cost = e.rules?.craft?.[r];
      const head = el(body, 'div', 'group', `${rarityName(r)} · ${number(cost)} ${tr('fragments', 'fragments')}`);
      head.style.setProperty('--rarity', rarityOf(r).color);
      const grid = el(body, 'div', 'craft');
      for (const c of of) {
        const i = itemOf(c.id);
        const tile = el(grid, 'div', 'item');
        tile.style.setProperty('--rarity', rarityOf(r).color);
        itemPicture(tile, c.kind, c.index, true);
        el(tile, 'div', 'name', i?.name || c.id);
        el(tile, 'div', 'kind', KINDS[c.kind]?.() || '');
        const b = el(tile, 'button', 'make', `${tr('Fabriquer', 'Make')} · ◆ ${number(cost)}`);
        b.disabled = e.frags < cost;
        b.addEventListener('click', async () => {
          b.disabled = true;
          try {
            await window.ApexAccount.economyCall('POST', '/account/craft', { item: c.id });
            window.ApexAlert?.({ kind: 'coins', title: tr('Pièce fabriquée', 'Item made'), text: `${i?.name || c.id} · ${tr('dans votre garage', 'in your garage')}` });
          } catch (err) { window.ApexAlert?.({ kind: 'coins', title: tr('Impossible', 'Not possible'), text: err.message }); }
          render();
          updateButton();
        });
      }
    }
  }

  // Recycling: the copies drawn again, SCRAP of a kind mixed into one card
  const scrapNeed = () => eco()?.rules?.scrap || 3;
  const scrapReady = e => Object.values(e?.dups || {}).filter(n => n >= (e.rules?.scrap || 3)).length;
  let scrapRarity = null;              // the rarity the Recycling tab shows (null: all)
  function renderScrap(body, e) {
    const need = e.rules?.scrap || 3;
    el(body, 'div', 'note', tr(`Chaque carte « Déjà à vous » tirée dans un coffre arrive ici. Avec ${need} fois la même, remettez-les en jeu : elles se mélangent en une carte tirée au hasard, d'une rareté au moins égale, avec plus de chances d'être rare qu'un coffre. La pièce reste dans votre garage.`,
      `Every "Already yours" card drawn in a crate comes here. With ${need} of the same, put them back in play: they mix into one card drawn at random, of a rarity at least as high, more likely to be rare than a crate's. The item stays in your garage.`));
    const all = Object.entries(e.dups || {}).filter(([, n]) => n > 0).map(([id, n]) => ({ id, n, item: itemOf(id) })).filter(x => x.item != null && x.item.rarity !== 'common');
    // the filter by rarity: all, or one (those with cards only)
    if (scrapRarity != null && !all.some(x => x.item.rarity === scrapRarity)) scrapRarity = null;
    if (all.length) {
      const sorter = el(body, 'div', 'sorter');
      const pick = (r, label, n, color) => {
        const b = el(sorter, 'button', 'sort' + (scrapRarity === r ? ' on' : ''), label);
        el(b, 'span', 'n', String(n));
        if (color) b.style.setProperty('--rarity', color);
        b.disabled = n === 0;
        b.addEventListener('click', () => { scrapRarity = r; render(); });
      };
      pick(null, tr('Toutes', 'All'), all.length, null);
      for (const r of RANKS.filter(r => r !== 'common')) pick(r, rarityName(r), all.filter(x => x.item.rarity === r).length, rarityOf(r).color);
    }
    const list = all.filter(x => scrapRarity == null || x.item.rarity === scrapRarity)
      .sort((a, b) => (b.n >= need) - (a.n >= need) || RANKS.indexOf(b.item.rarity) - RANKS.indexOf(a.item.rarity) || b.n - a.n);
    if (!list.length) {
      scrapOdds(body, e);
      el(body, 'div', 'message', tr('Pas encore de doublons : les cartes « Déjà à vous » de vos coffres arriveront ici.', 'No copies yet: the "Already yours" cards of your crates will come here.'));
      return;
    }
    const grid = el(body, 'div', 'craft scrap');
    for (const { id, n, item: i } of list) {
      const tile = el(grid, 'div', 'item' + (n >= need ? ' ready' : ''));
      tile.style.setProperty('--rarity', rarityOf(i.rarity).color);
      itemPicture(tile, i.kind, i.index, true);
      el(tile, 'div', 'name', i.name || id);
      el(tile, 'div', 'kind', `${rarityName(i.rarity)} · ${KINDS[i.kind]?.() || ''}`);
      const bar = el(tile, 'div', 'count');
      for (let k = 0; k < need; k++) el(bar, 'span', k < n ? 'on' : null);
      el(tile, 'div', 'copies', `×${n}`);
      const b = el(tile, 'button', 'make', n >= need ? tr(`Recycler ${need}`, `Recycle ${need}`) : `${n} / ${need}`);
      b.disabled = n < need || opening;
      b.addEventListener('click', () => { b.disabled = true; openScrap(id); });
    }
    scrapOdds(body, e);
  }
  // the odds of the card a recycling gives, at the bottom
  function scrapOdds(body, e) {
    const odds = el(body, 'div', 'odds');
    el(odds, 'span', 'title', tr('Chances de la carte', 'Odds of the card'));
    for (const [r, pct] of Object.entries(e.rules?.scrapOdds || {})) {
      const chip = el(odds, 'span', 'chip', `${rarityName(r)} ${String(pct).replace('.', tr(',', '.'))} %`);
      chip.style.setProperty('--rarity', rarityOf(r).color);
    }
  }

  // ---------------------------------------------------------------- the Marché (2.30)
  // The players sell each other the crates' items for GC (server/market.js): an item put on sale leaves its seller
  // until it is bought, taken back or runs out; a sale pays the price less the fee. Three views: Buy (the listings,
  // filtered, and one listing open with its price over 30 days), Sell (a copy or an item of the garage, priced from
  // what it sold for), Mine (the listings running, the sales and purchases).
  const MARKET_DEFAULT = { rare: 150, veryRare: 350, epic: 700, legendary: 1400, mythic: 3000 };   // a price when none sold yet
  const mk = { data: null, loading: false, error: null, view: 'buy', kind: null, rarity: null, missing: false, sort: 'new',
    open: null, sell: null, price: null, days: 3, asking: null, busy: false };
  async function marketLoad() {
    if (mk.loading) return;
    mk.loading = true;
    try { mk.data = await window.ApexAccount.economyCall('GET', '/account/market'); mk.error = null; }
    catch (err) { mk.error = err?.status === 404 ? tr('Le serveur GoofyTrack n\'a pas encore le Marché : il doit être mis à jour.', 'The GoofyTrack server has no Market yet: it needs an update.') : (err?.message || tr('Le serveur ne répond pas.', 'The server is not answering.')); }
    mk.loading = false;
    if (tab === 'market') render();
  }
  async function marketPost(body) {
    if (mk.busy) return null;
    mk.busy = true;
    render();
    let out = null;
    try {
      out = await window.ApexAccount.economyCall('POST', '/account/market', body);
      mk.data = out;
      await window.ApexAccount.economyCall('GET', '/account/economy').catch(() => {});   // the balance and the items, up to date
    } catch (err) {
      const reason = { 'bad price': tr('Prix hors limites.', 'Price out of bounds.'), 'too many listings': tr('Tu as déjà le maximum d\'annonces.', 'You already have the most listings.'),
        gone: tr('Cette annonce n\'est plus là : quelqu\'un l\'a achetée.', 'This listing is gone: someone bought it.'), 'your own': tr('C\'est ton annonce.', 'That is your listing.'),
        'not yours': tr('Tu n\'as plus cette pièce.', 'You no longer have this item.'), 'not tradable': tr('Cette pièce ne se vend pas.', 'This item cannot be sold.'),
        'not enough': tr('Pas assez de GC.', 'Not enough GC.') }[err?.code];
      ApexAlertSafe(reason || err?.message || tr('Erreur du serveur', 'Server error'));
      marketLoad();
    }
    mk.busy = false;
    render();
    return out;
  }
  const ApexAlertSafe = (title, text = '') => (window.ApexAlert ? window.ApexAlert({ kind: 'coins', title, text }) : console.warn(title));
  const ago = t => {
    const m = Math.max(1, Math.round((Date.now() - t) / 60000));
    return m < 60 ? tr(`il y a ${m} min`, `${m} min ago`) : m < 1440 ? tr(`il y a ${Math.round(m / 60)} h`, `${Math.round(m / 60)} h ago`) : tr(`il y a ${Math.round(m / 1440)} j`, `${Math.round(m / 1440)} d ago`);
  };
  const left = t => {
    const h = Math.max(0, Math.round((t - Date.now()) / 3600000));
    return h < 48 ? tr(`${h} h restantes`, `${h} h left`) : tr(`${Math.round(h / 24)} j restants`, `${Math.round(h / 24)} d left`);
  };
  const trendText = (s) => (s == null || !s.count ? null : (s.trend > 0 ? '+' : s.trend < 0 ? '−' : '') + Math.abs(s.trend) + ' %');
  const suggested = id => { const s = mk.data?.stats?.[id], i = itemOf(id); return s?.avg ?? MARKET_DEFAULT[i?.rarity] ?? 200; };
  const owned = (e, id) => itemOf(id)?.rarity === 'common' || (e.inv || []).includes(id);
  function priceTag(parent, price, big = false) {
    const p = el(parent, 'div', 'price' + (big ? ' big' : ''));
    el(p, 'span', 'gc-coin', '🪙');
    el(p, 'span', 'n', number(price));
    el(p, 'span', 'u', 'GC');
    return p;
  }
  function itemHead(parent, id) {
    const i = itemOf(id);
    const head = el(parent, 'div', 'item-head');
    const tag = el(head, 'span', 'rarity-tag', `${rarityName(i?.rarity).toUpperCase()} · ${(KINDS[i?.kind]?.() ?? '').toUpperCase()}`);
    tag.style.setProperty('--rarity', rarityOf(i?.rarity).color);
    el(head, 'div', 'name', i?.name ?? id);
    return head;
  }

  function renderMarket(body, e) {
    if (mk.data == null && !mk.loading && mk.error == null) marketLoad();
    const m = el(body, 'div', 'market');
    const sub = el(m, 'div', 'market-tabs');
    for (const [id, label] of [['buy', tr('Acheter', 'Buy')], ['sell', tr('Vendre', 'Sell')], ['mine', tr('Mes annonces', 'My listings') + (mk.data?.mine?.list?.length ? ` · ${mk.data.mine.list.length}` : '')]]) {
      const b = el(sub, 'button', id === mk.view ? 'on' : null, label);
      b.addEventListener('click', () => { mk.view = id; mk.open = null; mk.asking = null; render(); });
    }
    if (mk.error) { el(m, 'div', 'message', mk.error); return; }
    if (mk.data == null) { el(m, 'div', 'message', tr('Chargement du Marché…', 'Loading the Market…')); return; }
    if (mk.view === 'buy') (mk.open ? renderListing : renderBrowse)(m, e);
    else if (mk.view === 'sell') renderSell(m, e);
    else renderMine(m, e);
  }

  function renderBrowse(m, e) {
    const wrap = el(m, 'div', 'browse');
    const side = el(wrap, 'aside', 'filters');
    el(side, 'div', 'label', tr('TYPE', 'TYPE'));
    const kinds = el(side, 'div', 'chips');
    for (const [k, label] of [[null, tr('Tout', 'All')], ...Object.entries(KINDS).map(([k, f]) => [k, f()])]) {
      const b = el(kinds, 'button', 'chip' + (mk.kind === k ? ' on' : ''), label);
      b.addEventListener('click', () => { mk.kind = k; render(); });
    }
    el(side, 'div', 'label', tr('RARETÉ', 'RARITY'));
    const rars = el(side, 'div', 'chips');
    for (const r of [null, ...RANKS.slice(1)]) {
      const b = el(rars, 'button', 'chip' + (mk.rarity === r ? ' on' : ''), r ? rarityName(r) : tr('Toutes', 'All'));
      if (r) b.style.setProperty('--rarity', rarityOf(r).color);
      b.addEventListener('click', () => { mk.rarity = r; render(); });
    }
    const miss = el(side, 'label', 'toggle-row');
    const cb = el(miss, 'input'); cb.type = 'checkbox'; cb.checked = mk.missing;
    cb.addEventListener('change', () => { mk.missing = cb.checked; render(); });
    el(miss, 'span', null, tr('Seulement ce qui me manque', 'Only what I miss'));
    // trends of the day: the items sold most, with their average and trend
    const hot = Object.entries(mk.data.stats || {}).sort((a, b) => b[1].count - a[1].count).slice(0, 5);
    if (hot.length) {
      el(side, 'div', 'label', tr('TENDANCES', 'TRENDS'));
      const box = el(side, 'div', 'trends');
      for (const [id, s] of hot) {
        const r = el(box, 'div', 'trend');
        r.style.setProperty('--rarity', rarityOf(itemOf(id)?.rarity).color);
        el(r, 'span', 'n', itemOf(id)?.name ?? id);
        el(r, 'span', 'v', number(s.avg));
        el(r, 'span', 't ' + (s.trend > 0 ? 'up' : s.trend < 0 ? 'down' : ''), trendText(s));
      }
    }
    const main = el(wrap, 'div', 'listings');
    const bar = el(main, 'div', 'bar');
    let list = mk.data.listings.filter(l => (!mk.kind || itemOf(l.item)?.kind === mk.kind) && (!mk.rarity || l.rarity === mk.rarity) && (!mk.missing || !owned(e, l.item)));
    const rank = r => RANKS.indexOf(r);
    list = list.sort(mk.sort === 'up' ? (a, b) => a.price - b.price : mk.sort === 'down' ? (a, b) => b.price - a.price : mk.sort === 'rarity' ? (a, b) => rank(b.rarity) - rank(a.rarity) : (a, b) => b.created - a.created);
    el(bar, 'span', 'count', tr(`${list.length} ${plural(list.length, 'annonce', 'annonces')}`, `${list.length} ${plural(list.length, 'listing', 'listings')}`));
    const sorts = el(bar, 'div', 'seg');
    for (const [id, label] of [['new', tr('Récentes', 'Newest')], ['up', tr('Prix croissant', 'Price: low')], ['down', tr('Prix décroissant', 'Price: high')], ['rarity', tr('Rareté', 'Rarity')]]) {
      const b = el(sorts, 'button', mk.sort === id ? 'on' : null, label);
      b.addEventListener('click', () => { mk.sort = id; render(); });
    }
    if (!list.length) { el(main, 'div', 'message', mk.data.listings.length ? tr('Aucune annonce avec ces filtres.', 'No listing with these filters.') : tr('Personne ne vend encore rien. Sois le premier : onglet Vendre.', 'Nobody sells anything yet. Be the first: Sell tab.')); return; }
    const grid = el(main, 'div', 'grid');
    for (const l of list) {
      const i = itemOf(l.item), s = mk.data.stats?.[l.item];
      const card = el(grid, 'button', 'listing');
      card.style.setProperty('--rarity', rarityOf(l.rarity).color);
      const art = el(card, 'div', 'art');
      itemPicture(art, i?.kind, i?.index, true);
      el(art, 'span', 'rarity-tag', rarityName(l.rarity).toUpperCase());
      el(card, 'div', 'kind', (KINDS[i?.kind]?.() ?? '').toUpperCase());
      el(card, 'div', 'name', i?.name ?? l.item);
      const row = el(card, 'div', 'row');
      priceTag(row, l.price);
      const t = trendText(s);
      if (t) el(row, 'span', 't ' + (s.trend > 0 ? 'up' : s.trend < 0 ? 'down' : ''), t);
      const who = el(card, 'div', 'who');
      el(who, 'span', 'seller', l.seller.name);
      el(who, 'span', 'when', ago(l.created));
      card.addEventListener('click', () => { mk.open = l.id; mk.asking = null; render(); });
    }
  }

  // the price over 30 days, as a line
  function chart(parent, s) {
    const days = (s?.days || []).map((v, i) => [i, v]).filter(([, v]) => v != null);
    const W = 640, H = 150;
    const box = el(parent, 'div', 'chart');
    if (days.length < 2) { el(box, 'div', 'empty', days.length ? tr('Une seule vente pour l\'instant.', 'Only one sale so far.') : tr('Pas encore de vente de cette pièce.', 'No sale of this item yet.')); return; }
    const vals = days.map(d => d[1]), min = Math.min(...vals) * 0.95, max = Math.max(...vals) * 1.05;
    const pts = days.map(([i, v]) => [Math.round(i / 29 * W), Math.round(H - (v - min) / (max - min || 1) * H)]);
    const line = pts.map(([x, y], k) => (k ? 'L' : 'M') + x + ' ' + y).join(' ');
    box.innerHTML = `<svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="${tr('Prix moyen sur 30 jours', 'Average price over 30 days')}"><path d="${line} L ${pts[pts.length - 1][0]} ${H} L ${pts[0][0]} ${H} Z" class="area"/><path d="${line}" class="line"/></svg>`;
  }

  function renderListing(m, e) {
    const l = mk.data.listings.find(x => x.id === mk.open);
    if (l == null) { mk.open = null; renderBrowse(m, e); return; }
    const i = itemOf(l.item), s = mk.data.stats?.[l.item];
    const back = el(m, 'button', 'button back-link', '← ' + tr('Toutes les annonces', 'All listings'));
    back.addEventListener('click', () => { mk.open = null; render(); });
    const wrap = el(m, 'div', 'detail');
    wrap.style.setProperty('--rarity', rarityOf(l.rarity).color);
    const stage = el(wrap, 'div', 'stage');
    itemPicture(stage, i?.kind, i?.index);
    itemHead(stage, l.item);
    const stats = el(wrap, 'div', 'side');
    const buy = el(stats, 'div', 'panel');
    el(buy, 'div', 'label', tr('PRIX', 'PRICE'));
    priceTag(buy, l.price, true);
    const after = e.coins - l.price;
    el(buy, 'div', 'note', s?.avg ? tr(`Prix moyen sur 30 jours : ${number(s.avg)} GC.`, `30-day average: ${number(s.avg)} GC.`) : tr('Première vente de cette pièce.', 'First sale of this item.'));
    el(buy, 'div', 'note', after >= 0 ? tr(`Il te restera ${number(after)} GC.`, `You will have ${number(after)} GC left.`) : tr(`Il te manque ${number(-after)} GC.`, `You are ${number(-after)} GC short.`));
    const asking = mk.asking === l.id;
    const b = el(buy, 'button', 'button buy' + (asking ? ' asking' : ''), mk.busy ? '…' : asking ? tr(`Confirmer · ${number(l.price)} GC`, `Confirm · ${number(l.price)} GC`) : tr('ACHETER', 'BUY'));
    b.disabled = after < 0 || mk.busy;
    b.addEventListener('click', async () => {
      if (!asking) { mk.asking = l.id; render(); return; }
      const out = await marketPost({ action: 'buy', listing: l.id });
      if (out?.bought) { mk.open = null; mk.asking = null; ApexAlertSafe(tr('Pièce achetée', 'Item bought'), tr(`${itemOf(out.bought.item)?.name ?? ''} · dans ton garage`, `${itemOf(out.bought.item)?.name ?? ''} · in your garage`)); render(); }
    });
    const seller = el(stats, 'div', 'panel');
    el(seller, 'div', 'label', tr('VENDEUR', 'SELLER'));
    el(seller, 'div', 'seller-name', l.seller.name);
    el(seller, 'div', 'note', tr(`Joueur #${String(l.seller.id).padStart(4, '0')} · en vente ${ago(l.created).replace(/^il y a /, 'depuis ')} · ${left(l.expires)}`, `Player #${String(l.seller.id).padStart(4, '0')} · listed ${ago(l.created)} · ${left(l.expires)}`));
    const priceBox = el(wrap, 'div', 'panel wide');
    const head = el(priceBox, 'div', 'label', tr('PRIX MOYEN · 30 JOURS', 'AVERAGE PRICE · 30 DAYS'));
    if (s?.count) el(head, 'span', 't ' + (s.trend > 0 ? 'up' : s.trend < 0 ? 'down' : ''), ' ' + trendText(s));
    chart(priceBox, s);
  }

  function renderSell(m, e) {
    const rules = mk.data.rules;
    const items = [...Object.entries(e.dups || {}).filter(([, n]) => n > 0).map(([id, n]) => ({ id, copies: n })), ...(e.inv || []).filter(id => !e.dups?.[id]).map(id => ({ id, copies: 0 }))]
      .filter(x => { const i = itemOf(x.id); return i && i.rarity !== 'common' && !i.unlock && !i.reward; })
      .sort((a, b) => RANKS.indexOf(itemOf(b.id).rarity) - RANKS.indexOf(itemOf(a.id).rarity));
    if (!items.length) { el(m, 'div', 'message', tr('Rien à vendre pour l\'instant : les pièces des coffres et leurs doublons se vendent ici.', 'Nothing to sell yet: the crates\' items and their copies are sold here.')); return; }
    if (mk.sell == null || !items.some(x => x.id === mk.sell)) { mk.sell = items[0].id; mk.price = null; }
    if (mk.price == null) mk.price = Math.max(rules.minPrice, Math.min(rules.maxPrice, Math.round(suggested(mk.sell) / 50) * 50));
    const pick = items.find(x => x.id === mk.sell), i = itemOf(mk.sell);
    const wrap = el(m, 'div', 'sell');
    wrap.style.setProperty('--rarity', rarityOf(i.rarity).color);
    const stage = el(wrap, 'div', 'stage');
    itemPicture(stage, i.kind, i.index);
    itemHead(stage, mk.sell);
    el(stage, 'div', 'note', pick.copies ? tr(`Doublon × ${pick.copies} · ta voiture garde la sienne`, `Copy × ${pick.copies} · your car keeps its own`) : tr('Pièce de ton garage : elle le quitte pendant la vente', 'Item of your garage: it leaves it while on sale'));
    const strip = el(stage, 'div', 'strip');
    for (const x of items) {
      const xi = itemOf(x.id), t = el(strip, 'button', 'mini' + (x.id === mk.sell ? ' on' : ''));
      t.style.setProperty('--rarity', rarityOf(xi.rarity).color);
      itemPicture(t, xi.kind, xi.index, true);
      el(t, 'span', 'n', xi.name);
      el(t, 'span', 'c', x.copies ? `× ${x.copies}` : tr('garage', 'garage'));
      t.addEventListener('click', () => { mk.sell = x.id; mk.price = null; render(); });
    }
    const side = el(wrap, 'div', 'side panel');
    el(side, 'div', 'label', tr('TON PRIX', 'YOUR PRICE'));
    const row = el(side, 'div', 'stepper');
    const step = d => () => { mk.price = Math.max(rules.minPrice, Math.min(rules.maxPrice, mk.price + d)); render(); };
    const minus = el(row, 'button', 'round', '−'); minus.setAttribute('aria-label', tr('Baisser de 100 GC', '100 GC less')); minus.addEventListener('click', step(-100));
    const input = el(row, 'input', 'amount'); input.type = 'number'; input.min = rules.minPrice; input.max = rules.maxPrice; input.step = 50; input.value = mk.price;
    input.setAttribute('aria-label', tr('Prix de vente en GC', 'Sale price in GC'));
    input.addEventListener('change', () => { const v = Math.round(Number(input.value)); mk.price = Math.max(rules.minPrice, Math.min(rules.maxPrice, Number.isFinite(v) ? v : mk.price)); render(); });
    el(row, 'span', 'u', 'GC');
    const plus = el(row, 'button', 'round', '+'); plus.setAttribute('aria-label', tr('Monter de 100 GC', '100 GC more')); plus.addEventListener('click', step(100));
    const sug = suggested(mk.sell), quick = el(side, 'div', 'quick');
    for (const [label, v] of [[tr('RAPIDE', 'QUICK'), sug * 0.9], [tr('CONSEILLÉ', 'SUGGESTED'), sug], [tr('PATIENT', 'PATIENT'), sug * 1.15]]) {
      const p = Math.max(rules.minPrice, Math.min(rules.maxPrice, Math.round(v / 50) * 50));
      const b = el(quick, 'button', p === mk.price ? 'on' : null);
      el(b, 'span', 'l', label); el(b, 'span', 'v', number(p));
      b.addEventListener('click', () => { mk.price = p; render(); });
    }
    const st = mk.data.stats?.[mk.sell];
    el(side, 'div', 'note center', st?.count ? tr(`Vendue ${st.count} fois ce mois, autour de ${number(st.avg)} GC.`, `Sold ${st.count} times this month, around ${number(st.avg)} GC.`) : tr('Jamais vendue encore : le prix conseillé suit sa rareté.', 'Never sold yet: the suggested price follows its rarity.'));
    el(side, 'div', 'label', tr('EN VENTE PENDANT', 'ON SALE FOR'));
    const seg = el(side, 'div', 'seg');
    for (const d of rules.days) {
      const b = el(seg, 'button', d === mk.days ? 'on' : null, d === 1 ? '24 h' : tr(`${d} jours`, `${d} days`));
      b.addEventListener('click', () => { mk.days = d; render(); });
    }
    const net = mk.price - Math.floor(mk.price * rules.fee / 100);
    const get = el(side, 'div', 'receive');
    const words = el(get, 'div');
    el(words, 'div', 'a', tr('Tu reçois', 'You get'));
    el(words, 'div', 'b', tr(`après ${rules.fee} % de frais`, `after the ${rules.fee} % fee`));
    priceTag(get, net, true);
    const full = (mk.data.mine?.list?.length || 0) >= rules.maxListings;
    const go = el(side, 'button', 'button buy', mk.busy ? '…' : full ? tr(`${rules.maxListings} annonces au plus`, `${rules.maxListings} listings at most`) : tr('METTRE EN VENTE', 'PUT ON SALE'));
    go.disabled = mk.busy || full;
    go.addEventListener('click', async () => {
      const out = await marketPost({ action: 'list', item: mk.sell, price: mk.price, days: mk.days });
      if (out) { ApexAlertSafe(tr('En vente', 'On sale'), tr(`${i.name} · ${number(mk.price)} GC`, `${i.name} · ${number(mk.price)} GC`)); mk.view = 'mine'; mk.sell = null; mk.price = null; render(); }
    });
    el(side, 'div', 'note center', tr('Annulable tant que personne n\'a acheté · payé en GC uniquement', 'Can be cancelled until someone buys · GC only'));
  }

  function renderMine(m, e) {
    const mine = mk.data.mine;
    const wrap = el(m, 'div', 'mine');
    const lists = el(wrap, 'div', 'panel');
    el(lists, 'div', 'label', tr(`EN VENTE · ${mine.list.length} / ${mk.data.rules.maxListings}`, `ON SALE · ${mine.list.length} / ${mk.data.rules.maxListings}`));
    if (!mine.list.length) el(lists, 'div', 'note', tr('Aucune annonce en cours.', 'No listing running.'));
    for (const l of mine.list) {
      const i = itemOf(l.item), r = el(lists, 'div', 'line');
      r.style.setProperty('--rarity', rarityOf(i?.rarity).color);
      itemPicture(r, i?.kind, i?.index, true);
      const w = el(r, 'div', 'words');
      el(w, 'div', 'n', i?.name ?? l.item);
      el(w, 'div', 'note', `${rarityName(i?.rarity)} · ${left(l.expires)}`);
      priceTag(r, l.price);
      const c = el(r, 'button', 'button', tr('Retirer', 'Take back'));
      c.disabled = mk.busy;
      c.addEventListener('click', () => marketPost({ action: 'cancel', listing: l.id }));
    }
    const hist = el(wrap, 'div', 'panel');
    el(hist, 'div', 'label', tr('HISTORIQUE', 'HISTORY'));
    const all = [...mine.sold.map(s => ({ ...s, sold: true })), ...mine.bought.map(s => ({ ...s, sold: false }))].sort((a, b) => b.time - a.time).slice(0, 12);
    if (!all.length) el(hist, 'div', 'note', tr('Pas encore de vente ni d\'achat.', 'No sale or purchase yet.'));
    for (const s of all) {
      const i = itemOf(s.item), r = el(hist, 'div', 'line small');
      r.style.setProperty('--rarity', rarityOf(i?.rarity).color);
      const w = el(r, 'div', 'words');
      el(w, 'div', 'n', i?.name ?? s.item);
      el(w, 'div', 'note', (s.sold ? tr('Vendu', 'Sold') : tr('Acheté', 'Bought')) + ' · ' + ago(s.time));
      el(r, 'span', 'gc ' + (s.sold ? 'up' : 'down'), (s.sold ? '+' : '−') + number(s.sold ? s.price - Math.floor(s.price * mk.data.rules.fee / 100) : s.price) + ' GC');
    }
  }

  function renderEarn(body, e) {
    const r = e.rules || {};
    const rows = [
      ['🏁', tr('Course en multijoueur', 'Multiplayer race'), tr('20 GC à l\'arrivée, +15 par pilote battu, +30 pour la victoire. ×1,5 à partir de 3 min, ×2 à partir de 8 min ou en endurance, ×1,5 en tournoi. '
        + `Les ${r.racesFull} premières courses du jour à plein tarif, la moitié jusqu'à ${r.racesHalf}, puis un quart. Il faut au moins deux joueurs connectés à leur compte.`,
      '20 GC for finishing, +15 per driver beaten, +30 for the win. ×1.5 from 3 min, ×2 from 8 min or in endurance, ×1.5 in a tournament. '
        + `The first ${r.racesFull} races of the day in full, half up to ${r.racesHalf}, then a quarter. At least two players logged in to their account.`),
      tr(`${e.today.races} aujourd'hui`, `${e.today.races} today`)],
      ['🏎️', tr('Arrivée en solo', 'Solo finish'), tr(`5 GC par arrivée (${r.clientCap} par jour au plus), 25 de plus la première fois sur chaque piste officielle.`,
        `5 GC a finish (${r.clientCap} a day at most), 25 more the first time on each official track.`), `${e.today.client} / ${r.clientCap}`],
      ['🎁', tr('Piste de la semaine', 'Track of the Week'), tr('150 GC et un coffre gratuit la première fois que vous la bouclez, chaque semaine.', '150 GC and a free crate the first time you finish it, each week.'),
        e.weekDone ? tr('✓ Validée', '✓ Done') : (e.weekDone === false ? tr('À faire', 'To do') : '')],
      ['⏱️', tr('Record perso', 'Personal best'), tr(`30 GC par nouveau record sur un circuit du mod (${r.recordsCap} par jour).`, `30 GC a new best on a circuit of the mod (${r.recordsCap} a day).`), `${e.today.records} / ${r.recordsCap}`],
      ['🏆', tr('Tournoi spécial', 'Special tournament'), tr('600 GC au vainqueur, 300 sur le podium, 100 pour chaque participant, et un coffre secret à chacun, à la fin du tournoi.', '600 GC to the winner, 300 on the podium, 100 to every player, and a secret crate to each, once it ends.'), ''],
      ['📅', tr('Connexion du jour', 'Daily visit'), tr('20 GC, puis 10 de plus chaque jour de suite, jusqu\'à 70.', '20 GC, then 10 more each day in a row, up to 70.'),
        tr(`série : ${e.streak} ${plural(e.streak, 'jour', 'jours')}`, `streak: ${e.streak} ${plural(e.streak, 'day', 'days')}`)],
      ['🎖️', tr('Badges', 'Badges'), tr('100 à 1 000 GC à chaque palier de badge atteint (distance, temps, victoires, tournois, pistes).', '100 to 1,000 GC each badge tier reached (distance, time, wins, tournaments, tracks).'), ''],
    ];
    const list = el(body, 'div', 'earn');
    for (const [icon, title, text, count] of rows) {
      const row = el(list, 'div', 'row');
      el(row, 'div', 'icon', icon);
      const words = el(row, 'div', 'words');
      el(words, 'div', 'title', title);
      el(words, 'div', 'text', text);
      if (count) el(row, 'div', 'count' + (count === tr('✓ Validée', '✓ Done') ? ' done' : ''), count);
    }
  }

  // ---------------------------------------------------------------- styles
  const STYLE = `
/* the home screen: the balance (top right) and the Boutique tile, in gold */
#ui .menu-ui > .apex-coins-button {
  position: absolute; z-index: 3; top: 76px; right: calc(16px + var(--safe-area-horizontal, 0px));
  display: flex; align-items: center; gap: 10px; padding: 10px 20px 10px 16px; cursor: pointer; outline: none;
  border-radius: var(--apx-r-pill, 999px); background-color: var(--apx-glass-strong, rgba(10, 12, 17, 0.92));
  box-shadow: inset 0 0 0 1px rgba(247, 194, 26, 0.45), var(--apx-shadow, 0 18px 50px rgba(0, 0, 0, 0.45));
  color: #f7c21a; font-family: var(--apx-font, sans-serif); font-size: 17px; font-weight: 800; pointer-events: auto;
  font-variant-numeric: tabular-nums; transition: background-color 0.15s;
}
#ui .menu-ui > .apex-coins-button:hover, #ui .menu-ui > .apex-coins-button:focus-visible { background-color: var(--apx-ink-700, #222835); }
#ui .menu-ui > .apex-coins-button .icon { font-size: 19px; }
#ui .menu-ui > .apex-coins-button .dot, #ui .menu-ui .apex-shop-tile > .dot { display: none; width: 9px; height: 9px; border-radius: 50%; background: var(--apx-accent, #e00a14); }
#ui .menu-ui > .apex-coins-button.free .dot { display: block; }
#ui .menu-ui > .apex-coins-button.open { background-color: var(--apx-ink-700, #222835); }
#ui .menu-ui.loading-screen > .apex-coins-button, #ui .menu-ui:has(> .main-buttons-container.hidden) > .apex-coins-button,
#ui .menu-ui:has(> .main-buttons-container.hidden) > .apex-coins-menu { display: none; }
#ui .menu-ui > .apex-coins-menu {
  position: absolute; z-index: 4; top: 128px; right: calc(16px + var(--safe-area-horizontal, 0px)); min-width: 250px; padding: 8px;
  border-radius: 16px; background-color: var(--apx-glass-strong, rgba(10, 12, 17, 0.94)); backdrop-filter: var(--apx-blur);
  box-shadow: inset 0 0 0 1px rgba(247, 194, 26, 0.35), var(--apx-shadow, 0 18px 50px rgba(0, 0, 0, 0.45));
  font-family: var(--apx-font, sans-serif); color: var(--apx-fg, #f3f5f8); text-align: left; pointer-events: auto;
  animation: apx-menu-in 0.16s ease-out; transform-origin: top right;
}
@keyframes apx-menu-in { from { opacity: 0; transform: translateY(-6px) scale(0.97); } }
#ui .apex-coins-menu .head { display: flex; flex-direction: column; gap: 4px; padding: 8px 10px 10px; font-size: 15px; font-weight: 700; font-variant-numeric: tabular-nums; }
#ui .apex-coins-menu .coins { font-size: 17px; font-weight: 800; color: #f7c21a; }
#ui .apex-coins-menu .frags { color: #9cfff0; }
#ui .apex-coins-menu .free { color: #ffd76a; }
#ui .apex-coins-menu .off { max-width: 230px; font-weight: 600; line-height: 1.35; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.62)); }
#ui .apex-coins-menu .go {
  display: block; width: 100%; padding: 11px 14px; border: none; border-radius: 10px; cursor: pointer; text-align: left;
  font: inherit; font-size: 15px; font-weight: 800; color: #1a1300; background: linear-gradient(180deg, #ffe27a, #f7c21a);
}
#ui .apex-coins-menu .go::after { content: ' →'; }
#ui .apex-coins-menu .go:hover, #ui .apex-coins-menu .go:focus-visible { filter: brightness(1.08); outline: none; }
/* six tiles instead of five: a little narrower, so they still fit */
#ui .menu-ui > .main-buttons-container:has(> .apex-shop-tile) > .button-image { width: 178px; margin-left: 7px; margin-right: 7px; }
#ui .menu-ui .apex-shop-tile { position: relative; }
#ui .menu-ui .apex-shop-tile {
  background: radial-gradient(ellipse 90% 60% at 50% 0%, rgba(247, 194, 26, 0.22), transparent 75%), linear-gradient(180deg, rgba(255, 255, 255, 0.075), rgba(255, 255, 255, 0.02)), var(--apx-glass);
  box-shadow: inset 0 0 0 3px #f7c21a, inset 0 0 22px rgba(247, 194, 26, 0.25), 0 0 26px rgba(247, 194, 26, 0.3), 0 14px 44px rgba(0, 0, 0, 0.35);
}
#ui .menu-ui .apex-shop-tile:hover:not(:disabled) {
  background: radial-gradient(ellipse 90% 60% at 50% 0%, rgba(247, 194, 26, 0.32), transparent 75%), linear-gradient(180deg, rgba(255, 255, 255, 0.12), rgba(255, 255, 255, 0.03)), var(--apx-glass);
  box-shadow: inset 0 0 0 3px #ffd84a, inset 0 0 26px rgba(247, 194, 26, 0.35), 0 0 40px rgba(247, 194, 26, 0.45), 0 20px 60px rgba(0, 0, 0, 0.4);
}
#ui .menu-ui .apex-shop-tile > img { opacity: 1; }
#ui .menu-ui .apex-shop-tile > p { color: #f7c21a; font-weight: 800; }
#ui .menu-ui .apex-shop-tile.free > .dot { display: block; position: absolute; top: 14px; right: 14px; width: 12px; height: 12px; box-shadow: 0 0 10px var(--apx-accent, #e00a14); }
#ui .apex-alert.coins { border-left-color: #f7c21a; }
#ui .apex-alert.coins .title { color: #f7c21a; }

/* the Boutique: a screen of its own */
#ui .apex-shop {
  position: absolute; inset: 0; z-index: 99; overflow: hidden; pointer-events: auto;
  font-family: var(--apx-font, sans-serif); color: var(--apx-fg, #f3f5f8); text-align: left;
  background:
    radial-gradient(ellipse 55% 42% at 50% -4%, rgba(255, 206, 70, 0.30), transparent 72%),
    radial-gradient(ellipse 45% 40% at 92% 104%, rgba(224, 10, 20, 0.22), transparent 70%),
    radial-gradient(ellipse 42% 38% at 6% 100%, rgba(166, 92, 255, 0.20), transparent 70%),
    repeating-linear-gradient(135deg, rgba(255, 255, 255, 0.022) 0 2px, transparent 2px 30px),
    linear-gradient(180deg, #161a28 0%, #0b0d15 55%, #07080c 100%);
  animation: apx-shop-in 0.35s ease-out;
}
@keyframes apx-shop-in { from { opacity: 0; } }
/* the floor's lines, like a showroom's, and the coins drifting in the light */
#ui .apex-shop .decor { position: absolute; inset: 0; pointer-events: none; }
#ui .apex-shop .decor::after {
  content: ''; position: absolute; left: -20%; right: -20%; bottom: 0; height: 34%;
  background: repeating-linear-gradient(90deg, rgba(247, 194, 26, 0.07) 0 1px, transparent 1px 90px), linear-gradient(to top, rgba(247, 194, 26, 0.06), transparent);
  transform: perspective(500px) rotateX(58deg); transform-origin: bottom; mask-image: linear-gradient(to top, #000, transparent);
}
#ui .apex-shop .coin {
  position: absolute; display: flex; align-items: center; justify-content: center; width: 64px; height: 64px; border-radius: 50%;
  font-size: 20px; font-weight: 900; font-style: italic; color: rgba(120, 80, 0, 0.75);
  background: radial-gradient(circle at 35% 30%, #fff3b0, #f7c21a 45%, #b8860b 100%);
  box-shadow: inset 0 0 0 4px rgba(255, 236, 150, 0.6), inset 0 -4px 8px rgba(120, 70, 0, 0.5), 0 0 30px rgba(247, 194, 26, 0.35);
  opacity: 0.16; filter: blur(1px); animation: apx-coin-drift 14s ease-in-out infinite;
}
#ui .apex-shop .coin.c0 { left: 6%; top: 18%; transform: scale(1.3); }
#ui .apex-shop .coin.c1 { left: 88%; top: 14%; animation-delay: -3s; }
#ui .apex-shop .coin.c2 { left: 78%; top: 62%; transform: scale(0.7); animation-delay: -6s; }
#ui .apex-shop .coin.c3 { left: 14%; top: 70%; transform: scale(0.85); animation-delay: -9s; }
#ui .apex-shop .coin.c4 { left: 48%; top: 82%; transform: scale(0.6); animation-delay: -2s; filter: blur(3px); }
#ui .apex-shop .coin.c5 { left: 94%; top: 40%; transform: scale(1.6); animation-delay: -7s; filter: blur(4px); }
#ui .apex-shop .coin.c6 { left: 2%; top: 44%; transform: scale(0.55); animation-delay: -11s; filter: blur(2px); }
@keyframes apx-coin-drift { 0%, 100% { translate: 0 0; rotate: -12deg; } 50% { translate: 0 -26px; rotate: 14deg; } }
#ui .apex-shop .page {
  position: relative; display: flex; flex-direction: column; height: 100%; box-sizing: border-box;
  width: 100%; margin: 0; padding: 16px calc(28px + var(--safe-area-horizontal, 0px)) 0;   /* the whole screen (2.29) */
}
#ui .apex-shop .top { display: flex; align-items: center; gap: 20px; }
#ui .apex-shop .top .button.back { margin: 0; font-size: 18px; padding: 8px 14px; }
#ui .apex-shop .top .button.back > img.button-icon { width: 20px; height: 20px; }
#ui .apex-shop .top .title { display: flex; flex-direction: column; }
#ui .apex-shop h1 {
  margin: 0; font-size: 38px; font-weight: 900; font-style: italic; letter-spacing: 0.06em; text-transform: uppercase; line-height: 1;
  background: linear-gradient(180deg, #fff6c8, #f7c21a 55%, #c98a00); -webkit-background-clip: text; background-clip: text; color: transparent;
  filter: drop-shadow(0 3px 12px rgba(247, 194, 26, 0.35));
}
#ui .apex-shop .top .sub { font-size: 12px; font-weight: 700; letter-spacing: 0.3em; text-transform: uppercase; color: var(--apx-fg-subtle, rgba(243, 245, 248, 0.4)); }
#ui .apex-shop .wallet { display: flex; gap: 10px; margin-left: auto; font-size: 18px; font-weight: 800; font-variant-numeric: tabular-nums; }
#ui .apex-shop .wallet span { padding: 9px 16px; border-radius: 999px; background-color: rgba(10, 12, 17, 0.7); }
#ui .apex-shop .wallet .coins { color: #f7c21a; box-shadow: inset 0 0 0 1px rgba(247, 194, 26, 0.5); }
#ui .apex-shop .wallet .frags { color: #9cfff0; box-shadow: inset 0 0 0 1px rgba(156, 255, 240, 0.35); }
#ui .apex-shop .tabs { display: flex; gap: 6px; margin-top: 18px; padding: 5px; align-self: flex-start; border-radius: 999px; background-color: rgba(10, 12, 17, 0.6); box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)); }
#ui .apex-shop .tabs button {
  padding: 9px 20px; border: none; border-radius: 999px; cursor: pointer; font: inherit; font-size: 15px; font-weight: 800;
  color: var(--apx-fg-muted, rgba(243, 245, 248, 0.62)); background: none;
}
#ui .apex-shop .tabs button:hover { color: var(--apx-fg, #f3f5f8); background-color: var(--apx-fill, rgba(255, 255, 255, 0.055)); }
#ui .apex-shop .tabs button.on { color: #1a1300; background: linear-gradient(180deg, #ffe27a, #f7c21a); }
#ui .apex-shop .content { flex: 1; min-height: 0; overflow-x: hidden; overflow-y: auto; scrollbar-width: none; margin-top: 14px; padding: 6px 4px 28px; }
#ui .apex-shop .content::-webkit-scrollbar { display: none; }
#ui .apex-shop .message { padding: 60px 10px; text-align: center; font-size: 17px; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.62)); }
#ui .apex-shop .note { margin: 14px 2px 0 2px; font-size: 14px; line-height: 1.45; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.62)); }
#ui .apex-shop button.buy, #ui .apex-shop button.make {
  padding: 11px 20px; border: none; border-radius: 999px; cursor: pointer; font: inherit; font-size: 16px; font-weight: 800;
  color: #fff; background-color: var(--apx-accent, #e00a14); box-shadow: 0 8px 22px rgba(224, 10, 20, 0.28);
}
#ui .apex-shop button.buy { min-width: 150px; }
#ui .apex-shop .crate button.buy { min-width: 0; width: 100%; max-width: 200px; }
#ui .apex-shop button.buy:hover:not(:disabled), #ui .apex-shop button.make:hover:not(:disabled) { background-color: #ff3a42; }
#ui .apex-shop button.buy:disabled, #ui .apex-shop button.make:disabled { cursor: default; opacity: 0.4; box-shadow: none; }
/* À la une (2.28): a pack featured above the crates, as the home screen's Track of the Week */
#ui .apex-shop .section {
  margin: 4px 2px 12px; padding-bottom: 8px; font-size: 14px; font-weight: 800; letter-spacing: 0.22em; text-transform: uppercase;
  color: var(--apx-fg-muted, rgba(243, 245, 248, 0.62)); border-bottom: 1px solid var(--apx-line, rgba(255, 255, 255, 0.09));
}
#ui .apex-shop .featured + .section { margin-top: 26px; }
#ui .apex-shop .featured {
  display: flex; align-items: stretch; gap: 26px; padding: 18px 26px 18px 18px; border-radius: 22px;
  background: radial-gradient(ellipse 60% 90% at 0% 50%, color-mix(in srgb, var(--rarity) 20%, transparent), transparent 70%),
    linear-gradient(100deg, rgba(20, 9, 59, 0.85), rgba(10, 12, 17, 0.88) 60%);
  box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--rarity) 55%, transparent), 0 0 34px color-mix(in srgb, var(--rarity) 18%, transparent), 0 18px 40px rgba(0, 0, 0, 0.35);
}
#ui .apex-shop .featured .shots { display: grid; grid-template-columns: 1.7fr 1fr; grid-template-rows: 1fr 1fr; gap: 10px; flex: 0 0 56%; }
#ui .apex-shop .featured .shot {
  position: relative; overflow: hidden; border-radius: 14px; background: radial-gradient(ellipse at 50% 40%, rgba(255, 255, 255, 0.10), rgba(255, 255, 255, 0.02) 70%);
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.08);
}
#ui .apex-shop .featured .shot.main { grid-row: span 2; }
#ui .apex-shop .featured .shot .pic { display: flex; align-items: center; justify-content: center; height: 100%; min-height: 118px; font-size: 34px; }
#ui .apex-shop .featured .shot .pic img { display: block; width: 100%; height: 100%; object-fit: contain; }
#ui .apex-shop .featured .shot .pic { aspect-ratio: auto; }   /* the whole screen wide: its height set by the small shots, not its width */
#ui .apex-shop .featured .shot:not(.main) .pic { height: clamp(110px, 15vh, 170px); }
#ui .apex-shop .featured .shot.main .pic { position: absolute; inset: 0; height: auto; }
#ui .apex-shop .featured .shot:not(.main) .pic img { object-fit: cover; }
#ui .apex-shop .featured .shot .label {
  position: absolute; left: 10px; bottom: 8px; display: flex; flex-direction: column; padding: 4px 9px; border-radius: 8px; background: rgba(10, 12, 18, 0.72);
}
#ui .apex-shop .featured .shot .kind { font-size: 11px; font-weight: 800; letter-spacing: 0.12em; text-transform: uppercase; color: var(--rarity); }
#ui .apex-shop .featured .shot .name { font-size: 14px; font-weight: 800; }
#ui .apex-shop .featured .shot.owned .pic { opacity: 0.55; }
#ui .apex-shop .featured .info { display: flex; flex-direction: column; justify-content: center; align-items: flex-start; gap: 10px; flex: 1; }
#ui .apex-shop .featured .kicker { font-size: 13px; font-weight: 800; letter-spacing: 0.2em; text-transform: uppercase; color: var(--rarity); }
#ui .apex-shop .featured .title { font-size: 34px; font-weight: 900; line-height: 1.05; }
#ui .apex-shop .featured .what { font-size: 15px; line-height: 1.45; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.62)); }
#ui .apex-shop .featured .have, #ui .apex-shop .featured .short { font-size: 14px; font-weight: 700; color: #f7c21a; }
#ui .apex-shop .featured button.buy { margin-top: 6px; min-width: 190px; font-size: 18px; padding: 13px 26px; }
#ui .apex-shop .featured button.buy.asking { color: #1a1300; background: linear-gradient(180deg, #ffe27a, #f7c21a); box-shadow: 0 8px 22px rgba(247, 194, 26, 0.35); }
/* the crates, each on its stand */
#ui .apex-shop .crates { display: grid; grid-template-columns: repeat(var(--n, 4), minmax(0, 1fr)); gap: 16px; }
#ui .apex-shop .crate.daily { --c: #c88a52; }
#ui .apex-shop .crate { cursor: pointer; }
#ui .apex-shop .crate.picked { box-shadow: inset 0 0 0 2px var(--c), 0 0 28px color-mix(in srgb, var(--c) 35%, transparent), 0 18px 40px rgba(0, 0, 0, 0.35); }
#ui .apex-shop .odds.swap .chip { animation: apx-chip-in 0.35s var(--apx-ease, ease) backwards; }
#ui .apex-shop .odds.swap .chip:nth-child(3) { animation-delay: 0.04s; }
#ui .apex-shop .odds.swap .chip:nth-child(4) { animation-delay: 0.08s; }
#ui .apex-shop .odds.swap .chip:nth-child(5) { animation-delay: 0.12s; }
#ui .apex-shop .odds.swap .chip:nth-child(6) { animation-delay: 0.16s; }
@keyframes apx-chip-in { from { opacity: 0; transform: translateY(6px) scale(0.9); } }
/* the crate of the day in plain wood, the secret one in chrome */
#ui .apx-crate-art.daily .f {
  background: repeating-linear-gradient(90deg, rgba(58, 28, 8, 0.55) 0 2px, transparent 2px 23px),
    repeating-linear-gradient(90deg, rgba(255, 230, 190, 0.07) 0 1px, transparent 1px 5px, rgba(70, 35, 10, 0.12) 5px 6px, transparent 6px 11px),
    color-mix(in srgb, #b4783f var(--mix, 75%), var(--shade, #000));
}
#ui .apx-crate-art.daily .band { background: linear-gradient(90deg, #3b2a1c, #5c4632, #3b2a1c); }
#ui .apx-crate-art.secret .f {
  background: linear-gradient(125deg, rgba(255, 255, 255, 0) 10%, rgba(255, 255, 255, 0.85) 26%, rgba(255, 255, 255, 0) 38%, rgba(255, 255, 255, 0.4) 60%, rgba(255, 255, 255, 0) 72%) 0 0 / 300% 100%,
    linear-gradient(180deg, #f4f7fb, #9aa5b5 48%, #e3e9f1 52%, #7d8798), color-mix(in srgb, #cfd6e0 var(--mix, 75%), var(--shade, #000));
  background-blend-mode: screen, multiply, normal;
  box-shadow: inset 0 0 0 2px rgba(255, 255, 255, 0.5), inset 0 0 0 4px rgba(40, 46, 58, 0.35);
  animation: apx-chrome 4s linear infinite;
}
#ui .apx-crate-art.secret .band { background: linear-gradient(90deg, #1b1f28, #555e70, #1b1f28); }
@keyframes apx-chrome { from { background-position: 100% 0, 0 0, 0 0; } to { background-position: -200% 0, 0 0, 0 0; } }
#ui .apex-shop button.buy.free:not(:disabled) { color: #1a1300; background: linear-gradient(180deg, #ffe27a, #f7c21a); box-shadow: 0 8px 22px rgba(247, 194, 26, 0.3); }
#ui .apex-shop .crate {
  --c: #f7c21a;
  display: flex; flex-direction: column; align-items: center; gap: 10px; padding: 26px 18px 20px; border-radius: 18px; text-align: center;
  background: radial-gradient(ellipse 80% 55% at 50% 0%, color-mix(in srgb, var(--c) 24%, transparent), transparent 75%), rgba(10, 12, 17, 0.72);
  box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--c) 45%, transparent), 0 18px 40px rgba(0, 0, 0, 0.35);
  transition: transform 0.25s var(--apx-ease, ease);
}
#ui .apex-shop .crate:hover { transform: translateY(-4px); }
#ui .apex-shop .crate.epic { --c: #a65cff; }
#ui .apex-shop .crate.legendary { --c: #f7c21a; }
#ui .apex-shop .crate.secret { --c: #dfe6f0; }
#ui .apex-shop .crate.weekly { --c: #22e6c8; }
#ui .apex-shop .crate .name { margin-top: 8px; font-size: 21px; font-weight: 900; }
#ui .apex-shop .crate .what { flex: 1; font-size: 14px; line-height: 1.4; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.62)); }
#ui .apex-shop .odds { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 22px; }
#ui .apex-shop .odds .title { font-size: 13px; font-weight: 800; letter-spacing: 0.1em; text-transform: uppercase; color: var(--apx-fg-subtle, rgba(243, 245, 248, 0.4)); }
#ui .apex-shop .chip { padding: 4px 10px; border-radius: 999px; font-size: 13px; font-weight: 700; color: var(--rarity); background: rgba(10, 12, 17, 0.6); box-shadow: inset 0 0 0 1px var(--rarity); }
/* the items, as they look */
#ui .apex-shop .pic, #ui .apex-crate-scene .pic { display: flex; align-items: center; justify-content: center; aspect-ratio: 1; }
#ui .apex-shop .pic > img, #ui .apex-crate-scene .pic > img { width: 100%; height: 100%; object-fit: contain; animation: apx-pic-in 0.3s ease-out; }
#ui .apex-shop .pic > .sign, #ui .apex-crate-scene .pic > .sign { font-size: 40px; opacity: 0.5; }
@keyframes apx-pic-in { from { opacity: 0; transform: scale(0.92); } }
#ui .apex-shop .group { margin: 20px 2px 10px; font-size: 14px; font-weight: 900; letter-spacing: 0.1em; text-transform: uppercase; color: var(--rarity); }
#ui .apex-shop .craft { display: grid; grid-template-columns: repeat(auto-fill, minmax(168px, 1fr)); gap: 12px; }
#ui .apex-shop .craft .item {
  display: flex; flex-direction: column; align-items: center; gap: 3px; padding: 8px 10px 12px; border-radius: 14px; text-align: center;
  background: linear-gradient(to bottom, color-mix(in srgb, var(--rarity) 22%, transparent), rgba(10, 12, 17, 0.75) 60%);
  box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--rarity) 55%, transparent);
}
#ui .apex-shop .craft .pic { width: 100%; max-width: 150px; }
#ui .apex-shop .scrap .item { position: relative; }
#ui .apex-shop .sorter { display: flex; flex-wrap: wrap; gap: 8px; margin: 4px 0 14px; }
#ui .apex-shop .sorter .sort {
  --rarity: #f3f5f8; display: inline-flex; align-items: center; gap: 7px; padding: 6px 12px; border: 0; border-radius: 999px; cursor: pointer;
  font: inherit; font-size: 13px; font-weight: 800; color: var(--rarity); background: rgba(10, 12, 17, 0.6); box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--rarity) 55%, transparent);
  transition: background 0.2s, transform 0.2s;
}
#ui .apex-shop .sorter .sort .n { min-width: 18px; padding: 1px 6px; border-radius: 999px; font-size: 12px; background: rgba(255, 255, 255, 0.1); }
#ui .apex-shop .sorter .sort:hover:not(:disabled) { transform: translateY(-1px); background: color-mix(in srgb, var(--rarity) 18%, rgba(10, 12, 17, 0.6)); }
#ui .apex-shop .sorter .sort.on { color: #0a0c11; background: var(--rarity); box-shadow: 0 0 16px color-mix(in srgb, var(--rarity) 45%, transparent); }
#ui .apex-shop .sorter .sort.on .n { background: rgba(0, 0, 0, 0.18); }
#ui .apex-shop .sorter .sort:disabled { cursor: default; opacity: 0.3; }
#ui .apex-shop .scrap .item.ready { box-shadow: inset 0 0 0 2px var(--rarity), 0 0 22px color-mix(in srgb, var(--rarity) 35%, transparent); }
#ui .apex-shop .scrap .count { display: flex; gap: 5px; margin-top: 6px; }
#ui .apex-shop .scrap .count > span { width: 22px; height: 6px; border-radius: 3px; background: rgba(255, 255, 255, 0.15); }
#ui .apex-shop .scrap .count > span.on { background: var(--rarity); box-shadow: 0 0 8px var(--rarity); }
#ui .apex-shop .scrap .copies { position: absolute; top: 8px; right: 10px; padding: 2px 8px; border-radius: 999px; font-size: 13px; font-weight: 900; background: rgba(10, 12, 17, 0.8); color: var(--rarity); }
#ui .apex-shop .scrap .item.ready button.make { background-color: #22b864; }
#ui .apex-shop .scrap .item.ready button.make:hover:not(:disabled) { background-color: #2fd477; }
#ui .apex-shop .craft .name { font-size: 15px; font-weight: 800; line-height: 1.2; }
#ui .apex-shop .craft .kind { font-size: 12px; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.62)); }
#ui .apex-shop .craft button.make { margin-top: 8px; padding: 8px 14px; font-size: 13px; }
#ui .apex-shop .earn .row {
  display: flex; align-items: center; gap: 16px; margin-bottom: 10px; padding: 14px 18px; border-radius: 14px;
  background-color: rgba(10, 12, 17, 0.7); box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09));
}
#ui .apex-shop .earn .icon { flex: none; width: 46px; height: 46px; border-radius: 12px; display: flex; align-items: center; justify-content: center; font-size: 24px; background: rgba(247, 194, 26, 0.12); }
#ui .apex-shop .earn .words { flex: 1; }
#ui .apex-shop .earn .title { font-size: 16px; font-weight: 800; margin-bottom: 3px; }
#ui .apex-shop .earn .text { font-size: 14px; line-height: 1.4; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.62)); }
#ui .apex-shop .earn .count { flex: none; font-size: 15px; font-weight: 800; color: #f7c21a; font-variant-numeric: tabular-nums; }
#ui .apex-shop .earn .count.done { padding: 5px 12px; border-radius: 999px; color: #3fe08a; background: rgba(63, 224, 138, 0.12); box-shadow: inset 0 0 0 1px rgba(63, 224, 138, 0.5); }
@media (max-width: 1000px) { #ui .apex-shop .crates { grid-template-columns: repeat(2, 1fr); } }
@media (max-width: 620px) { #ui .apex-shop .crates { grid-template-columns: 1fr; } }
@media (max-width: 820px) { #ui .apex-shop .top .sub { display: none; } }

/* the Marché (2.30) */
#ui .apex-shop .market { display: flex; flex-direction: column; gap: 14px; --cond: var(--apx-font-cond, var(--apx-font, sans-serif)); }
#ui .apex-shop .market .label { font-family: var(--cond); font-size: 13px; font-weight: 700; letter-spacing: 0.14em; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.66)); }
#ui .apex-shop .market .note { margin: 4px 0 0; }
#ui .apex-shop .market .note.center { text-align: center; }
#ui .apex-shop .market-tabs, #ui .apex-shop .market .seg { display: flex; gap: 3px; padding: 3px; align-self: flex-start; border-radius: var(--apx-r-md, 4px); background: rgba(255, 255, 255, 0.05); box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)); }
#ui .apex-shop .market-tabs button, #ui .apex-shop .market .seg button {
  padding: 8px 16px; border: none; border-radius: var(--apx-r-sm, 2px); cursor: pointer; font: inherit; font-size: 15px; font-weight: 600; color: rgba(243, 245, 248, 0.78); background: none;
}
#ui .apex-shop .market-tabs button { font-family: var(--cond); font-size: 18px; font-weight: 700; letter-spacing: 0.04em; padding: 8px 20px; }
#ui .apex-shop .market-tabs button.on, #ui .apex-shop .market .seg button.on { color: #0a0c11; background: #f3f5f8; }
#ui .apex-shop .market .panel { display: flex; flex-direction: column; gap: 10px; padding: 18px 20px; border-radius: var(--apx-r-md, 4px); background: rgba(10, 12, 17, 0.88); box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)); }
#ui .apex-shop .market .price { display: inline-flex; align-items: baseline; gap: 6px; font-family: var(--cond); font-weight: 700; font-variant-numeric: tabular-nums; }
#ui .apex-shop .market .price .n { font-size: 24px; }
#ui .apex-shop .market .price .u { font-size: 13px; letter-spacing: 0.1em; color: #f7c21a; }
#ui .apex-shop .market .price .gc-coin { font-size: 16px; }
#ui .apex-shop .market .price.big .n { font-size: 54px; line-height: 1; }
#ui .apex-shop .market .price.big .u { font-size: 20px; }
#ui .apex-shop .market .t { font-family: var(--cond); font-weight: 700; font-size: 14px; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.66)); }
#ui .apex-shop .market .t.up { color: #4ff0a1; }
#ui .apex-shop .market .t.down { color: #ff6b73; }
#ui .apex-shop .market .rarity-tag { display: inline-block; align-self: flex-start; padding: 3px 8px; border-radius: 2px; font-family: var(--cond); font-size: 13px; font-weight: 700; letter-spacing: 0.12em; color: #0a0c11; background: var(--rarity); }
#ui .apex-shop .market .pic > img { object-fit: cover; }
/* browse */
#ui .apex-shop .market .browse { display: flex; gap: 18px; align-items: flex-start; }
#ui .apex-shop .market .filters { width: 250px; flex: none; display: flex; flex-direction: column; gap: 10px; padding: 18px; border-radius: var(--apx-r-md, 4px); background: rgba(10, 12, 17, 0.88); box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)); }
#ui .apex-shop .market .chips { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 6px; }
#ui .apex-shop .market .chip { --rarity: #f3f5f8; padding: 6px 11px; border: none; border-radius: 3px; cursor: pointer; font: inherit; font-size: 14px; font-weight: 600; color: rgba(243, 245, 248, 0.85); background: none; box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.14); }
#ui .apex-shop .market .chip.on { color: #0a0c11; background: var(--rarity); box-shadow: none; }
#ui .apex-shop .market .toggle-row { display: flex; align-items: center; gap: 10px; font-size: 14px; font-weight: 600; cursor: pointer; }
#ui .apex-shop .market .toggle-row input { width: 18px; height: 18px; accent-color: var(--apx-accent, #e00a14); }
#ui .apex-shop .market .trends { display: flex; flex-direction: column; gap: 8px; }
#ui .apex-shop .market .trend { display: flex; align-items: center; gap: 8px; padding-left: 10px; box-shadow: inset 3px 0 0 var(--rarity); font-size: 14px; }
#ui .apex-shop .market .trend .n { flex: 1; font-weight: 600; }
#ui .apex-shop .market .trend .v { font-family: var(--cond); font-weight: 700; }
#ui .apex-shop .market .listings { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 12px; }
#ui .apex-shop .market .listings .bar { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
#ui .apex-shop .market .listings .count { font-weight: 700; }
#ui .apex-shop .market .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); gap: 12px; }
#ui .apex-shop .market .listing {
  display: flex; flex-direction: column; gap: 3px; padding: 0 0 12px; border: none; border-radius: var(--apx-r-md, 4px); overflow: hidden; cursor: pointer; text-align: left; font: inherit; color: inherit;
  background: rgba(10, 12, 17, 0.92); box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)), inset 0 -3px 0 var(--rarity); transition: transform 0.15s, box-shadow 0.15s;
}
#ui .apex-shop .market .listing:hover { transform: translateY(-3px); box-shadow: inset 0 0 0 2px var(--rarity), 0 10px 30px rgba(0, 0, 0, 0.35); }
#ui .apex-shop .market .listing .art { position: relative; height: 120px; margin-bottom: 6px; background: color-mix(in srgb, var(--rarity) 14%, transparent); }
#ui .apex-shop .market .listing .art .pic { width: 100%; height: 100%; aspect-ratio: auto; }
#ui .apex-shop .market .listing .art .rarity-tag { position: absolute; left: 8px; top: 8px; }
#ui .apex-shop .market .listing .kind, #ui .apex-shop .market .listing .name, #ui .apex-shop .market .listing .row, #ui .apex-shop .market .listing .who { padding: 0 12px; }
#ui .apex-shop .market .listing .kind { font-family: var(--cond); font-size: 12px; font-weight: 700; letter-spacing: 0.12em; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.66)); }
#ui .apex-shop .market .listing .name { font-family: var(--cond); font-size: 21px; font-weight: 700; line-height: 1.1; }
#ui .apex-shop .market .listing .row, #ui .apex-shop .market .listing .who { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
#ui .apex-shop .market .listing .who { font-size: 13px; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.66)); }
#ui .apex-shop .market .listing .who .seller { color: #f3f5f8; font-weight: 600; }
/* one listing, and selling */
#ui .apex-shop .market .back-link { align-self: flex-start; margin: 0; padding: 6px 12px; font-size: 15px; }
#ui .apex-shop .market .detail, #ui .apex-shop .market .sell { display: grid; grid-template-columns: minmax(0, 1fr) 380px; gap: 16px; align-items: start; }
#ui .apex-shop .market .detail .wide { grid-column: 1 / -1; }
#ui .apex-shop .market .stage {
  position: relative; display: flex; flex-direction: column; gap: 6px; min-height: 360px; padding: 22px; border-radius: 6px; overflow: hidden;
  background: radial-gradient(ellipse 60% 50% at 50% 60%, color-mix(in srgb, var(--rarity) 26%, transparent), transparent 75%), rgba(10, 12, 17, 0.9);
  box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--rarity) 45%, transparent);
}
#ui .apex-shop .market .stage > .pic { position: absolute; inset: 40px 30px 30px 30px; aspect-ratio: auto; }
#ui .apex-shop .market .stage > .pic > img { object-fit: contain; }
#ui .apex-shop .market .item-head { position: relative; display: flex; flex-direction: column; gap: 6px; }
#ui .apex-shop .market .item-head .name { font-family: var(--cond); font-size: 52px; font-weight: 700; line-height: 1; text-shadow: 0 2px 14px rgba(0, 0, 0, 0.6); }
#ui .apex-shop .market .stage > .note { position: relative; }
#ui .apex-shop .market .side { display: flex; flex-direction: column; gap: 14px; }
#ui .apex-shop .market button.buy { width: 100%; border-radius: var(--apx-r-md, 4px); font-family: var(--cond); font-size: 22px; letter-spacing: 0.08em; padding: 14px 20px; }
#ui .apex-shop .market button.buy.asking { color: #1a1300; background: #f7c21a; }
#ui .apex-shop .market button.buy:disabled { opacity: 0.45; cursor: default; box-shadow: none; }
#ui .apex-shop .market .seller-name { font-family: var(--cond); font-size: 24px; font-weight: 700; }
#ui .apex-shop .market .chart { height: 160px; }
#ui .apex-shop .market .chart svg { width: 100%; height: 100%; }
#ui .apex-shop .market .chart .line { fill: none; stroke: #4ff0a1; stroke-width: 3; vector-effect: non-scaling-stroke; }
#ui .apex-shop .market .chart .area { fill: rgba(79, 240, 161, 0.12); }
#ui .apex-shop .market .chart .empty { padding: 50px 0; text-align: center; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.66)); }
#ui .apex-shop .market .sell .stage { min-height: 520px; }
#ui .apex-shop .market .sell .stage > .pic { inset: 120px 30px 150px 30px; }
#ui .apex-shop .market .strip { position: absolute; left: 22px; right: 22px; bottom: 18px; display: flex; gap: 10px; overflow-x: auto; padding-bottom: 4px; }
#ui .apex-shop .market .mini {
  flex: none; width: 128px; display: flex; flex-direction: column; gap: 1px; padding: 0 0 8px; border: none; border-radius: var(--apx-r-md, 4px); overflow: hidden; cursor: pointer; text-align: left; font: inherit; color: inherit;
  background: rgba(10, 12, 17, 0.92); box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)), inset 0 -3px 0 var(--rarity);
}
#ui .apex-shop .market .mini.on { box-shadow: inset 0 0 0 3px #f3f5f8, inset 0 -3px 0 var(--rarity); }
#ui .apex-shop .market .mini .pic { height: 72px; aspect-ratio: auto; }
#ui .apex-shop .market .mini .n { padding: 4px 9px 0; font-size: 13px; font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
#ui .apex-shop .market .mini .c { padding: 0 9px; font-size: 12px; color: var(--rarity); }
#ui .apex-shop .market .stepper { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
#ui .apex-shop .market .stepper .round { width: 52px; height: 52px; flex: none; border-radius: 50%; border: none; cursor: pointer; font-size: 26px; color: #f3f5f8; background: rgba(255, 255, 255, 0.06); box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.16); }
#ui .apex-shop .market .stepper .amount { width: 100%; min-width: 0; padding: 0; border: none; background: none; text-align: center; font-family: var(--cond); font-size: 64px; font-weight: 700; color: #f3f5f8; -moz-appearance: textfield; }
#ui .apex-shop .market .stepper .amount::-webkit-inner-spin-button { -webkit-appearance: none; }
#ui .apex-shop .market .stepper .u { font-family: var(--cond); font-size: 22px; font-weight: 700; letter-spacing: 0.1em; color: #f7c21a; }
#ui .apex-shop .market .quick { display: flex; gap: 8px; }
#ui .apex-shop .market .quick button { flex: 1; display: flex; flex-direction: column; align-items: center; gap: 2px; padding: 10px 6px; border: none; border-radius: var(--apx-r-md, 4px); cursor: pointer; font: inherit; color: #f3f5f8; background: none; box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.14); }
#ui .apex-shop .market .quick button.on { color: #0a0c11; background: #f3f5f8; box-shadow: none; }
#ui .apex-shop .market .quick .l { font-family: var(--cond); font-size: 12px; font-weight: 700; letter-spacing: 0.12em; opacity: 0.75; }
#ui .apex-shop .market .quick .v { font-family: var(--cond); font-size: 20px; font-weight: 700; }
#ui .apex-shop .market .sell .seg { align-self: stretch; }
#ui .apex-shop .market .sell .seg button { flex: 1; }
#ui .apex-shop .market .receive { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 16px 18px; border-radius: var(--apx-r-md, 4px); background: rgba(247, 194, 26, 0.1); box-shadow: inset 0 0 0 1px rgba(247, 194, 26, 0.4); }
#ui .apex-shop .market .receive .a { font-size: 16px; font-weight: 700; }
#ui .apex-shop .market .receive .b { font-size: 13px; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.66)); }
#ui .apex-shop .market .receive .price.big .n { font-size: 40px; color: #f7c21a; }
/* mine */
#ui .apex-shop .market .mine { display: grid; grid-template-columns: minmax(0, 1.3fr) minmax(0, 1fr); gap: 16px; align-items: start; }
#ui .apex-shop .market .line { display: flex; align-items: center; gap: 12px; padding: 8px 10px 8px 12px; border-radius: 3px; background: rgba(255, 255, 255, 0.03); box-shadow: inset 3px 0 0 var(--rarity); }
#ui .apex-shop .market .line .pic { width: 84px; height: 56px; flex: none; aspect-ratio: auto; border-radius: 2px; overflow: hidden; }
#ui .apex-shop .market .line .words { flex: 1; min-width: 0; }
#ui .apex-shop .market .line .n { font-weight: 700; }
#ui .apex-shop .market .line .button { margin: 0; padding: 6px 12px; font-size: 14px; }
#ui .apex-shop .market .line .gc { font-family: var(--cond); font-weight: 700; font-size: 18px; }
#ui .apex-shop .market .line .gc.up { color: #4ff0a1; }
#ui .apex-shop .market .line .gc.down { color: #ff6b73; }
@media (max-width: 1000px) { #ui .apex-shop .market .browse { flex-direction: column; } #ui .apex-shop .market .filters { width: auto; } #ui .apex-shop .market .detail, #ui .apex-shop .market .sell, #ui .apex-shop .market .mine { grid-template-columns: 1fr; } }

/* a crate to open (checkCrates): the badges' notice, in gold */
#ui .apex-badge-toast.apex-crate-toast { box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)), 0 0 0 2px #f7c21a, 0 0 26px rgba(247, 194, 26, 0.35); }
#ui .apex-crate-toast .mark .gift { font-size: 34px; line-height: 1; }
#ui .apex-crate-toast .title { color: #f7c21a !important; }

/* a crate in 3D (crateArt): a wooden box of six faces seen in perspective, a band and a sign on its front, a lid
   hinged at the back edge, the light inside. Box 140 × 100 × 110 px, lid 152 × 22 × 122 px */
#ui .apx-crate-art { position: relative; width: 170px; height: 160px; perspective: 800px; perspective-origin: 50% 20%; }
#ui .apx-crate-art .crate3d {
  position: absolute; left: 50%; top: 62%; width: 0; height: 0; transform-style: preserve-3d;
  transform: rotateX(-20deg) rotateY(var(--ry, -28deg));
}
#ui .apx-crate-art .part { position: absolute; transform-style: preserve-3d; }
#ui .apx-crate-art .f {
  position: absolute; left: 50%; top: 50%; box-sizing: border-box; backface-visibility: hidden;
  background: repeating-linear-gradient(90deg, rgba(0, 0, 0, 0.13) 0 2px, transparent 2px 23px), color-mix(in srgb, var(--c) var(--mix, 75%), var(--shade, #000));
  box-shadow: inset 0 0 0 3px rgba(0, 0, 0, 0.22);
}
/* the box */
#ui .apx-crate-art .box .f.front, #ui .apx-crate-art .box .f.back { width: 140px; height: 100px; margin: -50px 0 0 -70px; }
#ui .apx-crate-art .box .f.left, #ui .apx-crate-art .box .f.right { width: 110px; height: 100px; margin: -50px 0 0 -55px; }
#ui .apx-crate-art .box .f.bottom, #ui .apx-crate-art .box .f.inside { width: 140px; height: 110px; margin: -55px 0 0 -70px; }
#ui .apx-crate-art .box .f.front { transform: translateZ(55px); --mix: 72%; --shade: #fff; }
#ui .apx-crate-art .box .f.back { transform: rotateY(180deg) translateZ(55px); --mix: 60%; }
#ui .apx-crate-art .box .f.right { transform: rotateY(90deg) translateZ(70px); --mix: 62%; }
#ui .apx-crate-art .box .f.left { transform: rotateY(-90deg) translateZ(70px); --mix: 80%; --shade: #fff; }
#ui .apx-crate-art .box .f.bottom { transform: rotateX(-90deg) translateZ(50px); --mix: 40%; }
#ui .apx-crate-art .box .f.inside { transform: rotateX(90deg) translateZ(44px); background: radial-gradient(ellipse at 50% 50%, #2a2410, #0b0a06 75%); box-shadow: inset 0 0 18px #000; }
#ui .apx-crate-art.opened .box .f.inside { background: radial-gradient(ellipse at 50% 50%, #fffbe6, color-mix(in srgb, var(--c) 60%, #fff) 45%, color-mix(in srgb, var(--c) 70%, #000)); box-shadow: none; }
#ui .apx-crate-art .band { position: absolute; left: 50%; top: 0; bottom: 0; width: 22px; transform: translateX(-50%); background: linear-gradient(90deg, #171a25, #2e3346, #171a25); }
#ui .apx-crate-art .sign {
  position: absolute; left: 50%; top: 50%; transform: translate(-50%, -46%); width: 48px; height: 48px; border-radius: 50%;
  display: flex; align-items: center; justify-content: center; font-size: 24px; background: #0a0c11; box-shadow: 0 0 0 3px var(--c), 0 0 16px color-mix(in srgb, var(--c) 70%, transparent);
}
/* the lid, hinged at its back edge (the origin: the back of its underside) */
#ui .apx-crate-art .lid { transform: translate3d(0, -61px, 0); transform-origin: 0 11px -61px; }
#ui .apx-crate-art .lid .f.top, #ui .apx-crate-art .lid .f.under { width: 152px; height: 122px; margin: -61px 0 0 -76px; }
#ui .apx-crate-art .lid .f.front, #ui .apx-crate-art .lid .f.back { width: 152px; height: 22px; margin: -11px 0 0 -76px; }
#ui .apx-crate-art .lid .f.left, #ui .apx-crate-art .lid .f.right { width: 122px; height: 22px; margin: -11px 0 0 -61px; }
#ui .apx-crate-art .lid .f.top { transform: rotateX(90deg) translateZ(11px); --mix: 62%; --shade: #fff; }
#ui .apx-crate-art .lid .f.under { transform: rotateX(-90deg) translateZ(11px); --mix: 45%; }
#ui .apx-crate-art .lid .f.front { transform: translateZ(61px); --mix: 80%; --shade: #fff; }
#ui .apx-crate-art .lid .f.back { transform: rotateY(180deg) translateZ(61px); --mix: 55%; }
#ui .apx-crate-art .lid .f.right { transform: rotateY(90deg) translateZ(76px); --mix: 58%; }
#ui .apx-crate-art .lid .f.left { transform: rotateY(-90deg) translateZ(76px); --mix: 85%; --shade: #fff; }
#ui .apx-crate-art .lid .f .band { width: 24px; }
/* the light that comes out once open */
#ui .apx-crate-art .light {
  position: absolute; z-index: 2; left: 50%; bottom: 62%; width: 200px; height: 380px; translate: -50% 0; transform-origin: bottom; opacity: 0; pointer-events: none;
  background: radial-gradient(ellipse 50% 100% at 50% 100%, rgba(255, 250, 220, 0.95), color-mix(in srgb, var(--c) 45%, transparent) 45%, transparent 75%);
  filter: blur(4px);
}
/* in the shop: turning slowly on itself */
#ui .apex-shop .crate .art { position: relative; display: flex; align-items: flex-end; justify-content: center; height: 140px; width: 100%; }
#ui .apex-shop .crate .art::after {
  content: ''; position: absolute; bottom: 2px; width: 180px; height: 24px; border-radius: 50%;
  background: radial-gradient(ellipse, color-mix(in srgb, var(--c) 45%, transparent), transparent 70%);
}
#ui .apex-shop .crate .apx-crate-art { z-index: 1; scale: 0.82; transform-origin: bottom; animation: apx-crate-float 3.2s ease-in-out infinite; }
#ui .apex-shop .crate .crate3d { animation: apx-crate-turn 7s ease-in-out infinite; }
#ui .apex-shop .crate.epic .apx-crate-art, #ui .apex-shop .crate.epic .crate3d { animation-delay: -1s; }
#ui .apex-shop .crate.legendary .apx-crate-art, #ui .apex-shop .crate.legendary .crate3d { animation-delay: -2.2s; }
#ui .apex-shop .crate.secret .apx-crate-art, #ui .apex-shop .crate.secret .crate3d { animation-delay: -4.6s; }
#ui .apex-shop .crate.weekly .apx-crate-art, #ui .apex-shop .crate.weekly .crate3d { animation-delay: -3.4s; }
#ui .apex-shop .crate:hover .crate3d { animation: apx-crate-spin 2.4s linear infinite; }
#ui .apex-shop .crate:hover .lid { transform: translate3d(0, -61px, 0) rotateX(18deg); }
#ui .apex-shop .crate .lid { transition: transform 0.35s cubic-bezier(0.3, 1.4, 0.5, 1); }
@keyframes apx-crate-float { 0%, 100% { translate: 0 0; } 50% { translate: 0 -9px; } }
@keyframes apx-crate-turn { 0%, 100% { transform: rotateX(-20deg) rotateY(-40deg); } 50% { transform: rotateX(-20deg) rotateY(-12deg); } }
@keyframes apx-crate-spin { from { transform: rotateX(-20deg) rotateY(-28deg); } to { transform: rotateX(-20deg) rotateY(332deg); } }

/* a crate opened (showScene): the pit lane of the Monaco GP */
#ui .apex-crate-scene {
  position: absolute; inset: 0; z-index: 100; overflow: hidden; pointer-events: auto;
  font-family: var(--apx-font, sans-serif); color: var(--apx-fg, #f3f5f8); transition: opacity 0.4s;
  background: radial-gradient(ellipse 80% 70% at 50% 60%, transparent 40%, rgba(0, 0, 0, 0.55)), url(images/crate_stands.jpg) center 60% / cover no-repeat, #1d2230;
  animation: apx-shop-in 0.35s ease-out;
}
#ui .apex-crate-scene.gone { opacity: 0; }
#ui .apex-crate-scene .bar {
  position: absolute; z-index: 6; top: 16px; left: calc(16px + var(--safe-area-horizontal, 0px)); right: calc(16px + var(--safe-area-horizontal, 0px));
  display: flex; align-items: center; gap: 18px;
}
#ui .apex-crate-scene .bar .tools {
  display: flex; padding: 10px; border-radius: var(--apx-r-lg, 14px); background-color: var(--apx-glass, rgba(10, 12, 17, 0.72));
  backdrop-filter: var(--apx-blur); box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09));
}
#ui .apex-crate-scene .bar .tools .button { margin: 0; font-size: 18px; padding: 8px 14px; }
#ui .apex-crate-scene .bar .tools .button > img.button-icon { width: 20px; height: 20px; }
#ui .apex-crate-scene .bar .title {
  padding: 8px 16px; border-radius: 12px; font-size: 24px; font-weight: 800; letter-spacing: 0.04em;
  background-color: rgba(10, 12, 17, 0.55); text-shadow: 0 2px 10px rgba(0, 0, 0, 0.7);
}
#ui .apex-crate-scene .bar .wallet {
  margin-left: auto; padding: 10px 18px; border-radius: 999px; white-space: pre; font-size: 17px; font-weight: 800; color: #f7c21a;
  background-color: var(--apx-glass, rgba(10, 12, 17, 0.72)); box-shadow: inset 0 0 0 1px rgba(247, 194, 26, 0.45); font-variant-numeric: tabular-nums;
}
/* the stands going dark: a little for a legendary, a lot for a mythic */
#ui .apex-crate-scene .shade {
  position: absolute; inset: 0; z-index: 1; pointer-events: none; opacity: 0; transition: opacity 0.7s;
  background: radial-gradient(ellipse 70% 60% at 50% 62%, rgba(10, 8, 20, 0.35), rgba(0, 0, 0, 0.8));
}
#ui .apex-crate-scene.dim .shade { opacity: 0.6; }
#ui .apex-crate-scene.dim.deep .shade { opacity: 1; background: radial-gradient(ellipse 60% 55% at 50% 62%, rgba(50, 0, 0, 0.6), rgba(0, 0, 0, 0.95)); }
/* the crate, on the pit lane */
#ui .apex-crate-scene .stage { position: absolute; z-index: 2; left: 50%; bottom: 20%; translate: -50% 0; }
#ui .apex-crate-scene .stage::before {
  content: ''; position: absolute; left: 50%; bottom: -26px; width: 380px; height: 50px; translate: -50% 0; border-radius: 50%;
  background: radial-gradient(ellipse, rgba(0, 0, 0, 0.55), transparent 70%);
}
#ui .apex-crate-scene .stage::before { transition: opacity 0.6s; }
#ui .apex-crate-scene .stage:has(.spent)::before { opacity: 0; }
#ui .apex-crate-scene .stage .apx-crate-art { scale: 1.7; transform-origin: bottom; cursor: default; }
#ui .apex-crate-scene .stage .apx-crate-art.arrive { animation: apx-crate-arrive 0.8s cubic-bezier(0.3, 1.25, 0.5, 1) backwards; }
#ui .apex-crate-scene .stage .apx-crate-art.waiting { cursor: pointer; animation: apx-crate-wait 2.2s ease-in-out infinite; }
#ui .apex-crate-scene .stage .apx-crate-art.waiting:hover { filter: brightness(1.15) drop-shadow(0 0 18px var(--c)); }
#ui .apex-crate-scene .stage .apx-crate-art.waiting .lid { animation: apx-lid-peek 2.2s ease-in-out infinite; }
#ui .apex-crate-scene .stage .crate3d { transform: rotateX(-22deg) rotateY(-24deg); transition: transform 0.6s; }
#ui .apex-crate-scene .stage .apx-crate-art.opened .crate3d { transform: rotateX(-34deg) rotateY(-14deg); }
#ui .apex-crate-scene .stage .apx-crate-art.shake { animation: apx-crate-shake 0.09s linear infinite; filter: brightness(1.2) drop-shadow(0 0 22px var(--c)); }
#ui .apex-crate-scene .stage .apx-crate-art.opened .lid { animation: apx-lid-off 1.1s cubic-bezier(0.2, 0.7, 0.4, 1) forwards; }
#ui .apex-crate-scene .stage .apx-crate-art.opened .light { animation: apx-light 1.6s ease-out forwards; }
#ui .apex-crate-scene .stage .apx-crate-art.spent { transition: opacity 0.6s, translate 0.6s; opacity: 0; translate: 0 40px; }
@keyframes apx-crate-arrive { 0% { translate: 0 -110vh; rotate: -12deg; } 70% { translate: 0 0; rotate: 2deg; } 85% { translate: 0 -16px; } 100% { translate: 0 0; rotate: 0deg; } }
@keyframes apx-crate-wait { 0%, 70%, 100% { rotate: 0deg; } 76% { rotate: -4deg; } 82% { rotate: 4deg; } 88% { rotate: -2deg; } 94% { rotate: 1deg; } }
@keyframes apx-lid-peek { 0%, 70%, 100% { transform: translate3d(0, -61px, 0); } 80% { transform: translate3d(0, -61px, 0) rotateX(14deg); } }
@keyframes apx-crate-shake { 25% { translate: -3px 1px; rotate: -2deg; } 75% { translate: 3px -1px; rotate: 2deg; } }
@keyframes apx-lid-off {
  0% { transform: translate3d(0, -61px, 0); }
  35% { transform: translate3d(0, -61px, 0) rotateX(115deg); }
  100% { transform: translate3d(40px, -260px, -140px) rotateX(200deg) rotateZ(25deg); }
}
/* the lid fades on its faces: an opacity on the lid itself would flatten it */
#ui .apex-crate-scene .stage .apx-crate-art.opened .lid .f { animation: apx-lid-fade 1.1s ease-in forwards; }
@keyframes apx-lid-fade { 0%, 55% { opacity: 1; } 100% { opacity: 0; } }
@keyframes apx-light { 0% { opacity: 0; scale: 1 0.1; } 25% { opacity: 1; scale: 1 1; } 100% { opacity: 0.35; scale: 1 1; } }
/* the flash of a legendary or a mythic, from the card, out to the walls */
#ui .apex-crate-scene .shock { position: absolute; inset: 0; z-index: 5; opacity: 0; pointer-events: none; }
#ui .apex-crate-scene.flash .shock {
  background: radial-gradient(circle at var(--x, 50%) var(--y, 60%), color-mix(in srgb, var(--flash) 55%, #fff) 0, color-mix(in srgb, var(--flash) 35%, transparent) 12%, transparent 45%);
  animation: apx-flash 1s ease-out forwards;
}
#ui .apex-crate-scene.flash .shock::after {
  content: ''; position: absolute; left: var(--x, 50%); top: var(--y, 60%); width: 40px; height: 40px; margin: -20px 0 0 -20px; border-radius: 50%;
  box-shadow: 0 0 0 6px var(--flash), 0 0 40px 10px var(--flash); animation: apx-shockwave 0.9s cubic-bezier(0.1, 0.6, 0.3, 1) forwards;
}
@keyframes apx-flash { 0% { opacity: 0; } 12% { opacity: 1; } 100% { opacity: 0; } }
@keyframes apx-shockwave { from { transform: scale(0.5); opacity: 1; } to { transform: scale(40); opacity: 0; } }
/* the cards, side by side on the lane, each with its Équiper button under it */
#ui .apex-crate-scene .cards {
  --w: min(210px, calc((100vw - 160px) / var(--count, 1) - 28px), calc((100vh - 300px) * 0.68));
  position: absolute; z-index: 3; left: 0; right: 0; bottom: calc(14% + 64px); display: flex; justify-content: center; align-items: flex-end; gap: 28px;
  perspective: 1400px; pointer-events: none;
}
#ui .apex-crate-scene .slot { position: relative; }
#ui .apex-crate-scene .card {
  position: relative; width: var(--w); aspect-ratio: 17 / 25; pointer-events: auto; cursor: pointer; opacity: 0;
  transform: rotate(calc(var(--tilt) * 0.25)); transition: translate 0.2s;
}
#ui .apex-crate-scene .card.out { opacity: 1; animation: apx-card-out 0.7s cubic-bezier(0.25, 0.8, 0.35, 1) backwards; }
@keyframes apx-card-out {
  0% { opacity: 0; transform: translate(var(--fx), var(--fy)) scale(0.15) rotate(-40deg); }
  12% { opacity: 1; }
  55% { transform: translate(calc(var(--fx) * 0.35), calc(var(--fy) * 0.35 - 140px)) scale(0.85) rotate(12deg); }
  100% { transform: rotate(calc(var(--tilt) * 0.25)); }
}
#ui .apex-crate-scene .card:not(.flipped):not(.charge):hover { translate: 0 -10px; }
#ui .apex-crate-scene .card.flipped { cursor: default; }
#ui .apex-crate-scene .card::after {
  content: ''; position: absolute; left: 10%; right: 10%; bottom: -18px; height: 14px; border-radius: 50%;
  background: radial-gradient(ellipse, rgba(0, 0, 0, 0.55), transparent 70%);
}
#ui .apex-crate-scene .card .inner { position: absolute; inset: 0; z-index: 1; transform-style: preserve-3d; transition: transform 0.5s cubic-bezier(0.3, 1.3, 0.5, 1); }
#ui .apex-crate-scene .card.flipped .inner { transform: rotateY(180deg); }
#ui .apex-crate-scene .card.flipped.veryRare .inner { transition-duration: 0.6s; }
#ui .apex-crate-scene .card.flipped.epic .inner { transition-duration: 0.75s; }
#ui .apex-crate-scene .card.flipped.legendary .inner { transition-duration: 1s; }
#ui .apex-crate-scene .card.flipped.mythic .inner { transition-duration: 1.2s; animation: apx-mythic-land 0.8s ease-out 0.4s; }
@keyframes apx-mythic-land { 0% { scale: 1.15; } 40% { scale: 0.96; } }
#ui .apex-crate-scene .card .face {
  position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; padding: 10px 10px 14px;
  border-radius: 14px; text-align: center; backface-visibility: hidden; -webkit-backface-visibility: hidden; box-sizing: border-box;
}
/* face down: the GoofyTrack back, all alike */
#ui .apex-crate-scene .card .back {
  background: repeating-linear-gradient(135deg, rgba(255, 255, 255, 0.04) 0 10px, transparent 10px 20px), linear-gradient(160deg, #1b2030, #0b0d14);
  box-shadow: inset 0 0 0 2px rgba(247, 194, 26, 0.75), 0 0 22px 2px rgba(247, 194, 26, 0.25), 0 14px 30px rgba(0, 0, 0, 0.5);
  transition: box-shadow 0.4s, filter 0.4s;
}
#ui .apex-crate-scene .card .back .logo { width: 82%; height: auto; filter: brightness(0) invert(1) drop-shadow(0 2px 6px rgba(0, 0, 0, 0.6)); }
#ui .apex-crate-scene .card .back .mark { font-size: 22px; font-weight: 900; color: #f7c21a; opacity: 0.8; }
#ui .apex-crate-scene .card .front {
  transform: rotateY(180deg); justify-content: flex-start; overflow: hidden;
  background: linear-gradient(to bottom, color-mix(in srgb, var(--rarity) 38%, #0a0c11), #0a0c11 78%);
  box-shadow: inset 0 0 0 2px var(--rarity), 0 0 30px 5px color-mix(in srgb, var(--rarity) 60%, transparent);
}
#ui .apex-crate-scene .card .front .pic { width: 100%; margin: -4px 0 2px; }
#ui .apex-crate-scene .card.dup .front { filter: saturate(0.75); }
#ui .apex-crate-scene .card .tier { font-size: 12px; font-weight: 900; letter-spacing: 0.12em; text-transform: uppercase; color: var(--rarity); }
#ui .apex-crate-scene .card .name { font-size: 17px; font-weight: 800; line-height: 1.15; }
#ui .apex-crate-scene .card .kind { font-size: 12px; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.7)); }
#ui .apex-crate-scene .card .tag { margin-top: auto; font-size: 12px; font-weight: 800; color: #9cfff0; }
#ui .apex-crate-scene .card.new .tag { color: #f7c21a; }
/* the build-up: the card glows in its colour and trembles, brighter and harder for the rarer */
#ui .apex-crate-scene .card.charge .back { box-shadow: inset 0 0 0 2px var(--rarity), 0 0 26px 4px color-mix(in srgb, var(--rarity) 55%, transparent); }
#ui .apex-crate-scene .card.veryRare.charge .inner { animation: apx-tremble 0.2s linear infinite; }
#ui .apex-crate-scene .card.veryRare.charge .back { box-shadow: inset 0 0 0 2px var(--rarity), 0 0 34px 6px color-mix(in srgb, var(--rarity) 60%, transparent); }
#ui .apex-crate-scene .card.epic.charge .inner { animation: apx-tremble 0.12s linear infinite; }
#ui .apex-crate-scene .card.epic.charge .back { box-shadow: inset 0 0 0 3px var(--rarity), 0 0 46px 10px color-mix(in srgb, var(--rarity) 65%, transparent); filter: brightness(1.15); }
#ui .apex-crate-scene .card.legendary.charge .inner { animation: apx-tremble-hard 0.09s linear infinite; }
#ui .apex-crate-scene .card.legendary.charge .back { box-shadow: inset 0 0 0 3px var(--rarity), 0 0 64px 18px color-mix(in srgb, var(--rarity) 75%, transparent); filter: brightness(1.3); }
#ui .apex-crate-scene .card.mythic.charge .inner { animation: apx-tremble-hard 0.07s linear infinite, apx-rise 2.2s ease-in forwards; }
#ui .apex-crate-scene .card.mythic.charge .back { box-shadow: inset 0 0 0 3px var(--rarity), 0 0 90px 28px color-mix(in srgb, var(--rarity) 85%, transparent); filter: brightness(1.45); }
#ui .apex-crate-scene .slot:has(.card.charge), #ui .apex-crate-scene .slot:has(.card.flipped.legendary), #ui .apex-crate-scene .slot:has(.card.flipped.mythic) { z-index: 5; }
@keyframes apx-tremble { 25% { transform: translate(-2px, 1px) rotate(-1deg); } 75% { transform: translate(2px, -1px) rotate(1deg); } }
@keyframes apx-tremble-hard { 25% { transform: translate(-4px, 2px) rotate(-2deg); } 75% { transform: translate(4px, -2px) rotate(2deg); } }
@keyframes apx-rise { to { translate: 0 -30px; scale: 1.08; } }
/* the show, once turned */
#ui .apex-crate-scene .card .fx { position: absolute; inset: 0; z-index: 0; pointer-events: none; }
#ui .apex-crate-scene .card.flipped.rare .fx::before, #ui .apex-crate-scene .card.flipped.veryRare .fx::before,
#ui .apex-crate-scene .card.flipped.epic .fx::before, #ui .apex-crate-scene .card.flipped.epic .fx::after {
  content: ''; position: absolute; inset: 0; border-radius: 16px; box-shadow: 0 0 0 4px var(--rarity), 0 0 30px var(--rarity);
  animation: apx-ring 0.8s ease-out 0.25s backwards forwards;
}
#ui .apex-crate-scene .card.flipped.rare .fx::before { box-shadow: 0 0 24px var(--rarity); }
#ui .apex-crate-scene .card.flipped.epic .fx::after { animation-delay: 0.45s; }
@keyframes apx-ring { from { opacity: 1; transform: scale(1); } to { opacity: 0; transform: scale(1.6); } }
#ui .apex-crate-scene .card.flipped.legendary .fx::before, #ui .apex-crate-scene .card.flipped.mythic .fx::before {
  content: ''; position: absolute; left: 50%; top: 50%; width: 260%; aspect-ratio: 1; translate: -50% -50%; border-radius: 50%;
  background: repeating-conic-gradient(from 0deg, color-mix(in srgb, var(--rarity) 55%, transparent) 0 6deg, transparent 6deg 22deg);
  mask-image: radial-gradient(circle, #000 18%, transparent 68%); -webkit-mask-image: radial-gradient(circle, #000 18%, transparent 68%);
  animation: apx-rays-in 0.8s ease-out 0.3s backwards, apx-rays 9s linear infinite;
}
#ui .apex-crate-scene .card.flipped.mythic .fx::before { animation: apx-rays-in 0.8s ease-out 0.3s backwards, apx-rays 5s linear infinite; }
@keyframes apx-rays-in { from { opacity: 0; scale: 0.3; } }
@keyframes apx-rays { to { rotate: 360deg; } }
#ui .apex-crate-scene .card.flipped.legendary .front::after, #ui .apex-crate-scene .card.flipped.mythic .front::after {
  content: ''; position: absolute; inset: -20% -60%; background: linear-gradient(105deg, transparent 40%, rgba(255, 255, 255, 0.55) 50%, transparent 60%);
  animation: apx-shine 2.6s ease-in-out 0.6s infinite;
}
@keyframes apx-shine { 0% { translate: -60% 0; } 45%, 100% { translate: 60% 0; } }
#ui .apex-crate-scene .card.flipped.legendary .front, #ui .apex-crate-scene .card.flipped.mythic .front { animation: apx-card-burst 1.8s ease-in-out 0.9s infinite; }
@keyframes apx-card-burst { 50% { box-shadow: inset 0 0 0 2px var(--rarity), 0 0 70px 18px color-mix(in srgb, var(--rarity) 75%, transparent); } }
/* Équiper, under a card turned over */
#ui .apex-crate-scene .slot > .equip {
  position: absolute; left: 50%; top: calc(100% + 16px); translate: -50% 6px; opacity: 0; pointer-events: none; white-space: nowrap;
  padding: 8px 18px; border: none; border-radius: 999px; cursor: pointer; font: inherit; font-size: 14px; font-weight: 800; color: #1a1300;
  background: linear-gradient(180deg, #ffe27a, #f7c21a); box-shadow: 0 6px 18px rgba(0, 0, 0, 0.45); transition: opacity 0.3s, translate 0.3s, filter 0.15s;
}
#ui .apex-crate-scene .slot.shown > .equip { opacity: 1; translate: -50% 0; pointer-events: auto; }
#ui .apex-crate-scene .slot > .equip:hover { filter: brightness(1.1); }
#ui .apex-crate-scene .slot > .equip.worn { color: #fff; background: #1f9d55; }
/* Quitter: the cards fly away, one after the other */
#ui .apex-crate-scene.leaving .slot { animation: apx-card-away 0.7s cubic-bezier(0.5, 0, 0.75, 0) calc(var(--n) * 0.1s) forwards; }
@keyframes apx-card-away { to { translate: calc((var(--n) - 1) * 30vw) -115vh; rotate: calc((var(--n) - 1) * 25deg + 10deg); opacity: 0.6; } }
#ui .apex-crate-scene > .hint {
  position: absolute; z-index: 4; left: 0; right: 0; bottom: calc(4% + 64px); text-align: center; font-size: 17px; font-weight: 800;
  color: #fff; text-shadow: 0 2px 8px rgba(0, 0, 0, 0.9); animation: apx-hint 1.6s ease-in-out infinite; pointer-events: none;
}
@keyframes apx-hint { 50% { opacity: 0.5; } }
#ui .apex-crate-scene .actions { position: absolute; z-index: 4; left: 0; right: 0; bottom: 4%; display: flex; justify-content: center; gap: 14px; }
#ui .apex-crate-scene button.buy {
  padding: 12px 22px; border: none; border-radius: 999px; cursor: pointer; font: inherit; font-size: 16px; font-weight: 800; color: #fff;
  background-color: var(--apx-accent, #e00a14); box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45);
}
#ui .apex-crate-scene button.buy.ghost { background-color: var(--apx-glass-strong, rgba(10, 12, 17, 0.92)); box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.2)), 0 8px 24px rgba(0, 0, 0, 0.45); }
#ui .apex-crate-scene button.buy:disabled { opacity: 0.5; cursor: default; }
@media (prefers-reduced-motion: reduce) {
  #ui .apex-crate-scene *, #ui .apex-crate-scene *::before, #ui .apex-crate-scene *::after, #ui .apex-shop .coin, #ui .apex-shop .apx-crate-art { animation-duration: 0.01s !important; animation-iteration-count: 1 !important; }
}
`;

  window.addEventListener('DOMContentLoaded', () => {
    document.head.appendChild(document.createElement('style')).textContent = STYLE;
    new MutationObserver(addHome).observe(document.getElementById('ui'), { childList: true, subtree: true });
  });
  // the balance from the server (apex-account.js): the home screen, the shop, the gains
  window.addEventListener('apex-economy', event => {
    // the parts not owned (any more) come off the cars, from the home screen (not in the middle of a race)
    if (onHome() && scene == null) window.ApexGarage?.stripAll?.();
    updateButton();
    if (overlay != null && !opening) render();
    announce(event.detail?.news);
    checkCrates(event.detail?.eco);
  });
  // the regular crate comes back an hour after (server's dailyNext): seen here without asking the server again; the
  // shop's countdown kept up to date
  setInterval(() => {
    const e = eco();
    if (e == null) return;
    if (!e.daily && e.dailyNext != null && Date.now() >= e.dailyNext) {
      e.daily = true;
      updateButton();
      checkCrates(e);
      if (overlay != null && !opening) render();
    } else if (!e.daily) {
      const b = overlay?.querySelector('.crate.daily button.buy');
      if (b != null) b.textContent = tr(`Revient dans ${untilTomorrow()}`, `Back in ${untilTomorrow()}`);
    }
  }, 20000);
  window.ApexEconomy = { open, close, announce, finished };
})();
