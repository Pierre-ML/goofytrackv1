// GoofyTrack account: the game's save (profiles, records and their ghosts, custom tracks, settings) follows
// the player from PC to PC, kept by the GoofyTrack server (server/accounts.js).
//
// The save is encrypted here, with a key derived from the password: the server only keeps an opaque blob,
// and never sees the password, the PolyTrack tokens or anything else of the save. The other half of the
// derived key logs in. The key stays the first password's: a new password, or a recovery code made in the
// account's Security, keeps it wrapped (wrapKey), so a forgotten password is replaced with the code.
//
// The save is a set of entries, one per profile (by token), record (by player, mode and track), custom
// track (by name) and setting, each with the time it last changed; a deleted one stays as a null entry
// so that the deletion reaches the other PCs. Two saves merge entry by entry: the best time of a record,
// the latest of anything else. The game's storage is watched (Storage.prototype.setItem) to know when
// and what changes, and the merge goes both ways:
//   - while the game starts: patch_bundle.js has the game wait for ready() (8 s at most, the server may be
//     asleep) after reading its storage format and before reading the save, which gets the account's;
//   - a few seconds after anything synced changes: the save is sent, merged first with the account's.
// The PolyTrack profiles live in 3 slots per PC: a profile of the account takes a free slot, and its
// records the slot of their profile.
//
// The profile picked in the game shows as a badge at the top left of the home screen: its car as the game
// draws it in the leaderboards (redrawn when it changes in the garage), its flag and name, the account's
// state. A click opens the profile card: a few stats from the save and the GoofyTrack server, the account.
//
// build.js puts the server address in window.GOOFY_SERVER and the mod's tracks in window.GOOFY_MOD_TRACKS,
// in front of this script. Display only besides the save, not part of the build fingerprint: the styles live here.
(() => {
  'use strict';

  const SERVER = String(window.GOOFY_SERVER || 'https://goofytrack.onrender.com/');
  const MOD_TRACKS = Array.isArray(window.GOOFY_MOD_TRACKS) ? window.GOOFY_MOD_TRACKS : [];   // [{ id, name }]
  // the official tracks: the game's own (build.js reads them from the game) and the mod's circuits
  const OFFICIAL_TRACKS = [...(Array.isArray(window.GOOFY_GAME_TRACKS) ? window.GOOFY_GAME_TRACKS : []), ...MOD_TRACKS.map(t => t.id)];
  const ACCOUNT_KEY = 'goofytrack.account';
  const THUMB_KEY = 'goofytrack.profile.thumbnail';   // { style, url } the badge's last car, shown at once on the next start
  const META_KEY = 'goofytrack.account.times';        // entry id -> time it last changed on this PC (negative: deleted), logged in or not
  const GAME = 'polytrack_v5_prod_';
  const PROFILES = 3;                                  // the game's slots
  const SETTINGS = [GAME + 'settings', GAME + 'key_bindings', GAME + 'is_music_enabled', GAME + 'unlocked_car_styles',
    'goofytrack_ambiance', 'goofytrack.minimapHidden', 'goofytrack.raceSettings', 'goofytrack.liveries', 'goofytrack.badges', 'goofytrack.badgesSeen', 'goofytrack.bestPlace', 'goofytrack.frame', 'goofytrack.profile', 'goofytrack.tournaments.credited', 'goofytrack.tournaments.entered'];   // not the keyboard layout: one per PC
  // the profile played, the same on every PC of the account: its token hash, set when the game's profile changes
  // (the game's user_slot is a slot of this PC); with none yet, the profile that drove the most (apply)
  const PICK_KEY = 'goofytrack.profile';
  const STATS_PREFIX = 'goofytrack.stats.';           // + this PC's id: what it counted (synced: one entry per PC, summed)
  const PC_KEY = 'goofytrack.pc';                     // this PC's id (not synced)
  const KDF_ROUNDS = 310000;
  // the game waits this long for the account's save as it starts: the free server sleeps and takes far longer to
  // wake, so past this the game starts on this PC's save, and a save that comes later offers to reload
  const BOOT_WAIT = 3000;
  const PUSH_DELAY = 4000;

  const french = () => String(window.apexLanguage || navigator.language || '').toLowerCase().startsWith('fr');
  const tr = (fr, en) => (french() ? fr : en);

  // ---------------------------------------------------------------- storage, watched
  const storage = window.localStorage;
  const rawSet = Storage.prototype.setItem, rawRemove = Storage.prototype.removeItem;
  let applying = false;          // our own writes: not changes made on this PC
  let reloading = false;         // the save was just written: the game must not put back what it has in memory
  const get = key => { try { return storage.getItem(key); } catch (e) { return null; } };
  const set = (key, value) => { applying = true; try { rawSet.call(storage, key, value); } finally { applying = false; } watched(key); };
  const remove = key => { applying = true; try { rawRemove.call(storage, key); } finally { applying = false; } watched(key); };
  // the profile badge follows the profile picked, its name, flag and car (garage)
  const watched = key => { if (String(key).startsWith(GAME + 'user')) scheduleBadge(); };
  const readJson = key => { try { return JSON.parse(get(key)); } catch (e) { return null; } };

  let account = readJson(ACCOUNT_KEY);    // { name, session, key } of the account logged in
  if (account == null || typeof account !== 'object' || !account.session || !account.key) account = null;
  let times = readJson(META_KEY) || {};
  const saveTimes = () => { try { rawSet.call(storage, META_KEY, JSON.stringify(times)); } catch (e) { /* storage full */ } };
  const saveAccount = () => { try { if (account) rawSet.call(storage, ACCOUNT_KEY, JSON.stringify(account)); else rawRemove.call(storage, ACCOUNT_KEY); } catch (e) { /* storage unavailable */ } };

  // game key (+ its value) -> entry id, or null when the key is not synced
  function idOf(key, value) {
    if (SETTINGS.includes(key) || key.startsWith(STATS_PREFIX)) return 's:' + key;
    if (!key.startsWith(GAME)) return null;
    const rest = key.slice(GAME.length);
    if (rest.startsWith('track_')) return 't:' + rest.slice(6);
    let m = /^user_(\d)$/.exec(rest);
    if (m) { const p = parse(value); return p && typeof p.token === 'string' ? 'p:' + p.token : null; }
    m = /^record_\d+_(default|undeterministic)_([0-9a-f]{64})$/.exec(rest);
    if (m) { const r = parse(value); return r && typeof r.tokenHash === 'string' ? `r:${r.tokenHash}:${m[1]}:${m[2]}` : null; }
    return null;
  }
  function parse(text) { try { return JSON.parse(text); } catch (e) { return null; } }

  function touched(key, oldValue, newValue) {
    const now = Date.now();
    const oldId = oldValue == null ? null : idOf(key, oldValue), newId = newValue == null ? null : idOf(key, newValue);
    if (oldId == null && newId == null) return;
    if (oldId != null && oldId !== newId) times[oldId] = -now;   // negative: deleted at that time
    if (newId != null) times[newId] = now;
    saveTimes();
    schedulePush();
  }
  const frozen = (key, value) => reloading && idOf(String(key), value ?? storage.getItem(key)) != null;
  Storage.prototype.setItem = function (key, value) {
    if (this !== storage || applying) return rawSet.call(this, key, value);
    if (frozen(key, String(value))) return;
    const old = this.getItem(key);
    rawSet.call(this, key, value);
    if (old !== String(value)) { touched(String(key), old, String(value)); watched(key); if (key === GAME + 'user_slot') pickProfile(value); }
  };
  function pickProfile(slot) {
    const token = parse(get(GAME + 'user_' + slot))?.token;
    if (typeof token === 'string') sha256(token).then(hash => { if (get(PICK_KEY) !== hash) storage.setItem(PICK_KEY, hash); });   // watched: synced
  }
  Storage.prototype.removeItem = function (key) {
    if (this !== storage || applying) return rawRemove.call(this, key);
    if (frozen(key, null)) return;
    const old = this.getItem(key);
    rawRemove.call(this, key);
    if (old != null) { touched(String(key), old, null); watched(key); }
  };
  // a window that refuses to reload (the Electron app of 2.24 and older) must not leave the storage
  // frozen: the changes made since would be lost (the name, the records…)
  const reload = () => {
    reloading = true;
    location.reload();
    setTimeout(() => { reloading = false; scheduleBadge(); }, 5000);
  };

  // ---------------------------------------------------------------- the save
  // entries: id -> { v: value or null (deleted), t: time }
  async function localSave() {
    const entries = {};
    for (const [id, t] of Object.entries(times)) if (t < 0) entries[id] = { v: null, t: -t };
    for (const key of Object.keys(storage)) {
      const value = get(key), id = idOf(key, value);
      if (id == null) continue;
      let t = times[id] > 0 ? times[id] : 0;
      if (id.startsWith('t:')) t = Math.max(t, Number(parse(value)?.saveTime) || 0);
      entries[id] = { v: value, t };
    }
    return entries;
  }

  const framesOf = entry => Number(parse(entry.v)?.frames) || Infinity;
  // the account's save first: it wins a tie (a setting this PC never changed, say)
  function merge(cloud, local) {
    const out = { ...cloud };
    for (const [id, l] of Object.entries(local)) {
      const c = out[id];
      if (c == null) out[id] = l;
      else if (id.startsWith('r:') && c.v != null && l.v != null) {
        // the best time; the same time sent again to a leaderboard (a new upload id) keeps its latest copy
        const lf = framesOf(l), cf = framesOf(c);
        if (lf < cf || (lf === cf && l.t > c.t && l.v !== c.v)) out[id] = { v: l.v, t: Math.max(l.t, c.t) };
      }
      else if (l.t > c.t) out[id] = l;
    }
    return out;
  }

  const hex = buffer => Array.from(new Uint8Array(buffer), b => b.toString(16).padStart(2, '0')).join('');
  const sha256 = async text => hex(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(text)));   // = the game's tokenHash

  // writes the save into the game's storage -> what changed: { records, other }
  async function apply(entries) {
    const changed = { records: 0, other: 0 };
    const write = (key, value, kind) => {
      if (get(key) === value) return;
      if (value == null) remove(key); else set(key, value);
      changed[kind]++;
    };
    // profiles: in the slot they have here, or a free one
    const slotOf = new Map();
    for (let slot = 0; slot < PROFILES; slot++) {
      const token = parse(get(GAME + 'user_' + slot))?.token;
      if (typeof token === 'string') slotOf.set(token, slot);
    }
    const profiles = Object.entries(entries).filter(([id]) => id.startsWith('p:'));
    for (const [id, e] of profiles) {          // deletions first: they free slots
      const token = id.slice(2);
      if (e.v == null && slotOf.has(token)) { write(GAME + 'user_' + slotOf.get(token), null, 'other'); slotOf.delete(token); }
    }
    for (const [id, e] of profiles) {
      const token = id.slice(2);
      if (e.v == null) continue;
      let slot = slotOf.get(token);
      if (slot == null) {
        const used = new Set(slotOf.values());
        slot = [0, 1, 2].find(s => !used.has(s) && get(GAME + 'user_' + s) == null);
        if (slot == null) continue;        // no room here: it stays in the account
        slotOf.set(token, slot);
      }
      write(GAME + 'user_' + slot, e.v, 'other');
    }
    const slotOfHash = new Map();
    for (const [token, slot] of slotOf) slotOfHash.set(await sha256(token), slot);
    // the account's profile (PICK_KEY), else the one that drove the most on all PCs, else one there is
    const driven = new Map();
    for (const [id, e] of Object.entries(entries)) {
      if (!id.startsWith('s:' + STATS_PREFIX)) continue;
      for (const [hash, t] of Object.entries(parse(e.v) || {})) driven.set(hash, (driven.get(hash) || 0) + (Number(t?.metres) || 0));
    }
    const mostDriven = [...slotOfHash.keys()].sort((a, b) => (driven.get(b) || 0) - (driven.get(a) || 0))[0];
    const want = slotOfHash.get(entries['s:' + PICK_KEY]?.v) ?? (driven.get(mostDriven) > 0 ? slotOfHash.get(mostDriven) : undefined);
    const selected = Number(get(GAME + 'user_slot'));
    if (want != null && want !== selected) write(GAME + 'user_slot', String(want), 'other');
    else if (slotOf.size && ![...slotOf.values()].includes(selected)) write(GAME + 'user_slot', String(Math.min(...slotOf.values())), 'other');

    for (const [id, e] of Object.entries(entries)) {
      if (id.startsWith('r:')) {
        const [, hash, mode, track] = id.split(':');
        const slot = slotOfHash.get(hash);
        if (slot != null) write(`${GAME}record_${slot}_${mode}_${track}`, e.v, 'records');
      } else if (id.startsWith('t:')) write(GAME + 'track_' + id.slice(2), e.v, 'other');
      else if (id.startsWith('s:')) write(id.slice(2), e.v, 'other');
    }
    return changed;
  }

  // ---------------------------------------------------------------- encryption
  const toBase64 = bytes => {
    let s = '';
    for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000));
    return btoa(s);
  };
  const fromBase64 = text => Uint8Array.from(atob(text), c => c.charCodeAt(0));
  const pipe = async (bytes, stream) => new Uint8Array(await new Response(new Blob([bytes]).stream().pipeThrough(stream)).arrayBuffer());

  // password -> { key: AES key (base64), auth: what logs in (hex) }
  async function deriveKeys(name, password) {
    const material = await crypto.subtle.importKey('raw', new TextEncoder().encode(password), 'PBKDF2', false, ['deriveBits']);
    const bits = new Uint8Array(await crypto.subtle.deriveBits({ name: 'PBKDF2', hash: 'SHA-256', iterations: KDF_ROUNDS,
      salt: new TextEncoder().encode('goofytrack-account:' + name.normalize('NFC').toLowerCase()) }, material, 512));
    return { key: toBase64(bits.subarray(0, 32)), auth: hex(bits.subarray(32)) };
  }
  const aesKey = base64 => crypto.subtle.importKey('raw', fromBase64(base64), 'AES-GCM', false, ['encrypt', 'decrypt']);

  async function encrypt(entries, key) {
    const iv = crypto.getRandomValues(new Uint8Array(12));
    const packed = await pipe(new TextEncoder().encode(JSON.stringify({ format: 1, entries })), new CompressionStream('gzip'));
    const sealed = new Uint8Array(await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, await aesKey(key), packed));
    const out = new Uint8Array(12 + sealed.length);
    out.set(iv);
    out.set(sealed, 12);
    return toBase64(out);
  }
  async function decrypt(blob, key) {
    if (blob == null) return {};
    const bytes = fromBase64(blob);
    let packed;
    try { packed = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: bytes.subarray(0, 12) }, await aesKey(key), bytes.subarray(12)); }
    catch (e) { throw new Error(tr('La sauvegarde du compte ne se déchiffre pas avec ce mot de passe.', 'The account\'s save does not decrypt with this password.')); }
    const save = JSON.parse(new TextDecoder().decode(await pipe(new Uint8Array(packed), new DecompressionStream('gzip'))));
    return save && save.entries && typeof save.entries === 'object' ? save.entries : {};
  }

  // The key of the save never changes (the one of the first password): a new password or a recovery code keeps
  // it "wrapped", encrypted with their own derived key (server/accounts.js). wrap: base64 of iv + sealed key.
  async function wrapKey(wrapper, key) {
    const iv = crypto.getRandomValues(new Uint8Array(12));
    const sealed = new Uint8Array(await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, await aesKey(wrapper), fromBase64(key)));
    const out = new Uint8Array(12 + sealed.length);
    out.set(iv);
    out.set(sealed, 12);
    return toBase64(out);
  }
  async function unwrapKey(wrapper, wrap) {
    const bytes = fromBase64(wrap);
    return toBase64(new Uint8Array(await crypto.subtle.decrypt({ name: 'AES-GCM', iv: bytes.subarray(0, 12) }, await aesKey(wrapper), bytes.subarray(12))));
  }
  // recovery code: 20 characters easy to copy (no 0/O, 1/I/L), in five groups, about 100 bits
  const CODE_LETTERS = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789';
  const newRecoveryCode = () => Array.from(crypto.getRandomValues(new Uint8Array(20)), b => CODE_LETTERS[b % CODE_LETTERS.length])
    .join('').replace(/(.{4})(?!$)/g, '$1-');
  const codeText = text => String(text || '').toUpperCase().replace(/[^A-Z0-9]/g, '');
  const recoveryKeys = (name, code) => deriveKeys(name, 'goofytrack-recovery:' + codeText(code));

  // ---------------------------------------------------------------- server
  class HttpError extends Error { constructor(status, message) { super(message); this.status = status; } }
  async function call(method, path, body, session) {
    const headers = {};
    if (body != null) headers['Content-Type'] = 'application/json';
    if (session) headers.Authorization = 'Bearer ' + session;
    let res;
    try { res = await fetch(SERVER + path.replace(/^\//, ''), { method, headers, body: body == null ? undefined : JSON.stringify(body) }); }
    catch (e) { throw new HttpError(0, tr('Serveur injoignable (pas d\'internet ?).', 'Server unreachable (no internet?).')); }
    const out = await res.json().catch(() => ({}));
    if (res.status === 409 && out.version != null) return { conflict: true, ...out };
    if (!res.ok) { const err = new HttpError(res.status, messageOf(res.status, out.error)); err.code = out.error; throw err; }
    return out;
  }
  function messageOf(status, error) {
    if (status === 403) return tr('Identifiant ou mot de passe incorrect.', 'Wrong account ID or password.');
    if (status === 409) return tr('Cet identifiant est déjà pris.', 'This account ID is taken.');
    if (status === 429) return tr('Trop d\'essais, réessayez dans quelques minutes.', 'Too many attempts, try again in a few minutes.');
    if (status === 401) return tr('Session expirée : reconnectez-vous.', 'Session expired: log in again.');
    if (status === 503) return tr('Le serveur démarre, réessayez dans un instant.', 'The server is starting, try again in a moment.');
    return tr('Erreur du serveur', 'Server error') + ` (${status}${error ? ', ' + error : ''})`;
  }

  // ---------------------------------------------------------------- sync
  let cloud = null;              // { version, entries } last seen on the server
  let syncing = null, pushTimer = null, lastSync = null, lastError = null, booting = false;

  function schedulePush() {
    if (account == null) return;
    clearTimeout(pushTimer);
    pushTimer = setTimeout(() => sync().catch(() => {}), PUSH_DELAY);
  }

  // account save <-> this PC: pull, merge, write here, send the merge when it adds anything
  function sync() {
    if (syncing) return syncing.catch(() => {}).then(() => sync());
    syncing = (async () => {
      const acc = account;
      try {
        for (let attempt = 0; attempt < 4; attempt++) {
          if (cloud == null || attempt > 0) {
            const got = await call('GET', '/account/save' + (cloud ? '?have=' + cloud.version : ''), null, acc.session);
            if (got.blob !== undefined || cloud == null) cloud = { version: got.version, entries: await decrypt(got.blob, acc.key) };
          }
          const merged = merge(cloud.entries, await localSave());
          const changed = await apply(merged);
          // the mod's scripts read their settings before the game starts: read them again
          if (changed.other) window.dispatchEvent(new Event('apex-account-save'));
          if (!booting && changed.other) notify(tr('Sauvegarde récupérée depuis un autre PC.', 'Save received from another PC.'), true);
          if (JSON.stringify(merged) === JSON.stringify(cloud.entries)) break;
          const put = await call('PUT', '/account/save', { version: cloud.version, blob: await encrypt(merged, acc.key) }, acc.session);
          if (put.conflict) { cloud = { version: put.version, entries: await decrypt(put.blob, acc.key) }; continue; }
          cloud = { version: put.version, entries: merged };
          break;
        }
        lastSync = Date.now();
        lastError = null;
      } catch (e) {
        lastError = e.message;
        if (e.status === 401 && account === acc) { account = null; cloud = null; saveAccount(); }
        throw e;
      } finally {
        syncing = null;
        refresh();
      }
    })();
    return syncing;
  }

  // the game waits for this before reading its save (patch_bundle.js)
  function ready() {
    if (account == null) return Promise.resolve();
    booting = true;
    const done = sync().catch(e => console.warn('GoofyTrack account:', e.message));
    return Promise.race([done, new Promise(resolve => setTimeout(resolve, BOOT_WAIT))]).finally(() => { booting = false; sendPresence(); });
  }

  // a fresh PC has a profile of its own, made by the game, with no record: it makes way for the account's
  async function dropEmptyProfiles(cloudEntries) {
    if (!Object.keys(cloudEntries).some(id => id.startsWith('p:') && cloudEntries[id].v != null)) return;
    const local = await localSave();
    for (let slot = 0; slot < PROFILES; slot++) {
      const token = parse(get(GAME + 'user_' + slot))?.token;
      if (typeof token !== 'string' || cloudEntries['p:' + token]) continue;
      const hash = await sha256(token);
      if (!Object.keys(local).some(id => id.startsWith('r:' + hash + ':'))) remove(GAME + 'user_' + slot);
    }
  }

  // shown: a new account's display name, given to the profile played before the save goes to the account
  // the name an account's keys are derived from: the one it was made with, which a renamed account keeps
  // (server/accounts.js, RENAMED_ACCOUNTS); a server older than 2.25 does not know the question: the name itself
  async function keyNameOf(name) {
    try {
      const out = await call('POST', '/account/keyname', { name });
      return typeof out.keyName === 'string' && out.keyName ? out.keyName : name;
    } catch (e) {
      if (e.status === 404) return name;
      throw e;
    }
  }
  const keyNameOfAccount = acc => acc.keyName || acc.name;
  async function logIn(name, password, create, shown = null) {
    name = name.trim();
    const keys = await deriveKeys(create ? name : await keyNameOf(name), password);
    const out = await call('POST', create ? '/account/register' : '/account/login', { name, auth: keys.auth });
    if (create && shown) renameProfile(shown);
    // the save's key: the password's own, or the one it wraps since the password changed
    await enter(out, out.wrap ? await unwrapKey(keys.key, out.wrap) : keys.key, create);
  }
  // a forgotten password replaced with the recovery code: its wrap gives the save's key, wrapped then with the new
  // password; the account's other PCs are logged out
  async function recoverAccount(name, code, password) {
    name = name.trim();
    const keyName = await keyNameOf(name);
    const rk = await recoveryKeys(keyName, code);
    const { wrap } = await call('POST', '/account/recover', { name, recoveryAuth: rk.auth });
    const key = await unwrapKey(rk.key, wrap);
    const keys = await deriveKeys(keyName, password);
    const out = await call('POST', '/account/reset', { name, recoveryAuth: rk.auth, auth: keys.auth, wrap: await wrapKey(keys.key, key) });
    await enter(out, key, false);
  }
  async function enter(out, key, create) {
    const cloudEntries = create ? {} : await decrypt(out.blob, key);   // a wrong key fails here, before anything changes
    if (!create) await dropEmptyProfiles(cloudEntries);
    account = { name: out.name, keyName: out.keyName || out.name, id: out.id, verified: out.verified, session: out.session, key, recovery: !!out.recovery };
    cloud = { version: out.version, entries: cloudEntries };
    saveAccount();
    booting = true;                // no "reload" notice: it reloads right after
    try { await sync(); } finally { booting = false; }   // this PC's save merged into the account's, and back
    reload();                      // the game reads its profiles and settings once, as it starts
  }

  async function logOut() {
    const acc = account;
    account = null;
    cloud = null;
    saveAccount();
    clearTimeout(pushTimer);
    refresh();
    try { await call('POST', '/account/logout', {}, acc.session); } catch (e) { /* the session expires with the account's others */ }
  }

  // ---------------------------------------------------------------- friends
  // Each account has a public number (#0001...), by which players add each other. While the game runs, it
  // tells the server every 30 s that the player is here, with the profile picked (name, flag, car) for
  // their friends to see, and the room they are in (apex-lobby.js): friends can join it, hosted or not.
  const PRESENCE_EVERY = 30000;
  let social = { requests: 0, online: 0 };     // from the last presence: requests waiting, friends online
  const idText = id => '#' + String(id).padStart(4, '0');

  async function sendPresence() {
    const acc = account;
    if (acc == null) return;
    const p = currentProfile();
    try {
      // with the stats of the profile card, shown to whoever opens the player's card (a track's author)
      const s = p && await profileStats(p);
      if (s && s.official > officialDone) { officialDone = s.official; checkCountedBadges(); }   // the tracks badges (2.26)
      const out = await call('POST', '/account/presence', {
        profile: p && { nickname: p.nickname, countryCode: p.countryCode, carStyle: p.carStyle, tokenHash: s.hash, tokenHashes: s.hashes,
          stats: publicStats(s), badges: pickedBadges(), bestTrack: get(BEST_KEY), frame: pickedFrame().id,
          distance: Math.round(bestCount('metres')), driving: Math.round(bestCount('seconds')), vmax: Math.floor(bestCount('vmax') * 10),
          raceWins: Math.round(bestCount('wins')), tournamentWins: Math.round(bestCount('tournaments')), tracksDone: officialDone },   // the counted badges (the server keeps the most; tenths of km/h)
        state: homeReady() ? 'menu' : 'playing',
        room: window.ApexLobby ? window.ApexLobby.currentRoom() : null,
      }, acc.session);
      if (account !== acc) return;
      const badges = Array.isArray(out.badges) ? out.badges : acc.badges;   // an older server has none
      const recovery = typeof out.recovery === 'boolean' ? out.recovery : acc.recovery;   // an older server does not say
      // the podiums on the mod's circuits (p1, p2, p3), for the bronze, silver and gold frames; an older server still has them as badges
      const placesWon = Array.isArray(out.places) ? out.places : badges.filter(b => PODIUM_BADGE.test(b)).map(b => b.split(':')[0]);
      // the garage's items it unlocked (apex-rarity.js); a server older than 2.19 does not say: the owners its
      // UNLOCKS gives by default (server/accounts.js)
      const unlocks = Array.isArray(out.unlocks) ? out.unlocks : [7777, 1].includes(out.id) ? ['mp4_7a', 'r26'] : [];
      if (acc.id !== out.id || acc.verified !== out.verified || JSON.stringify(acc.badges) !== JSON.stringify(badges) || JSON.stringify(acc.places) !== JSON.stringify(placesWon) || acc.recovery !== recovery || JSON.stringify(acc.unlocks) !== JSON.stringify(unlocks)) {
        acc.id = out.id; acc.verified = out.verified; acc.badges = badges; acc.places = placesWon; acc.recovery = recovery; acc.unlocks = unlocks; saveAccount();
      }
      // the Goofy Coins (2.27, apex-economy.js): the balance and the items owned, kept for the next start; the gains
      // since the last presence, announced; an older server says nothing (nothing is locked then)
      if (out.eco && typeof out.eco === 'object') economyChanged(acc, out.eco, Array.isArray(out.news) ? out.news : []);
      // the account renamed by the team (RENAMED_ACCOUNTS of the server): its new name, the old one kept for its keys
      if (typeof out.name === 'string' && out.name && out.name !== acc.name) {
        acc.keyName = typeof out.keyName === 'string' && out.keyName ? out.keyName : keyNameOfAccount(acc);
        acc.name = out.name;
        saveAccount();
        refresh();
      }
      if (typeof out.requests === 'number' && out.requests > social.requests && account === acc) {
        showAlert({ kind: 'friend', title: tr('Demande d\'ami', 'Friend request'),
          text: out.requests > 1 ? tr(`${out.requests} demandes en attente · F2 pour ouvrir votre profil`, `${out.requests} requests waiting · F2 opens your profile`)
            : tr('Une demande en attente · F2 pour ouvrir votre profil', 'One request waiting · F2 opens your profile'),
          action: [tr('Voir', 'Show'), openFriends] });
      }
      social = { requests: out.requests, online: out.online };
      checkGivenBadges(badges);
      // a name the team imposes on this account (NICKNAMES of the server): the profile takes it, the boards follow
      if (typeof out.nickname === 'string' && out.nickname.trim() && p && p.nickname !== out.nickname && window.GoofyGame) renameProfile(out.nickname);
    } catch (e) {
      if (e.status === 401 && account === acc) { account = null; cloud = null; saveAccount(); }
    }
    scheduleBadge();
  }
  setInterval(sendPresence, PRESENCE_EVERY);
  // what the others see of the Stats tab (renderPlayer), whole numbers (the server takes nothing else)
  const publicStats = s => {
    const out = { tracks: s.tracks, circuits: s.circuits.length, custom: s.custom, official: s.official };
    for (const k of ['metres', 'timedMetres', 'seconds', 'topKmh', 'finishes', 'races', 'wins', 'podiums', 'places', 'tournaments', 'entered', 'gps', 'gpWins', 'ends', 'endWins', 'tGps', 'tGpWins', 'tEnds', 'tEndWins']) out[k] = Math.round(s[k] || 0);
    return out;
  };

  const friendsCall = (method, body) => call(method, '/account/friends', body, account.session);

  // ---------------------------------------------------------------- players (a track's author)
  // A track's author is linked to the account of that name: on a track's page, the name opens the player's card.
  // A friend (friends list) or a player of the room (multiplayer, apex-room.js) is looked up by number.
  const players = new Map();   // 'name:' + lower-case name, or 'id:' + number -> { time, promise of the card or null }
  const playerKey = who => (typeof who === 'number' ? 'id:' + who : 'name:' + who.trim().toLowerCase());
  function fetchPlayer(who) {
    const key = playerKey(who), known = players.get(key);
    if (known && Date.now() - known.time < 60000) return known.promise;
    const query = typeof who === 'number' ? 'id=' + who : 'name=' + encodeURIComponent(who.trim());
    const promise = call('GET', '/account/player?' + query, null, account?.session)
      .catch(e => { if (e.status !== 404) players.delete(key); return null; });
    players.set(key, { time: Date.now(), promise });
    return promise;
  }
  // the mod's tracks this account made (their author is its name)
  const tracksBy = name => MOD_TRACKS.filter(t => t.author && name && t.author.toLowerCase() === name.toLowerCase());

  // the author's name on a track's page becomes a link when an account has that name
  function linkAuthor() {
    const span = document.querySelector('#ui .track-info-ui .track-author > span:not([data-apex])');
    if (span == null) return;
    span.dataset.apex = 'pending';
    const name = span.textContent;
    if (!name.trim()) return;
    fetchPlayer(name).then(player => {
      if (player == null || !span.isConnected) return;
      span.dataset.apex = 'linked';
      span.classList.add('apex-author');
      span.title = tr('Voir le profil de ', 'See the profile of ') + player.name + ' · ' + idText(player.id);
      span.tabIndex = 0;
      nameMarks(span, statusOfPlayer(player), badgesOfPlayer(player));
      const show = event => { event.preventDefault(); event.stopPropagation(); openPlayer(player.name); };
      span.addEventListener('click', show);
      span.addEventListener('keydown', event => { if (event.key === 'Enter') show(event); });
    });
  }

  const wait = async (find, tries = 60) => {
    for (let i = 0; i < tries; i++) { const found = find(); if (found) return found; await new Promise(resolve => setTimeout(resolve, 100)); }
    return null;
  };
  // the garage, opened from the home screen: its top bar (Exit, Save, Default, Random, Liveries) and the
  // name and flag button it hides (apex-livery.js: the garage only paints the car)
  async function openGarage() {
    const garageButton = document.querySelector('#ui .menu-ui > .main-buttons-container > .button-image');   // the first one
    if (garageButton == null) return null;
    close();
    garageButton.click();
    const named = await wait(() => document.querySelector('#ui .profile-button-container > button'));
    const top = named?.closest('#ui > div')?.querySelector('.top');
    return top ? { named, buttons: [...top.querySelectorAll(':scope > button')] } : null;
  }

  // the game's own profile window (name, country), which lives in the garage behind its name and flag button
  // (whose Confirm only prepares the change): then the garage's Save writes it and the garage closes, nothing
  // left unsaved, back to the home screen and the profile card
  async function editProfile() {
    if (window.GoofyGame?.profiles) {      // patch_bundle.js: the game's profiles, edited from here
      viewing = null; tab = 'profile'; editing = true; draft = null;
      if (overlay == null) open(); else render();
      return;
    }
    const garage = await openGarage();
    if (garage == null) return;
    const [exit, save] = garage.buttons;
    garage.named.click();
    if (await wait(() => document.querySelector('#ui .profile-settings-ui')) == null) return;
    await wait(() => document.querySelector('#ui .profile-settings-ui') == null, 36000);   // up to an hour to choose
    save.click();
    exit.click();
    if (await wait(homeReady)) { sendPresence(); open(); }   // friends see the new name and flag at once
  }

  // the editor opened on its badges (the card's "Modifier mes badges")
  let editFocus = null;
  function editBadges() { editFocus = 'badges'; editProfile(); }

  // joins a friend's room as the player would: Multiplayer, the invite code, Join
  async function joinRoom(code) {
    close();
    const multiplayer = document.querySelectorAll('#ui .menu-ui > .main-buttons-container > .button-image')[3];   // Garage, Editor, Settings, Multiplayer, Play
    if (multiplayer == null) return;
    multiplayer.click();
    for (let i = 0; i < 50; i++) {
      const input = document.querySelector('#ui input.invite-code'), join = document.querySelector('#ui button.join');
      if (input && join && input.offsetParent) {
        input.value = code;
        input.dispatchEvent(new Event('input'));
        join.click();
        return;
      }
      await new Promise(resolve => setTimeout(resolve, 100));
    }
  }

  // ---------------------------------------------------------------- profile
  // the profile picked in the game: { slot, token, nickname, countryCode, carStyle }
  function currentProfile() {
    const picked = parseInt(get(GAME + 'user_slot'), 10);
    for (const slot of [picked, 0, 1, 2]) {
      const p = Number.isInteger(slot) ? parse(get(GAME + 'user_' + slot)) : null;
      if (p && typeof p.token === 'string') return { ...p, slot };
    }
    return null;
  }

  const countryName = code => {
    try { return new Intl.DisplayNames([tr('fr', 'en')], { type: 'region' }).of(code.toUpperCase()); } catch (e) { return code.toUpperCase(); }
  };

  // the game's own car thumbnail (leaderboards): webpack ids of PolyTrack 0.6.3
  const CAR_THUMBNAIL = 3787, CAR_STYLE = 8724, THREE = 4922;
  let gameRequire = null;
  const gameModule = id => {
    if (gameRequire == null) window.webpackChunk.push([[Symbol('apex-account')], {}, r => { gameRequire = r; }]);
    return gameRequire(id);
  };
  const thumbnails = new Map();   // car style -> promise of a data URL (null when it cannot be drawn)
  // own: the player's car, kept for the next start (not a friend's)
  function carThumbnail(style, own) {
    if (!thumbnails.has(style)) thumbnails.set(style, (async () => {
      const saved = readJson(THUMB_KEY);
      if (saved && saved.style === style && saved.url) return saved.url;
      // seen from the front left, closer than in the leaderboards: the whole car fits in the round badge
      const V = gameModule(THREE).Pq0;
      const url = await gameModule(CAR_THUMBNAIL).F(gameModule(CAR_STYLE).A.deserializeSafe(style), { addCancelCallback() {} },
        { position: new V(-1000, 450, 1000), look: new V(0, 0.25, 0), zoom: 0.45 });
      if (!url || await blank(url)) { thumbnails.delete(style); return null; }   // drawn too early: tried again later
      if (own) try { rawSet.call(storage, THUMB_KEY, JSON.stringify({ style, url })); } catch (e) { /* storage full */ }
      return url;
    })().catch(e => { console.warn('GoofyTrack profile: car thumbnail', e); thumbnails.delete(style); return null; }));
    return thumbnails.get(style);
  }
  // any car style seen from a given point (2.27, apex-economy.js: an item of a crate on the player's car):
  // view { position: [x, y, z], look: [x, y, z], zoom }; a data URL, or null when it cannot be drawn yet
  const views = new Map();
  function carImage(style, view) {
    const key = style + '|' + JSON.stringify(view);
    if (!views.has(key)) views.set(key, (async () => {
      const V = gameModule(THREE).Pq0;
      const url = await gameModule(CAR_THUMBNAIL).F(gameModule(CAR_STYLE).A.deserializeSafe(style), { addCancelCallback() {} },
        { position: new V(...view.position), look: new V(...view.look), zoom: view.zoom });
      if (!url || await blank(url)) { views.delete(key); return null; }
      return url;
    })().catch(e => { console.warn('GoofyTrack: car image', e); views.delete(key); return null; }));
    return views.get(key);
  }
  // an image with nothing drawn on it (the car's models not loaded yet)
  const blank = url => new Promise(resolve => {
    const img = new Image();
    img.onload = () => {
      const c = document.createElement('canvas');
      c.width = c.height = 32;
      const g = c.getContext('2d');
      g.drawImage(img, 0, 0, 32, 32);
      const data = g.getImageData(0, 0, 32, 32).data;
      let opaque = 0;
      for (let i = 3; i < data.length; i += 4) if (data[i] > 0) opaque++;
      resolve(opaque < 20);
    };
    img.onerror = () => resolve(true);
    img.src = url;
  });
  const showCar = (img, style, own = true) => {
    img.dataset.style = style;
    carThumbnail(style, own).then(url => { if (url && img.dataset.style === style) img.src = url; });
  };

  // stats of a profile, from this PC's save: tracks with a record, the official ones (the game's and the mod's)
  // and the mod's circuits among them, custom tracks; and what the mod counts as it is played (driven, races)
  // With an account, of all its game profiles together (profileHashes): the same whichever is played, on any PC
  async function profileStats(p) {
    const hash = await sha256(p.token), hashes = await profileHashes(p), tracks = new Set();
    for (const key of Object.keys(storage)) {
      if (key.startsWith(GAME + 'record_') && hashes.includes(parse(get(key))?.tokenHash)) tracks.add(key.slice(-64));
    }
    return {
      hash,
      hashes,
      tracks: tracks.size,
      official: OFFICIAL_TRACKS.filter(id => tracks.has(id)).length,
      circuits: MOD_TRACKS.filter(t => tracks.has(t.id)),
      custom: Object.keys(storage).filter(k => k.startsWith(GAME + 'track_')).length,
      ...countedStats(hashes),
    };
  }
  // the game profiles counted as the player's (token hashes): logged in, every profile of the account's save (those in
  // this PC's slots, and those counted on its other PCs); logged out, the one played
  async function profileHashes(p) {
    const all = new Set([await sha256(p.token)]);
    if (account == null) return [...all];
    for (let slot = 0; slot < PROFILES; slot++) {
      const token = parse(get(GAME + 'user_' + slot))?.token;
      if (typeof token === 'string') all.add(await sha256(token));
    }
    for (const key of Object.keys(storage)) if (key.startsWith(STATS_PREFIX)) for (const h of Object.keys(readJson(key) || {})) all.add(h);
    return [...all];
  }

  // ---------------------------------------------------------------- counted stats
  // The game keeps no distance and no race results: the mod counts them (apex-hud.js: metres driven, apex-room.js:
  // races of the race mode against others), per profile (token hash). Each PC writes its own entry and the card
  // shows the sum, so two PCs on the same account never undo each other's counts (the save keeps the latest entry).
  // Kept in memory while driving, written at most every minute, and when the run ends or the game is left.
  // Every count adds up, but the top speed (MAX_STATS), the highest of them. places: the sum of the race places.
  // timedMetres: the metres driven while the time was counted too (the average speed), the time came after the distance
  // vmax: the top speed. It took over from topKmh, counted before the TGV badge existed (speed tests gave it badges
  // never driven for): topKmh is no longer read (the card still shows vmax under that name, countedStats)
  // ---------------------------------------------------------------- the Goofy Coins (2.27)
  // The server keeps the coins and the items (server/economy.js); this keeps its last word (account.eco: the garage
  // locks what is not owned, apex-rarity.js) and tells apex-economy.js ('apex-economy' events: { eco, news }).
  function economyChanged(acc, eco, news = []) {
    if (account !== acc) return;
    if (JSON.stringify(acc.eco) !== JSON.stringify(eco)) { acc.eco = eco; saveAccount(); }
    window.dispatchEvent(new CustomEvent('apex-economy', { detail: { eco, news } }));
  }
  // a request of apex-economy.js, with the account's session; its answers that carry the balance update it
  async function economyCall(method, path, body = null) {
    const acc = account;
    if (acc == null) throw new HttpError(401, tr('Connectez-vous à votre compte GoofyTrack.', 'Log in to your GoofyTrack account.'));
    let out;
    try { out = await call(method, path, body, acc.session); } catch (e) {
      if (e.status === 402) throw new HttpError(402, tr('Pas assez de GC.', 'Not enough GC.'));
      if (e.status === 409 && path === '/account/bundle') throw new HttpError(409, tr('Vous avez déjà toutes les pièces de ce pack.', 'You already own every part of this pack.'));
      if (e.status === 409 && path === '/account/chest') throw new HttpError(409, tr('Coffre régulier déjà ouvert : revenez dans un moment.', 'Regular crate already opened: come back in a while.'));
      throw e;
    }
    if (out && typeof out.coins === 'number' && Array.isArray(out.inv)) {
      const { items, item, gained, gains, kept, counted, ...eco } = out;
      economyChanged(acc, eco);
    }
    return out;
  }
  const STATS_EVERY = 60000;
  const zero = () => ({ metres: 0, timedMetres: 0, seconds: 0, vmax: 0, finishes: 0, races: 0, wins: 0, podiums: 0, places: 0, tournaments: 0, entered: 0,
    gps: 0, gpWins: 0, ends: 0, endWins: 0, tGps: 0, tGpWins: 0, tEnds: 0, tEndWins: 0 });
  // ApexStats.event's kinds: [played, won]
  const EVENT_STATS = { gp: ['gps', 'gpWins'], end: ['ends', 'endWins'], tGp: ['tGps', 'tGpWins'], tEnd: ['tEnds', 'tEndWins'] };
  const MAX_STATS = ['vmax'];
  const addStat = (t, k, n) => { t[k] = MAX_STATS.includes(k) ? Math.max(t[k], n) : t[k] + n; };
  const pending = new Map();      // profile token -> counts not written yet
  const hashes = new Map();       // profile token -> its hash, worked out ahead: the last write (game left) cannot wait
  let statsTimer = null;
  let live = null;                // the counts of the profile driving, until the next write (60 calls a second)
  let badgesCheckedAt = performance.now();       // last check of the counted badges while driving (performance.now)
  const pcId = () => {
    let id = get(PC_KEY);
    if (!/^[0-9a-f]{16}$/.test(id || '')) { id = hex(crypto.getRandomValues(new Uint8Array(8))); try { rawSet.call(storage, PC_KEY, id); } catch (e) { /* storage full */ } }
    return id;
  };
  function counting() {
    const p = currentProfile();
    if (p == null) return null;
    if (!hashes.has(p.token)) { hashes.set(p.token, null); sha256(p.token).then(hash => hashes.set(p.token, hash)); }
    if (!pending.has(p.token)) {
      pending.set(p.token, zero());
      clearTimeout(statsTimer);
      statsTimer = setTimeout(flushStats, STATS_EVERY);   // a minute after the first count since the last write
    }
    return (live = pending.get(p.token));
  }
  function flushStats() {
    clearTimeout(statsTimer);
    live = null;
    const key = STATS_PREFIX + pcId(), all = readJson(key) || {};
    let changed = false;
    for (const [token, c] of pending) {
      const hash = hashes.get(token);
      if (hash == null) continue;        // in a moment
      const t = { ...zero(), ...all[hash] };
      for (const k of Object.keys(c)) addStat(t, k, c[k]);
      t.metres = Math.round(t.metres);
      t.timedMetres = Math.round(t.timedMetres);
      t.seconds = Math.round(t.seconds * 10) / 10;   // written often (every run's end): whole seconds would drop the short ones
      t.vmax = Math.floor(t.vmax * 10) / 10;   // tenths: the TGV badge is won at 574.8 km/h
      all[hash] = t;
      pending.delete(token);
      changed = true;
    }
    if (changed) try { storage.setItem(key, JSON.stringify(all)); } catch (e) { /* storage full */ }   // watched: synced
    if (pending.size) statsTimer = setTimeout(flushStats, 1000);
    if (changed) checkCountedBadges();
  }
  // one count (metres, seconds) for the counted badges, all PCs together, with what is not written yet: logged in, the
  // account's, all its profiles added up (the top speed: the highest); logged out, the most among the profiles
  function bestCount(stat) {
    const byHash = new Map(), more = (a, b) => (MAX_STATS.includes(stat) ? Math.max(a, b) : a + b);
    for (const key of Object.keys(storage)) {
      if (!key.startsWith(STATS_PREFIX)) continue;
      const all = readJson(key);
      if (all && typeof all === 'object') for (const [hash, t] of Object.entries(all)) byHash.set(hash, more(byHash.get(hash) || 0, Number(t?.[stat]) || 0));
    }
    for (const [token, c] of pending) { const hash = hashes.get(token); if (hash) byHash.set(hash, more(byHash.get(hash) || 0, c[stat] || 0)); }
    if (account != null) return [...byHash.values()].reduce(more, 0);
    return Math.max(0, ...byHash.values());
  }
  // the counts of these profiles (token hashes) added up, from every PC, with what is not written yet
  function countedStats(profiles) {
    const sum = zero();
    for (const key of Object.keys(storage)) {
      if (!key.startsWith(STATS_PREFIX)) continue;
      const all = readJson(key) || {};
      for (const hash of profiles) if (all[hash]) for (const k of Object.keys(sum)) addStat(sum, k, Number(all[hash][k]) || 0);
    }
    for (const [token, c] of pending) if (profiles.includes(hashes.get(token))) for (const k of Object.keys(sum)) addStat(sum, k, c[k]);
    return { ...sum, topKmh: sum.vmax };
  }
  window.ApexStats = {
    // a frame driven (apex-hud.js): metres, seconds of race time, speed
    drive(metres, seconds = 0, kmh = 0) {
      if (!(metres > 0 && metres < 1000)) return;
      const c = live ?? counting();
      if (c == null) return;
      c.metres += metres;
      if (seconds > 0 && seconds < 1) { c.seconds += seconds; c.timedMetres += metres; }
      if (kmh < 2000 && kmh > c.vmax) c.vmax = kmh;
      const now = performance.now();   // every ten seconds: it reads the whole storage, not to be done every N frames at 150 FPS
      if (now - badgesCheckedAt >= 10000) { badgesCheckedAt = now; checkCountedBadges(); }   // a badge is announced as it is won
    },
    // a run that crossed the finish line, solo or online
    finish() { const c = counting(); if (c) c.finishes++; },
    race(place) {
      const c = counting();
      if (c == null) return;
      c.races++;
      c.places += place;
      if (place === 1) c.wins++;
      if (place <= 3) c.podiums++;
      flushStats();
    },
    // a Grand Prix or an endurance race finished (apex-room.js, statKind), won or not (2.26): four counts apart, a race
    // between players ('gp', 'end') or a special tournament's ('tGp', 'tEnd'); the tournaments also count in the
    // tournaments played and won (entered, tournament), called by apex-room.js
    event(kind, won) {
      const keys = EVENT_STATS[kind], c = keys && counting();
      if (c == null) return;
      c[keys[0]]++;
      if (won) c[keys[1]]++;
      flushStats();
    },
    // a tournament won: a special tournament's GP or an endurance race (apex-room.js), or a time trial one (apex-tournament.js)
    tournament() {
      const c = counting();
      if (c == null) return;
      c.tournaments++;
      flushStats();
    },
    // a tournament played (since 2.26): a race or endurance tournament finished (apex-room.js), a time trial one where a
    // time was set (apex-tournament.js)
    entered() {
      const c = counting();
      if (c == null) return;
      c.entered++;
      flushStats();
    },
    flush: flushStats,
  };
  window.addEventListener('pagehide', () => flushStats());
  document.addEventListener('visibilitychange', () => { if (document.visibilityState === 'hidden') flushStats(); });
  // places on the mod's circuits, from the GoofyTrack server's boards: [{ position, id, name }], best first; of several
  // profiles (token hashes: the account's, profileHashes), the best of them on each circuit
  const places = new Map();       // token hashes -> { time, promise }
  function boardPlaces(profiles, circuits) {
    const id = profiles.join(','), known = places.get(id);
    if (known && Date.now() - known.time < 120000) return known.promise;
    const entry = (t, hash) => fetch(`${SERVER}leaderboardUserEntry?trackId=${t.id}&userTokenHash=${hash}`)
      .then(res => (res.ok ? res.json() : null))
      .then(e => (e && e.position > 0 ? e.position : null))
      .catch(() => null);
    const promise = Promise.all(circuits.map(t => Promise.all(profiles.map(hash => entry(t, hash))).then(all => {
      const position = Math.min(...all.filter(Boolean));
      return Number.isFinite(position) ? { position, id: t.id, name: t.name } : null;
    })))
      .then(all => all.filter(Boolean).sort((a, b) => a.position - b.position));
    places.set(id, { time: Date.now(), promise });
    return promise;
  }
  // the best place shown: the circuit the player picked when they hold that place on several (BEST_KEY), else the first
  const BEST_KEY = 'goofytrack.bestPlace';      // id of the circuit picked (synced)
  const tiedBest = list => list.filter(e => e.position === list[0]?.position);
  const shownPlace = list => tiedBest(list).find(e => e.id === get(BEST_KEY)) || list[0] || null;
  const bestPlace = (profiles, circuits) => boardPlaces(profiles, circuits).then(shownPlace);

  // ---------------------------------------------------------------- alerts (2.26)
  // A banner at the top of the screen, with a short sound, that does not stop the driving: a friend request received,
  // a pit stop advised in an endurance race (apex-endurance.js, window.ApexAlert). kind: 'friend' or 'pit'; action:
  // [label, callback] for a button. The sound plays at the game's own volume, nothing when the game is muted.
  let alertBox = null, alertTimer = null, alertAudio = null;
  const ALERT_MS = 6000;
  function alertSound(kind) {
    try {
      alertAudio ??= new AudioContext();
      if (alertAudio.state === 'suspended') alertAudio.resume();
      const t0 = alertAudio.currentTime + 0.02, notes = kind === 'pit' ? [988, 988, 740] : [740, 1109];
      notes.forEach((f, i) => {
        const o = alertAudio.createOscillator(), g = alertAudio.createGain(), t = t0 + i * 0.17;
        o.type = kind === 'pit' ? 'square' : 'sine';
        o.frequency.value = f;
        g.gain.setValueAtTime(0.0001, t);
        g.gain.exponentialRampToValueAtTime(kind === 'pit' ? 0.08 : 0.18, t + 0.015);
        g.gain.exponentialRampToValueAtTime(0.0001, t + 0.15);
        o.connect(g).connect(alertAudio.destination);
        o.start(t);
        o.stop(t + 0.16);
      });
    } catch (e) { /* no sound */ }
  }
  function showAlert({ kind = 'friend', title, text, action = null }) {
    const ui = document.getElementById('ui');
    if (ui == null) return;
    alertBox?.remove();
    clearTimeout(alertTimer);
    const box = alertBox = document.createElement('div');
    box.className = 'apex-alert ' + kind;
    box.setAttribute('role', 'status');
    const words = box.appendChild(document.createElement('div'));
    words.className = 'words';
    words.appendChild(document.createElement('div')).className = 'title';
    words.lastChild.textContent = title;
    if (text) { words.appendChild(document.createElement('div')).className = 'text'; words.lastChild.textContent = text; }
    if (action) {
      const b = box.appendChild(document.createElement('button'));
      b.textContent = action[0];
      b.addEventListener('click', () => { box.remove(); action[1](); });
    }
    ui.appendChild(box);
    alertSound(kind);
    alertTimer = setTimeout(() => { box.classList.add('gone'); setTimeout(() => box.remove(), 400); }, ALERT_MS);
  }
  window.ApexAlert = showAlert;

  // the profile card at any time, even while driving (2.26): F2, or the button of a friend request's alert
  const PROFILE_KEY = 'F2';
  function openFriends() {
    if (overlay != null) close();
    viewing = null; editing = false; securing = null;
    if (account != null) tab = 'friends';
    open();
  }
  window.addEventListener('keydown', event => {
    if (event.code !== PROFILE_KEY || event.repeat) return;
    event.preventDefault();
    if (overlay != null) close();
    else { if (account != null && social.requests > 0) tab = 'friends'; open(); }
  }, true);

  // ---------------------------------------------------------------- the player's badge while driving (2.26)
  // In a game, top right: the player's car in its frame and a menu button (☰), a dot when friend requests wait. The
  // menu: the profile card (docked bottom right, the game seen beside it), the friends, the garage, another livery,
  // the settings; each with its shortcut, also listed in the settings (shortcuts).
  const SHORTCUTS = [
    ['F2', ['Ouvrir ou fermer votre profil', 'Open or close your profile']],
    ['F3', ['Changer de livrée sans quitter la piste', 'Switch livery without leaving the track']],
    ['F4', ['Ouvrir le garage, le jeu en pause (pas en course ni en tournoi)', 'Open the garage, the game paused (not in a race or a tournament)']],
    ['Échap', ['Quitter la partie (le jeu demande d\'abord)', 'Leave the game (it asks first)']],
  ];
  let ingame = null, ingameMenu = null;
  const inGame = () => !homeReady() && performance.now() - lastDriven < 1500 && !window.apexGarageOpen;
  function closeIngameMenu() { ingameMenu?.remove(); ingameMenu = null; }
  function ingameItem(menu, label, key, action, disabled = false, count = 0) {
    const b = el(menu, 'button', 'item');
    el(b, 'span', 'label', label);
    if (count > 0) el(b, 'span', 'count', String(count));
    if (key) el(b, 'kbd', null, key);
    b.disabled = disabled;
    b.addEventListener('click', () => { closeIngameMenu(); action(); });
  }
  function openIngameMenu() {
    if (ingameMenu != null) return closeIngameMenu();
    ingameMenu = el(ingame, 'div', 'menu');
    ingameItem(ingameMenu, tr('Mon profil', 'My profile'), 'F2', () => { if (overlay != null) close(); viewing = null; editing = false; securing = null; tab = 'profile'; open(); });
    ingameItem(ingameMenu, tr('Amis', 'Friends'), null, openFriends, account == null, social.requests);
    ingameItem(ingameMenu, tr('Garage', 'Garage'), 'F4', () => window.ApexGarage?.open(), !window.ApexGarage?.allowed?.());
    ingameItem(ingameMenu, tr('Changer de livrée', 'Switch livery'), 'F3', () => window.dispatchEvent(new KeyboardEvent('keydown', { key: 'F3', code: 'F3' })));
    if (typeof window.apexOpenSettings === 'function') ingameItem(ingameMenu, tr('Paramètres', 'Settings'), null, () => window.apexOpenSettings());
  }
  function updateIngame() {
    const show = inGame(), ui = document.getElementById('ui');
    ui?.classList.toggle('apex-has-ingame', show);   // the room's board moves down under the badge
    if (!show) { if (ingame != null) { ingame.remove(); ingame = null; ingameMenu = null; } return; }
    if (ui == null) return;
    if (ingame == null || !ingame.isConnected) {
      ingame = el(ui, 'div', 'apex-ingame');
      // a div, not a button: the theme paints the last button of a block in the accent colour
      const button = el(ingame, 'div', 'badge');
      button.setAttribute('role', 'button');
      button.tabIndex = 0;
      button.title = tr('Menu du joueur', 'Player menu');
      button.addEventListener('keydown', event => { if (event.key === 'Enter') { event.preventDefault(); openIngameMenu(); } });
      const car = el(button, 'img', 'car');
      car.src = 'images/car_thumbnail_placeholder.png';
      car.draggable = false;
      button.insertAdjacentHTML('beforeend', '<svg class="burger" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6.5h16M4 12h16M4 17.5h16"/></svg>');
      button.addEventListener('click', event => { event.stopPropagation(); openIngameMenu(); });
      ingame.addEventListener('mousedown', event => event.stopPropagation());   // not the game's camera drag
    }
    const p = currentProfile(), car = ingame.querySelector('.car');
    if (p && car.dataset.style !== p.carStyle) showCar(car, p.carStyle);
    paintFrame(car, pickedFrame());
    ingame.classList.toggle('requests', account != null && social.requests > 0);
  }
  setInterval(updateIngame, 400);
  document.addEventListener('click', event => { if (ingameMenu != null && !ingame?.contains(event.target)) closeIngameMenu(); });
  // the shortcuts, in the settings menu (patch_bundle.js): a section of their own
  const shortcuts = {
    // a part of the settings' Controls, after Vehicle (patch_bundle.js): rows drawn like the game's key bindings, the
    // keys fixed (shown, not changed)
    title: () => 'GoofyTrack',
    rows(box) {
      for (const [key, text] of SHORTCUTS) {
        const row = document.createElement('div');
        row.className = 'setting key-binding apex-shortcut';
        row.appendChild(document.createElement('p')).textContent = tr(text[0], text[1]);
        const wrapper = row.appendChild(document.createElement('div'));
        wrapper.className = 'button-wrapper';
        const keyBox = wrapper.appendChild(document.createElement('button'));   // a button: the game's key-binding styles
        keyBox.className = 'button apex-fixed-key';
        keyBox.tabIndex = -1;
        keyBox.textContent = key === 'Échap' ? tr('Échap', 'Escape') : key;
        keyBox.title = tr('Touche fixe', 'Fixed key');
        box.appendChild(row);
      }
    },
  };

  // ---------------------------------------------------------------- a time of a track's leaderboard (2.27)
  // On a track's page (track-info-ui), the times of the board drive a panel above "Watch" (patch_bundle.js):
  //   one time   a click focuses a time (the row lights up; a second click lets it go): the panel offers its player's
  //              profile and a replay of that time, and Play becomes "Race this ghost". "Watch" plays your own record.
  //   many       "Watch several times": the clicks pick up to 10 times, "Watch" replays them all together (and Play
  //              races them all); "Back" (or Escape) leaves the mode.
  // The picks are the game's own (toggle: its list of opponents, which Play and Watch read), kept here by recording.
  // Elsewhere (no track page), a click on another player's time still asks in a small box (boardPopup).
  const MAX_GHOSTS = 10;               // the game's own limit
  let ghosts = null;                   // { panel, box, focus: entry | null, picked: Map(id -> { entry, toggle }), watchOne, warn }
  const trackPanel = () => document.querySelector('#ui .track-info-ui > .side-panel');
  function ghostState() {
    const panel = trackPanel();
    if (panel == null) { ghosts = null; return null; }
    if (ghosts == null || ghosts.panel !== panel || !ghosts.box.isConnected) {
      ghosts?.box.remove();
      const watch = panel.querySelector(':scope > .button.watch'), play = panel.querySelector(':scope > .button.play');
      if (watch == null || play == null) return null;
      panel.classList.add('apex-ghosts');
      const box = document.createElement('div');
      box.className = 'apex-ghost-panel';
      panel.insertBefore(box, watch);
      ghosts = { panel, box, watch, play, focus: null, picked: new Map(), watchOne: false, warn: false,
        labels: { watch: buttonLabel(watch), play: buttonLabel(play) }, profile: null };
      renderGhosts();
    }
    return ghosts;
  }
  // the game's buttons: an icon and a text node (the text first)
  const buttonLabel = b => [...b.childNodes].find(n => n.nodeType === Node.TEXT_NODE)?.data || '';
  function setButtonLabel(b, text) {
    const node = [...b.childNodes].find(n => n.nodeType === Node.TEXT_NODE);
    if (node == null) b.prepend(document.createTextNode(text)); else if (node.data !== text) node.data = text;
  }
  function clearPicked(g) {
    for (const p of g.picked.values()) p.toggle();   // the game's toggle: picked, so it takes it off
    g.picked.clear();
  }
  // 2.30: no modes any more. A click on a time picks it, a second click lets it go; up to 10 times picked, raced and
  // watched together. One picked: its player's profile and its replay; several: "Watch the times"
  function setGhostMode() {
    const g = ghostState();
    if (g == null) return;
    clearPicked(g);
    g.focus = null;
    g.warn = false;
    renderGhosts();
  }
  function boardEntry(entry, toggle) {
    const g = ghostState();
    if (g == null) return boardPopup(entry, toggle);
    const id = entry.recordingId;
    // what the game has picked comes first (a pick of an older row of the board, kept by recording)
    if (entry.selected && !g.picked.has(id)) g.picked.set(id, { entry, toggle });
    if (!entry.selected) g.picked.delete(id);
    g.warn = false;
    if (entry.selected) { toggle(); g.picked.delete(id); }
    else if (g.picked.size < MAX_GHOSTS && !entry.full) { toggle(); g.picked.set(id, { entry, toggle }); }
    else g.warn = true;
    g.focus = [...g.picked.values()].pop()?.entry || null;
    renderGhosts();
  }
  // "Watch" (patch_bundle.js): the times it replays; none is your own record
  function boardWatch(list) {
    const g = ghosts;
    if (g == null || g.panel !== trackPanel()) return list;
    if (g.watchOne) { g.watchOne = false; return list; }
    return [];
  }
  function watchFocused() {
    const g = ghostState();
    if (g == null || g.picked.size === 0) return;
    g.watchOne = true;
    g.watch.disabled = false;
    g.watch.click();
    g.watchOne = false;
  }
  function renderGhosts() {
    const g = ghosts;
    if (g == null) return;
    const box = g.box;
    box.textContent = '';
    const n = g.picked.size;
    if (n > 0) {
      el(box, 'div', 'title', n === 1 ? tr('Chrono sélectionné', 'Selected time') : tr(`${n} chronos sélectionnés`, `${n} times selected`) + ` · ${tr('max', 'max')} ${MAX_GHOSTS}`);
      const head = el(box, 'div', 'who');
      for (const p of g.picked.values()) el(head, 'span', 'name', (p.entry.nickname || '?') + (p.entry.isSelf ? tr(' (vous)', ' (you)') : ''));
      const off = el(head, 'button', 'off', '✕');
      off.title = n === 1 ? tr('Désélectionner', 'Deselect') : tr('Tout désélectionner', 'Deselect all');
      off.addEventListener('click', () => setGhostMode());
      if (g.warn) el(box, 'p', 'hint warn', tr(`${MAX_GHOSTS} chronos au plus à la fois.`, `${MAX_GHOSTS} times at most at once.`));
      const row = el(box, 'div', 'row');
      if (n === 1) {
        const entry = g.focus;
        const profile = el(row, 'button', 'button', tr('Voir le profil', 'See the profile'));
        if (g.profile?.id !== entry.recordingId) {
          const lookup = g.profile = { id: entry.recordingId, player: undefined };
          findBoardPlayer(entry).then(player => { lookup.player = player; if (ghosts === g && g.profile === lookup) renderGhosts(); });
        }
        const player = g.profile.player;
        profile.disabled = player == null;
        if (player === undefined) profile.textContent = tr('Recherche du profil…', 'Looking for the profile…');
        else if (player === null) profile.textContent = tr('Pas de compte GoofyTrack', 'No GoofyTrack account');
        else profile.addEventListener('click', () => openPlayer(player.id));
      }
      el(row, 'button', 'button', n === 1 ? tr('Regarder le chrono', 'Watch the time') : tr('Regarder les chronos', 'Watch the times')).addEventListener('click', watchFocused);
    } else {
      el(box, 'div', 'title', tr('Fantômes', 'Ghosts'));
      el(box, 'p', 'hint', tr(`Cliquez sur plusieurs chronos de joueurs pour affronter et regarder plusieurs fantômes à la fois (jusqu'à ${MAX_GHOSTS}).`,
        `Click several players' times to race and watch several ghosts at once (up to ${MAX_GHOSTS}).`));
    }
    syncGhostButtons();
  }
  // the game's Watch and Play: their text and state follow the mode (the game resets Watch's state as its picks change)
  function syncGhostButtons() {
    const g = ghosts;
    if (g == null) return;
    const n = g.picked.size;
    setButtonLabel(g.watch, tr('Regarder mon chrono', 'Watch my time'));
    g.watch.disabled = g.watch.dataset.apexOwn !== '1';
    setButtonLabel(g.play, n === 0 ? g.labels.play : n === 1 ? tr('Affronter ce fantôme', 'Race this ghost') : tr(`Affronter les fantômes (${n})`, `Race the ghosts (${n})`));
  }
  setInterval(() => { if (ghostState() != null) syncGhostButtons(); }, 250);
  // Escape lets the focused time go, or leaves "many", before it leaves the track's page
  document.addEventListener('keydown', event => {
    if (event.key !== 'Escape' || ghosts == null || overlay != null || boardPick != null || ghosts.panel !== trackPanel()) return;
    if (ghosts.picked.size === 0) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    setGhostMode();
  }, true);
  let boardPick = null;
  function closeBoardPick() {
    boardPick?.remove();
    boardPick = null;
    document.removeEventListener('keydown', boardPickKey, true);
  }
  function boardPickKey(event) {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    event.stopImmediatePropagation();
    closeBoardPick();
  }
  const findBoardPlayer = entry => (entry.userId
    ? call('GET', '/account/player?hash=' + encodeURIComponent(entry.userId), null, account?.session).catch(() => null)
    : Promise.resolve(null)).then(player => player || (entry.nickname ? fetchPlayer(entry.nickname) : null));
  function boardPopup(entry, toggle) {
    const ui = document.getElementById('ui');
    if (entry.isSelf || ui == null) return toggle();
    closeBoardPick();
    const box = boardPick = el(ui, 'div', 'apex-board-pick');
    box.addEventListener('click', event => { if (event.target === box) closeBoardPick(); });
    document.addEventListener('keydown', boardPickKey, true);
    const card = el(box, 'div', 'card');
    el(card, 'div', 'name', entry.nickname || '?');
    const race = el(card, 'button', 'primary', entry.selected ? tr('Ne plus affronter son fantôme', 'Stop racing their ghost') : tr('Affronter son fantôme', 'Race their ghost'));
    race.disabled = !entry.selected && entry.full;
    race.addEventListener('click', () => { closeBoardPick(); toggle(); });
    const profile = el(card, 'button', null, tr('Recherche du profil…', 'Looking for the profile…'));
    profile.disabled = true;
    findBoardPlayer(entry).then(player => {
      if (!box.isConnected) return;
      if (player == null) { profile.textContent = tr('Pas de compte GoofyTrack', 'No GoofyTrack account'); return; }
      profile.disabled = false;
      profile.textContent = tr('Voir son profil', 'See their profile') + ' · ' + idText(player.id);
      profile.addEventListener('click', () => { closeBoardPick(); openPlayer(player.id); });
    });
    el(card, 'p', 'hint', !entry.selected && entry.full
      ? tr(`Déjà ${MAX_GHOSTS} fantômes choisis : retirez-en un pour en ajouter un autre.`, `${MAX_GHOSTS} ghosts picked already: take one off to add another.`)
      : tr(`Astuce : choisissez jusqu'à ${MAX_GHOSTS} joueurs du classement pour affronter tous leurs fantômes en même temps.`,
        `Tip: pick up to ${MAX_GHOSTS} players of the board to race all their ghosts at once.`));
    el(card, 'button', 'cancel', tr('Annuler', 'Cancel')).addEventListener('click', closeBoardPick);
  }

  // ---------------------------------------------------------------- interface
  let overlay = null, toast = null;

  function notify(text, withReload) {
    toast?.remove();
    toast = document.createElement('div');
    toast.className = 'apex-account-toast';
    toast.appendChild(document.createElement('span')).textContent = text;
    if (withReload) {
      const b = toast.appendChild(document.createElement('button'));
      b.textContent = tr('Recharger', 'Reload');
      b.addEventListener('click', reload);
    }
    const close = toast.appendChild(document.createElement('button'));
    close.textContent = '✕';
    close.addEventListener('click', () => { toast?.remove(); toast = null; });
    document.getElementById('ui')?.appendChild(toast);
  }

  function close() {
    if (overlay == null || (required && account == null)) return;     // the required account: no way around it
    required = false;
    overlay.remove();
    overlay = null;
    viewing = null;
    viewingFrom = null;
    editing = false;
    securing = null;
    draft = null;
    clearTimeout(friendsTimer);
    removing = null;
    document.removeEventListener('keydown', onKey, true);
  }
  function onKey(event) {
    if (event.key !== 'Escape') {
      if (overlay != null && !overlay.contains(event.target) && event.code !== PROFILE_KEY) event.stopImmediatePropagation();
      return;
    }
    event.preventDefault();
    event.stopImmediatePropagation();
    close();
  }

  const el = (parent, tag, className, text) => {
    const e = parent.appendChild(document.createElement(tag));
    if (className) e.className = className;
    if (text != null) e.textContent = text;
    return e;
  };
  const ago = time => {
    const s = Math.round((Date.now() - time) / 1000);
    if (s < 60) return tr('à l\'instant', 'just now');
    const m = Math.round(s / 60);
    return m < 60 ? tr(`il y a ${m} min`, `${m} min ago`) : tr(`il y a ${Math.round(m / 60)} h`, `${Math.round(m / 60)} h ago`);
  };
  const flag = (parent, code) => {
    if (!code) return;
    const img = el(parent, 'img', 'flag');
    img.src = 'images/countries/' + code + '.svg';
    img.draggable = false;
    img.title = countryName(code);
  };
  // the check mark of the game's creators, next to their name
  const CHECK = '<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M12 1.5l2.5 2.1 3.3-.4.9 3.2 2.9 1.6-1.2 3.1 1.2 3.1-2.9 1.6-.9 3.2-3.3-.4L12 22.5l-2.5-2.1-3.3.4-.9-3.2-2.9-1.6 1.2-3.1-1.2-3.1 2.9-1.6.9-3.2 3.3.4z"/>'
    + '<path d="M7.6 12.2l3 3 5.8-6" fill="none" stroke="#14100a" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/></svg>';
  // the distance badges: a road running away, its edges and its centre line
  const ROAD = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 3 4 21M15 3l5 18"/><path d="M12 4v3M12 10.5v3M12 17v3.5" stroke-width="2.6"/></svg>';
  // the time badges: a stopwatch, its button and its hand
  const CLOCK = '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="13.5" r="7.5"/><path d="M10 2.5h4M12 2.5v3.5M12 13.5V9.5M18.5 6.5l1.5-1.5"/></svg>';
  // the speed badges: a high-speed train seen from the side, its long nose, its windows and the rail
  const TRAIN = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M2 16.5h15c2.8 0 5-1.3 5-2.7 0-1.3-3.2-2.8-7.5-4.3H2"/><path d="M5 12.5h7.5" stroke-width="2"/><path d="M2.5 20h19" stroke-width="1.6"/></svg>';
  // the race wins badges: a chequered flag on its pole (2.26)
  const FLAG = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 21.5V3"/><path d="M5 4h13.5l-3 4.5 3 4.5H5"/><path d="M9.5 4v9M14 4v9" stroke-width="1.4"/></svg>';
  // the tournament wins badges: a cup, its handles and its foot
  const CUP = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 3.5h10v4.5a5 5 0 0 1-10 0z"/><path d="M7 5.5H4a3 3 0 0 0 3.6 4M17 5.5h3a3 3 0 0 1-3.6 4M12 13v4.5M8 21h8M9.5 17.5h5"/></svg>';
  // the tracks badges: a map pin
  const PIN = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 21.5s-6.5-6.3-6.5-11.2a6.5 6.5 0 0 1 13 0c0 4.9-6.5 11.2-6.5 11.2z"/><path d="M12 8a2.2 2.2 0 1 1 0 4.4a2.2 2.2 0 1 1 0-4.4z"/></svg>';
  // the VIP emblem (2.26): a violet shield edged in gold, VIP in gold letters
  const VIP_MARK = '<svg viewBox="0 0 44 28" aria-hidden="true"><defs>'
    + '<linearGradient id="apx-vip-fill" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#4b22c9"/><stop offset="1" stop-color="#b347e8"/></linearGradient>'
    + '<linearGradient id="apx-vip-gold" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff3b0"/><stop offset="0.5" stop-color="#f7c21a"/><stop offset="1" stop-color="#d98a0a"/></linearGradient></defs>'
    + '<path d="M6 2h32l4.5 8.5L22 26 1.5 10.5z" fill="url(#apx-vip-fill)" stroke="url(#apx-vip-gold)" stroke-width="2.2" stroke-linejoin="round"/>'
    + '<path d="M8 4.5h28" stroke="rgba(255,255,255,0.35)" stroke-width="1.2" stroke-linecap="round"/>'
    + '<text x="22" y="15.6" text-anchor="middle" font-family="Bahnschrift, Segoe UI, sans-serif" font-size="11.5" font-weight="900" fill="url(#apx-vip-gold)">VIP</text></svg>';
  // ---------------------------------------------------------------- badges
  // Shown next to a name, two at most: 'creator' (the check mark), 'vip' (the diamond: friends and the first
  // players), 'p1:<trackId>', 'p2:…', 'p3:…' while
  // first, second or third on that circuit of the mod (gold, silver and bronze), and the counted badges once a profile
  // has driven that far or that long, or that fast: 'km:<km>', 'h:<hours>', 'kmh:<km/h>' (COUNTED_BADGES). The server knows who owns what
  // (server/accounts.js); the player picks theirs in the profile editor or on the Badges tab, and the others see them
  // on their cards, in their friends list, on a track's page.
  const BADGES_KEY = 'goofytrack.badges';     // the badges picked (synced): ids, or nothing for the default
  const MAX_BADGES = 2;
  // Counted badges, won for good once one of the profiles has driven that far or that long (on all PCs together,
  // the counts of the Stats tab): this PC knows at once (bestCount), the server from the presence, which keeps the
  // most it heard (COUNTED_BADGES there too). Each family: its id prefix, the count it reads and its unit, its icon.
  const COUNTED_BADGES = [
    { kind: 'km', stat: 'metres', unit: 1000, icon: ROAD, title: ['Distance', 'Distance'], tiers: [
      { n: 500, short: '500', name: ['Baroudeur', 'Wanderer'], tone: 'green' },
      { n: 1000, short: '1K', name: ['Routard', 'Road tripper'], tone: 'blue' },
      { n: 2500, short: '2.5K', name: ['Grand voyageur', 'Voyager'], tone: 'purple' },
      { n: 5000, short: '5K', name: ['Globe-trotteur', 'Globetrotter'], tone: 'gold' },
      { n: 10000, short: '10K', name: ['Légende du bitume', 'Tarmac legend'], tone: 'red' },
      { n: 40075, short: '40K', name: ['Tour du monde', 'Round the world'], tone: 'world' },   // the Equator
    ] },
    { kind: 'h', stat: 'seconds', unit: 3600, icon: CLOCK, title: ['Temps au volant', 'Time driving'], tiers: [
      { n: 5, short: '5h', name: ['Pilote du dimanche', 'Sunday driver'], tone: 'green' },
      { n: 10, short: '10h', name: ['Habitué', 'Regular'], tone: 'blue' },
      { n: 25, short: '25h', name: ['Passionné', 'Enthusiast'], tone: 'purple' },
      { n: 50, short: '50h', name: ['Accro du volant', 'Wheel addict'], tone: 'gold' },
      { n: 100, short: '100h', name: ['Pilote d\'endurance', 'Endurance driver'], tone: 'red' },
      { n: 250, short: '250h', name: ['Une vie au volant', 'A life at the wheel'], tone: 'world' },
    ] },
    { kind: 'kmh', stat: 'vmax', unit: 1, icon: TRAIN, title: ['Vitesse', 'Speed'], tiers: [
      { n: 574.8, short: 'TGV', name: ['Record du TGV', 'TGV record'], tone: 'tgv' },   // the TGV V150, 3 April 2007
    ] },
    // since 2.26: the races won online, the tournaments won (the Stats tab's counts), the official tracks finished
    // (count: from the save, officialDone; the server hears them as raceWins, tournamentWins and tracksDone)
    { kind: 'win', stat: 'wins', unit: 1, icon: FLAG, title: ['Courses gagnées', 'Races won'], tiers: [
      { n: 1, short: '1', name: ['Première victoire', 'First win'], tone: 'green' },
      { n: 10, short: '10', name: ['Vainqueur', 'Winner'], tone: 'blue' },
      { n: 25, short: '25', name: ['Champion', 'Champion'], tone: 'purple' },
      { n: 50, short: '50', name: ['Dominateur', 'Dominator'], tone: 'gold' },
      { n: 100, short: '100', name: ['Intouchable', 'Untouchable'], tone: 'red' },
      { n: 250, short: '250', name: ['Légende des courses', 'Racing legend'], tone: 'world' },
    ] },
    { kind: 'cup', stat: 'tournaments', unit: 1, icon: CUP, title: ['Tournois gagnés', 'Tournaments won'], tiers: [
      { n: 1, short: '1', name: ['Premier trophée', 'First trophy'], tone: 'green' },
      { n: 3, short: '3', name: ['Compétiteur', 'Competitor'], tone: 'blue' },
      { n: 5, short: '5', name: ['Chasseur de coupes', 'Cup hunter'], tone: 'purple' },
      { n: 10, short: '10', name: ['Collectionneur de trophées', 'Trophy collector'], tone: 'gold' },
      { n: 25, short: '25', name: ['Roi des tournois', 'Tournament king'], tone: 'red' },
      { n: 50, short: '50', name: ['Panthéon', 'Hall of fame'], tone: 'world' },
    ] },
    { kind: 'map', stat: null, count: () => officialDone, unit: 1, icon: PIN, title: ['Pistes officielles', 'Official tracks'], tiers: [
      { n: 10, short: '10', name: ['Explorateur', 'Explorer'], tone: 'green' },
      { n: 25, short: '25', name: ['Arpenteur', 'Surveyor'], tone: 'blue' },
      { n: 50, short: '50', name: ['Cartographe', 'Cartographer'], tone: 'purple' },
      { n: 75, short: '75', name: ['Connaisseur', 'Connoisseur'], tone: 'gold' },
      { n: 95, short: '95', name: ['Toutes les pistes', 'Every track'], tone: 'world' },   // the 87 of the game and the 8 of the mod (2.26)
    ] },
  ];
  // a family's count, all PCs together (the official tracks: the most the save showed, officialDone)
  const familyCount = f => (f.count ? f.count() : bestCount(f.stat));
  let officialDone = 0;
  const plural = (n, one, many) => (n > 1 ? many : one);
  const UNITS = { km: () => ' km', h: () => ' h', kmh: () => ' km/h', win: n => tr(plural(n, ' victoire', ' victoires'), plural(n, ' win', ' wins')),
    cup: n => tr(plural(n, ' tournoi', ' tournois'), plural(n, ' tournament', ' tournaments')), map: n => tr(plural(n, ' piste', ' pistes'), plural(n, ' track', ' tracks')) };
  const digitsOf = (family, n) => (family.kind === 'kmh' || (n < 10 && family.kind === 'h') ? 1 : 0);
  const countText = (family, n) => n.toLocaleString(french() ? 'fr-FR' : 'en-US', { maximumFractionDigits: digitsOf(family, n) }) + UNITS[family.kind](n);
  const doneText = (family, n) => ({
    km: tr(`${countText(family, n)} parcourus`, `${countText(family, n)} driven`),
    h: tr(`${countText(family, n)} au volant`, `${countText(family, n)} at the wheel`),
    kmh: tr(`${countText(family, n)} atteints`, `${countText(family, n)} reached`),
    win: tr(`${countText(family, n)} en multijoueur`, `${countText(family, n)} online`),
    cup: tr(`${countText(family, n)} gagné${plural(n, '', 's')}`, `${countText(family, n)} won`),
    map: tr(`${countText(family, n)} officielle${plural(n, '', 's')} bouclée${plural(n, '', 's')}`, `${countText(family, n)} finished`),
  })[family.kind];
  const goalText = (family, n) => ({
    km: tr(`Parcourir ${countText(family, n)}`, `Drive ${countText(family, n)}`),
    h: tr(`Rouler ${countText(family, n)}`, `Drive for ${countText(family, n)}`),
    kmh: tr(`Atteindre ${countText(family, n)}`, `Reach ${countText(family, n)}`),
    win: tr(`Gagner ${n} course${plural(n, '', 's')} en multijoueur`, `Win ${n} multiplayer race${plural(n, '', 's')}`),
    cup: tr(`Gagner ${n} tournoi${plural(n, '', 's')}`, `Win ${n} tournament${plural(n, '', 's')}`),
    map: tr(`Boucler ${n} pistes officielles`, `Finish ${n} official tracks`),
  })[family.kind];
  const earnedCounted = () => COUNTED_BADGES.flatMap(f => { const best = familyCount(f); return f.tiers.filter(t => best >= t.n * f.unit).map(t => f.kind + ':' + t.n); });
  const trackName = id => MOD_TRACKS.find(t => t.id === id)?.name || tr('un circuit du mod', 'a mod circuit');
  function badgeInfo(id) {
    if (id === 'creator') return { label: tr('Co-créateur de GoofyTrack', 'GoofyTrack co-creator') };
    if (id === 'vip') return { label: tr('VIP de GoofyTrack', 'GoofyTrack VIP') };
    for (const family of COUNTED_BADGES) {
      const tier = family.tiers.find(t => family.kind + ':' + t.n === id);
      if (tier) return { label: tr(tier.name[0], tier.name[1]) + ' · ' + countText(family, tier.n), name: tr(tier.name[0], tier.name[1]), tier, family };
    }
    const podium = /^p([123]):(.+)$/.exec(typeof id === 'string' ? id : '');
    if (podium) {
      const place = 'P' + podium[1], track = MOD_TRACKS.find(t => t.id === podium[2]);
      return { label: tr(place + ' de ', place + ' at ') + trackName(podium[2]), place, outline: track?.outline || null };
    }
    return null;
  }
  // the badges this player owns: the server's last word (the check mark alone, before it knew of badges), and the
  // counted badges this PC has seen won, before the server hears of them
  // (the P1, P2, P3 badges: only on the circuits of PODIUM_TRACKS, the server's word, while the place is held)
  const PODIUM_BADGE = /^p[123]:/;
  // the circuits of the mod whose podium gives a P1, P2 or P3 badge: all but Montbéliard (server/accounts.js,
  // PODIUM_TRACKS there, by id)
  const PODIUM_TRACK_NAMES = ['Killer Loop', 'Monaco GP', 'Forest Speedway', 'Strasbourg', 'Goofy Coaster', 'Dijon', 'Spa-Francorchamps'];
  const PODIUM_TRACKS = PODIUM_TRACK_NAMES.map(name => MOD_TRACKS.find(t => t.name === name)).filter(Boolean);
  const podiumBadgeOk = b => !PODIUM_BADGE.test(b) || PODIUM_TRACKS.some(t => t.id === b.slice(3));
  const ownedBadges = () => {
    if (account == null) return [];
    const server = Array.isArray(account.badges) ? account.badges : account.verified === 'creator' ? ['creator'] : [];
    return [...new Set([...server.filter(podiumBadgeOk), ...earnedCounted()])];
  };
  // what opens the frames: the badges, and the podiums on the mod's circuits (p1, p2, p3)
  const frameKeys = () => [...ownedBadges(), ...(account != null && Array.isArray(account.places) ? account.places : [])];
  // The statuses (2.26): co-creator (the check mark) and VIP (the emblem, and a violet ring: pickedFrame) are no longer
  // badges: always shown next to the name, for everybody to see, they take none of the two badge places
  const STATUS = ['creator', 'vip'];
  const shownBadges = ids => ids.filter(b => !STATUS.includes(b));
  const statusOfSelf = () => {
    const owned = ownedBadges();
    return { creator: owned.includes('creator') || account?.verified === 'creator', vip: owned.includes('vip') };
  };
  // another player's: what the server says (verified, vip), or a VIP badge an older server still sends
  const statusOfPlayer = v => ({ creator: v?.verified === 'creator', vip: v?.vip === true || (Array.isArray(v?.badges) && v.badges.includes('vip')) });
  // the marks, and the VIP's name outlined in violet (apx-vip-name)
  function statusMarks(parent, status) {
    badgeMarks(parent, STATUS.filter(id => status?.[id]));
    parent.classList.toggle('apx-vip-name', !!status?.vip);
  }
  // A player's statuses by account number (the rooms' player lists and name tags, apex-room.js): from their card,
  // kept 5 minutes; your own at once
  const STATUS_KEEP = 5 * 60 * 1000;
  const statuses = new Map();          // account number -> { time, status, promise }
  function statusFetch(id) {
    if (!(Number.isSafeInteger(id) && id > 0)) return Promise.resolve(null);
    if (account != null && id === account.id) return Promise.resolve(statusOfSelf());
    const known = statuses.get(id);
    if (known && Date.now() - known.time < STATUS_KEEP) return known.promise;
    const entry = { time: Date.now(), status: known?.status ?? null };
    entry.promise = fetchPlayer(id).then(p => (entry.status = p ? statusOfPlayer(p) : entry.status));
    statuses.set(id, entry);
    return entry.promise;
  }
  // what is known now (null: not yet, asked meanwhile)
  function cachedStatus(id) {
    if (account != null && id === account.id) return statusOfSelf();
    statusFetch(id);
    return statuses.get(id)?.status ?? null;
  }
  // the marks next to a name drawn by the game or a room, once the status is known
  function markName(element, id) {
    const apply = s => {
      if (s == null || !element.isConnected && element.parentNode == null) return;
      if (element.querySelector(':scope > .verified') == null) statusMarks(element, s);
    };
    const now = cachedStatus(id);
    if (now != null) apply(now);
    else statusFetch(id).then(apply);
  }
  // a name's marks: its statuses, then the badges picked
  function nameMarks(parent, status, badges) {
    statusMarks(parent, status);   // first, so the badges come after them
    badgeMarks(parent, shownBadges(badges));
  }
  // those picked and still owned (none by default)
  function pickedBadges() {
    const owned = shownBadges(ownedBadges()), picked = readJson(BADGES_KEY);
    return (Array.isArray(picked) ? picked : []).filter(b => owned.includes(b)).slice(0, MAX_BADGES);
  }
  // another player's: those the server shows, or the check mark of an older server
  const badgesOfPlayer = v => (Array.isArray(v?.badges) ? v.badges : v?.verified === 'creator' ? ['creator'] : []);
  function badgeMarks(parent, ids) {
    for (const id of ids.slice(0, MAX_BADGES)) {
      const info = badgeInfo(id);
      if (info == null) continue;
      if (id === 'creator' || id === 'vip') {
        const mark = el(parent, 'span', id === 'vip' ? 'verified vip' : 'verified');
        mark.innerHTML = id === 'vip' ? VIP_MARK : CHECK;
        mark.title = info.label;
        continue;
      }
      // a count: its icon (a road, a stopwatch) and the number, in the tier's colour
      if (info.tier) {
        const pill = el(parent, 'span', 'badge-km ' + info.tier.tone);
        pill.innerHTML = info.family.icon;
        el(pill, 'b', null, info.tier.short);
        pill.title = info.label;
        continue;
      }
      // a gold, silver or bronze button: the circuit's outline (track_outlines.js) and the place
      const pill = el(parent, 'span', 'badge-podium ' + info.place.toLowerCase());
      if (info.outline) {
        const svg = pill.appendChild(document.createElementNS('http://www.w3.org/2000/svg', 'svg'));
        svg.setAttribute('viewBox', '0 0 24 24');
        svg.setAttribute('aria-hidden', 'true');
        const line = svg.appendChild(document.createElementNS('http://www.w3.org/2000/svg', 'path'));
        line.setAttribute('d', info.outline);
      }
      el(pill, 'b', null, info.place);
      pill.title = info.label;
    }
  }
  // ---------------------------------------------------------------- badge won
  // A counted badge just won is announced once, at the top of the screen, even in a race. Those announced are kept
  // (synced): another PC of the account does not announce them again. A click on the notice opens the Badges tab.
  const SEEN_KEY = 'goofytrack.badgesSeen';
  // the TGV badge seen before vmax came from the old topKmh: forgotten once on each PC, announced again when reached
  const SEEN_VMAX_KEY = 'goofytrack.badgesSeenVmax';   // done on this PC (not synced)
  if (get(SEEN_VMAX_KEY) == null) {
    const seen = readJson(SEEN_KEY);
    if (Array.isArray(seen) && seen.includes('kmh:574.8')) try { storage.setItem(SEEN_KEY, JSON.stringify(seen.filter(id => id !== 'kmh:574.8'))); } catch (e) { /* storage full */ }   // watched: synced
    try { rawSet.call(storage, SEEN_VMAX_KEY, '1'); } catch (e) { /* storage full */ }
  }
  const ANNOUNCE_MS = 6500;
  let badgeToast = null, announcing = [];
  function checkCountedBadges() {
    const seen = readJson(SEEN_KEY), known = Array.isArray(seen) ? seen : [];
    const fresh = earnedCounted().filter(id => !known.includes(id));
    if (!fresh.length) return;
    try { storage.setItem(SEEN_KEY, JSON.stringify([...known, ...fresh])); } catch (e) { /* storage full */ }
    // several of a family at once (counts from before this version): its highest; one family after the other
    for (const family of COUNTED_BADGES) {
      const mine = fresh.filter(id => id.startsWith(family.kind + ':'));
      if (mine.length) announcing.push(mine[mine.length - 1]);
    }
    if (badgeToast == null) announceBadge(announcing.shift());
    scheduleBadge();
    if (account != null) sendPresence();           // the server and the friends hear of it now
  }
  // a badge the team gives (VIP_IDS of the server): announced the same way, once, when the server first says it
  // (the next presence after the game starts, the server having been changed meanwhile)
  const GIVEN_BADGES = ['vip'];
  function checkGivenBadges(owned) {
    const seen = readJson(SEEN_KEY), known = Array.isArray(seen) ? seen : [];
    const fresh = (owned || []).filter(id => GIVEN_BADGES.includes(id) && !known.includes(id));
    if (!fresh.length) return;
    try { storage.setItem(SEEN_KEY, JSON.stringify([...known, ...fresh])); } catch (e) { /* storage full */ }   // watched: synced
    announcing.push(...fresh);
    if (badgeToast == null) announceBadge(announcing.shift());
    scheduleBadge();
  }
  function announceBadge(id) {
    const info = badgeInfo(id);
    if (info == null) return;
    badgeToast?.remove();
    const toast = badgeToast = document.createElement('div');
    toast.className = 'apex-badge-toast';
    toast.setAttribute('role', 'status');
    badgeMarks(el(toast, 'div', 'mark'), [id]);
    const text = el(toast, 'div', 'text');
    const given = STATUS.includes(id);
    el(text, 'div', 'title', given ? tr('Nouveau statut !', 'New status!') : tr('Nouveau badge !', 'New badge!'));
    el(text, 'div', 'name', info.name ?? info.label);
    if (given) el(text, 'div', 'sub', tr('Offert par l\'équipe GoofyTrack : affiché d\'office à côté de votre nom', 'Given by the GoofyTrack team: always shown next to your name'));
    const done = info.tier ? doneText(info.family, info.tier.n) : null;
    if (info.tier) el(text, 'div', 'sub', account != null
      ? tr(`${done} : mettez-le sur votre profil`, `${done}: put it on your profile`)
      : tr(`${done} : connectez-vous à un compte pour l'afficher`, `${done}: log in to an account to show it`));
    // the next one waiting, once this one is gone
    const dismiss = () => {
      toast.remove();
      if (badgeToast !== toast) return;
      badgeToast = null;
      if (announcing.length) announceBadge(announcing.shift());
    };
    toast.addEventListener('click', () => {
      announcing = [];
      dismiss();
      if (homeReady()) { close(); tab = 'badges'; open(); }
    });
    document.getElementById('ui')?.appendChild(toast);
    setTimeout(() => toast.classList.add('gone'), ANNOUNCE_MS);
    setTimeout(dismiss, ANNOUNCE_MS + 600);
  }

  // ---------------------------------------------------------------- profile frame
  // The ring around the car (home screen, cards, friends list): a colour anyone picks, or a frame won with a badge,
  // shown while the badge is owned (server/accounts.js checks the same: FRAMES there). Others see it through the presence.
  const FRAME_KEY = 'goofytrack.frame';       // id of the frame picked (synced)
  const metal = (a, b, c) => `linear-gradient(160deg, ${a} 0%, ${b} 45%, ${c} 100%)`;
  const FRAMES = [
    { id: 'red', label: ['Rouge', 'Red'], ring: '#e00a14' },
    { id: 'white', label: ['Blanc', 'White'], ring: '#f3f5f8' },
    { id: 'orange', label: ['Orange', 'Orange'], ring: '#ff8a1f' },
    { id: 'blue', label: ['Bleu', 'Blue'], ring: '#2f7bff' },
    { id: 'green', label: ['Vert', 'Green'], ring: '#2bb673' },
    { id: 'purple', label: ['Violet', 'Purple'], ring: '#9b5cff' },
    { id: 'pink', label: ['Rose', 'Pink'], ring: '#ff5fa8' },
    // won: a podium on a circuit of the mod (bronze for any, silver for P2 or P1, gold for P1), the creators', the VIPs'
    { id: 'bronze', label: ['Bronze', 'Bronze'], ring: metal('#f6cfa6', '#cd8540', '#8c4f1c'), needs: ['p1', 'p2', 'p3'],
      hint: ['Gagné en montant sur le podium (top 3) du classement d\'un circuit du mod', 'Won with a podium (top 3) on a mod circuit\'s board'] },
    { id: 'silver', label: ['Argent', 'Silver'], ring: metal('#ffffff', '#cdd3dc', '#8b95a3'), needs: ['p1', 'p2'],
      hint: ['Gagné en étant P1 ou P2 du classement d\'un circuit du mod', 'Won by being P1 or P2 on a mod circuit\'s board'] },
    { id: 'gold', label: ['Or', 'Gold'], ring: metal('#ffe58a', '#f2c230', '#c48f0a'), needs: ['p1'], glow: 'gold',
      hint: ['Gagné en étant P1 du classement d\'un circuit du mod', 'Won by being P1 on a mod circuit\'s board'] },
    { id: 'creator', label: ['Créateur', 'Creator'], ring: 'conic-gradient(from 200deg, #f7c21a, #e00a14, #f7c21a, #e00a14, #f7c21a)', needs: ['creator'], glow: 'gold',
      hint: ['Réservé aux co-créateurs de GoofyTrack', 'For the GoofyTrack co-creators'] },
    { id: 'vip', label: ['VIP', 'VIP'], ring: metal('#6a3dff', '#b45cff', '#ff5fa8'), needs: ['vip'], glow: 'vip',
      hint: ['Réservé aux VIP de GoofyTrack', 'For the GoofyTrack VIPs'] },
  ];
  const frameLabel = f => tr(f.label[0], f.label[1]);
  const frameAllowed = (f, owned) => !f.needs || owned.some(b => f.needs.includes(String(b).split(':')[0]));
  // the frame picked, if still allowed (else the default: red, violet for a VIP, 2.26); another player's comes checked
  // by the server
  const VIP_FRAME = () => FRAMES.find(f => f.id === 'vip');
  const pickedFrame = (id = get(FRAME_KEY)) => FRAMES.find(f => f.id === id && frameAllowed(f, frameKeys())) || (statusOfSelf().vip ? VIP_FRAME() : FRAMES[0]);
  const frameById = id => FRAMES.find(f => f.id === id) || FRAMES[0];
  const frameOfPlayer = v => (v?.frame ? frameById(v.frame) : statusOfPlayer(v).vip ? VIP_FRAME() : FRAMES[0]);
  // the card's border (2.30): only a frame picked (or a VIP's); none picked, a plain border. Red is the frame every
  // profile had before frames could be picked (and is still saved as the default): it counts as none
  const cardFrameOfSelf = () => { const f = FRAMES.find(x => x.id === get(FRAME_KEY) && x.id !== 'red' && frameAllowed(x, frameKeys())); return f || (statusOfSelf().vip ? VIP_FRAME() : null); };
  const cardFrameOfPlayer = v => (v?.frame && v.frame !== 'red' ? frameById(v.frame) : statusOfPlayer(v).vip ? VIP_FRAME() : null);
  function paintFrame(img, f) {
    img.style.setProperty('--apx-frame', f.ring.startsWith('#') ? `linear-gradient(${f.ring}, ${f.ring})` : f.ring);
    img.classList.add('framed');
    img.classList.toggle('glow-gold', f.glow === 'gold');
    img.classList.toggle('glow-vip', f.glow === 'vip');
  }

  // the account's state, in a few words: [text, kind]
  const accountState = () => (account == null ? [tr('Se connecter', 'Log in'), 'out']
    : syncing ? [tr('Synchronisation…', 'Syncing…'), 'busy']
    : lastError ? [tr('Hors ligne', 'Offline'), 'offline']
    : [tr('Synchronisé', 'Synced'), 'ok']);

  // ---------------------------------------------------------------- badge (home screen, top left)
  function addBadge() {
    const menu = document.querySelector('#ui .menu-ui');
    if (menu == null || menu.querySelector('.apex-profile') != null) return;   // it may sit in the home's top bar (apex-home.js)
    // a div, not a button: the theme paints the last button of the home screen in the accent colour
    const badge = document.createElement('div');
    badge.className = 'apex-profile';
    badge.setAttribute('role', 'button');
    badge.tabIndex = 0;
    badge.addEventListener('keydown', event => { if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); open(); } });
    const car = el(badge, 'img', 'car');
    car.src = 'images/car_thumbnail_placeholder.png';
    car.draggable = false;
    const text = el(badge, 'div', 'text');
    el(text, 'div', 'name');
    el(text, 'div', 'status');
    badge.addEventListener('click', open);
    menu.appendChild(badge);
    updateBadge();
  }

  const homeReady = () => document.querySelector('#ui .menu-ui:not(.loading-screen) > .main-buttons-container:not(.hidden)') != null;
  let badgeTimer = null;
  function scheduleBadge() {
    clearTimeout(badgeTimer);
    badgeTimer = setTimeout(updateBadge, 50);
  }
  function updateBadge() {
    const p = currentProfile(), [state, kind] = accountState();
    for (const badge of document.querySelectorAll('#ui .apex-profile')) {
      // the game's car models are ready once the home screen's buttons are shown
      if (p && homeReady()) showCar(badge.querySelector('.car'), p.carStyle);
      paintFrame(badge.querySelector('.car'), pickedFrame());
      const name = badge.querySelector('.name');
      name.textContent = '';
      flag(name, p?.countryCode);
      el(name, 'span', null, p ? p.nickname : tr('Profil', 'Profile'));
      nameMarks(name, statusOfSelf(), pickedBadges());
      const status = badge.querySelector('.status');
      status.textContent = account && kind === 'ok' ? account.name + (account.id ? ' · ' + idText(account.id) : '') : state;
      status.className = 'status ' + kind;
      badge.classList.toggle('requests', account != null && social.requests > 0);   // friend requests waiting
      badge.title = account ? tr('Compte ', 'Account ') + account.name + ' · ' + state : tr('Aucun compte sur ce PC', 'No account on this PC');
    }
  }

  // ---------------------------------------------------------------- stats
  // a grid's tiles: label, value and its unit
  const statTile = grid => (label, value, sub) => {
    const t = el(grid, 'div', 'stat');
    el(t, 'div', 'label', label);
    const v = el(t, 'div', 'value', value);
    if (sub != null) el(v, 'span', 'sub', sub);
    return t;
  };
  function fill(t, value, sub) {
    const v = t.querySelector('.value');
    v.textContent = value;
    if (sub) el(v, 'span', 'sub', sub);
  }
  const number = (n, digits = n < 100 ? 1 : 0) => n.toLocaleString(french() ? 'fr-FR' : 'en-US', { maximumFractionDigits: digits });
  const percent = (n, of) => (of > 0 ? Math.round(n / of * 100) + ' %' : null);
  const duration = seconds => {
    const m = Math.floor(seconds / 60), h = Math.floor(m / 60);
    return h > 0 ? [String(h), 'h ' + String(m % 60).padStart(2, '0')] : [String(m), 'min'];
  };

  // The Badges tab: every badge of the game, won or not, and how to win it. A click on one won puts it next to the
  // name, or takes it away (two at most: the one shown longest makes way).
  function renderBadgeWall(body) {
    const owned = ownedBadges(), picked = pickedBadges();
    const PLACES = ['p1', 'p2', 'p3'];
    const all = [...COUNTED_BADGES.flatMap(f => f.tiers.map(t => f.kind + ':' + t.n)), ...PODIUM_TRACKS.flatMap(t => PLACES.map(p => p + ':' + t.id))];
    if (account == null) el(body, 'p', 'hint', tr('Connectez-vous à un compte GoofyTrack pour gagner des badges et les afficher à côté de votre nom.', 'Log in to a GoofyTrack account to earn badges and show them next to your name.'));
    else {
      const head = el(body, 'div', 'badge-count');
      const line = el(head, 'p', 'state');
      line.append(tr('Badges gagnés : ', 'Badges won: '), Object.assign(document.createElement('strong'), { textContent: `${all.filter(id => owned.includes(id)).length} / ${all.length}` }));
      el(head, 'button', null, tr('Modifier mes badges', 'Edit my badges')).addEventListener('click', editBadges);
    }
    const pick = id => {
      const now = pickedBadges();
      const next = now.includes(id) ? now.filter(b => b !== id) : [...now, id].slice(-MAX_BADGES);
      try { storage.setItem(BADGES_KEY, JSON.stringify(next)); } catch (e) { /* storage full */ }   // watched: synced
      scheduleBadge();
      sendPresence();
      render();
    };
    // a badge: won and pickable (a button), or locked; on (shown on the profile) when picked
    const slot = (parent, id, className) => {
      const won = owned.includes(id), on = picked.includes(id);
      const b = el(parent, won ? 'button' : 'div', className + (won ? ' won' : ' locked') + (on ? ' selected' : ''));
      if (won) b.addEventListener('click', () => pick(id));
      return { b, won, on };
    };

    // the counted badges, a section per family, with a gauge up to each tier not won yet
    for (const family of COUNTED_BADGES) {
      const best = familyCount(family) / family.unit;
      el(body, 'h3', null, tr(family.title[0], family.title[1]));
      const wall = el(body, 'div', 'badge-wall');
      for (const t of family.tiers) {
        const id = family.kind + ':' + t.n, { b, won, on } = slot(wall, id, 'badge-tile');
        badgeMarks(el(b, 'div', 'mark'), [id]);
        const text = el(b, 'div', 'text');
        el(text, 'div', 'name', badgeInfo(id).name);
        el(text, 'div', 'how', goalText(family, t.n));
        if (!won) {
          el(el(text, 'div', 'progress'), 'span').style.width = Math.min(100, best / t.n * 100) + '%';
          el(text, 'div', 'how', `${number(best, digitsOf(family, best))} / ${countText(family, t.n)}`);
        }
        if (on) el(text, 'div', 'shown', tr('Sur votre profil', 'On your profile'));
      }
    }

    // the podiums: a line per circuit, its P1, P2 and P3 (kept while the place is held on the circuit's board)
    if (PODIUM_TRACKS.length) {
      el(body, 'h3', null, tr('Podiums des circuits', 'Circuit podiums'));
      el(body, 'p', 'hint', tr('Montez sur le podium du classement d\'un de ces circuits : le badge reste tant que vous gardez la place.',
        'Get on the podium of one of these circuits\' boards: the badge stays while you hold the place.'));
      const list = el(body, 'div', 'badge-circuits');
      for (const t of PODIUM_TRACKS) {
        const row = el(list, 'div', 'badge-circuit');
        el(row, 'div', 'name', t.name);
        for (const p of PLACES) {
          const id = p + ':' + t.id, { b } = slot(row, id, 'place');
          badgeMarks(b, [id]);
          b.title = badgeInfo(id).label;
        }
      }
    }

    // the statuses, not badges (2.26): shown by themselves next to the name
    const status = statusOfSelf(), mine = STATUS.filter(id => status[id]);
    if (!mine.length) return;
    el(body, 'h3', null, tr('Votre statut', 'Your status'));
    const wall = el(body, 'div', 'badge-wall');
    for (const id of mine) {
      const b = el(wall, 'div', 'badge-tile won status');
      badgeMarks(el(b, 'div', 'mark'), [id]);
      const text = el(b, 'div', 'text');
      el(text, 'div', 'name', badgeInfo(id).label);
      el(text, 'div', 'how', id === 'vip'
        ? tr('Affiché d\'office à côté de votre nom, avec un contour violet : il ne prend pas de place de badge', 'Always shown next to your name, with a violet ring: it takes no badge place')
        : tr('Affiché d\'office à côté de votre nom : il ne prend pas de place de badge', 'Always shown next to your name: it takes no badge place'));
    }
  }

  // The sections of stats, on one's own Stats tab (from the save) and on another player's card (what their game sent
  // with its presence: a count it did not send is a dash). circuits: how many; best: { position, trackId } or null,
  // another player's best place (their own Stats tab lists every board)
  function statSections(body, s, best) {
    const section = title => { el(body, 'h3', null, title); return statTile(el(body, 'div', 'stats')); };
    const known = n => typeof n === 'number' && Number.isFinite(n);
    const count = n => (known(n) ? String(n) : '—');

    if (known(s.metres)) {        // counted since 2.17, sent to the others since 2.20.2
      let tile = section(tr('Au volant', 'Driving'));
      tile(tr('Distance parcourue', 'Distance driven'), number(s.metres / 1000), 'km');
      tile(tr('Temps au volant', 'Time driving'), ...(known(s.seconds) ? duration(s.seconds) : ['—']));
      tile(tr('Vitesse moyenne', 'Average speed'), s.seconds > 0 ? number(s.timedMetres / s.seconds * 3.6, 0) : '—', s.seconds > 0 ? 'km/h' : null);
      tile(tr('Vitesse max', 'Top speed'), s.topKmh > 0 ? number(s.topKmh, 0) : '—', s.topKmh > 0 ? 'km/h' : null);
      tile(tr('Arrivées', 'Finishes'), count(s.finishes)).title = tr('Passages de la ligne d\'arrivée, en solo comme en ligne', 'Finish line crossings, solo or online');

      tile = section(tr('Mode Course en multijoueur', 'Multiplayer race mode'));
      tile(tr('Courses terminées', 'Races finished'), count(s.races));
      tile(tr('Victoires', 'Wins'), count(s.wins), percent(s.wins, s.races));
      tile(tr('Podiums', 'Podiums'), count(s.podiums), percent(s.podiums, s.races));
      tile(tr('Place moyenne', 'Average place'), s.races > 0 ? 'P' + number(s.places / s.races, 1) : '—');

      // Grand Prix and Endurance, between players or in a special tournament: four sections (counted since 2.26)
      const events = [
        [tr('Course : Grand Prix', 'Race: Grand Prix'), s.gps, s.gpWins,
          tr('Grands Prix entre joueurs terminés sur Forest Speedway ou Monaco GP (comptés depuis la 2.26)', 'Grands Prix between players finished on Forest Speedway or Monaco GP (counted since 2.26)')],
        [tr('Course : Endurance', 'Race: Endurance'), s.ends, s.endWins,
          tr('Endurances entre joueurs terminées (comptées depuis la 2.26)', 'Endurance races between players finished (counted since 2.26)')],
        [tr('Tournoi : Grand Prix', 'Tournament: Grand Prix'), s.tGps, s.tGpWins,
          tr('Grands Prix des tournois spéciaux terminés (comptés depuis la 2.26)', 'Special tournaments\' Grands Prix finished (counted since 2.26)')],
        [tr('Tournoi : Endurance', 'Tournament: Endurance'), s.tEnds, s.tEndWins,
          tr('Endurances des tournois spéciaux terminées (comptées depuis la 2.26)', 'Special tournaments\' endurance races finished (counted since 2.26)')],
      ];
      for (const [title, played, won, about] of events) {
        tile = section(title);
        tile(tr('Joués', 'Played'), count(played)).title = about;
        tile(tr('Gagnés', 'Won'), count(won), percent(won, played));
      }

      tile = section(tr('Tous les tournois', 'All tournaments'));
      tile(tr('Tournois joués', 'Tournaments played'), count(s.entered)).title = tr('Tournois spéciaux Grand Prix et Endurance terminés, tournois chrono avec un temps (comptés depuis la 2.26)', 'Special Grand Prix and Endurance tournaments finished, time trial tournaments with a time (counted since 2.26)');
      tile(tr('Tournois gagnés', 'Tournaments won'), count(s.tournaments)).title = tr('Tournois chrono, Grand Prix et Endurance (le badge Coupe)', 'Time trial, Grand Prix and Endurance tournaments (the Cup badge)');
    }

    const tile = section(tr('Pistes', 'Tracks'));
    if (best !== undefined) tile(tr('Meilleure place', 'Best place'), best ? 'P' + best.position : '—', best ? MOD_TRACKS.find(t => t.id === best.trackId)?.name : null);
    if (known(s.official) || best === undefined) {
      tile(tr('Pistes officielles', 'Official tracks'), `${count(s.official)} / ${OFFICIAL_TRACKS.length}`).title = tr('Bouclées au moins une fois', 'Finished at least once');
    }
    tile(tr('Pistes avec un record', 'Tracks with a record'), count(s.tracks));
    tile(tr('Pistes perso', 'Custom tracks'), count(s.custom));
  }

  // The Stats tab of one's own card: everything the save and the counts know, in sections
  function renderStats(body, p) {
    const wait = el(body, 'p', 'hint', '…');
    profileStats(p).then(s => {
      if (!body.isConnected) return;
      wait.remove();
      statSections(body, { ...s, circuits: s.circuits.length });
      madeList(body, account?.name);
    });
  }

  // ---------------------------------------------------------------- profile card
  let mode = 'login', tab = 'profile';
  let viewing = null;            // another player's card, shown instead of the profile (a track's author, a friend)
  let viewingFrom = null;        // 'friends': the card has a way back to the friends list
  let editing = false;           // the profile editor, shown instead of the profile
  let securing = null;           // the account's security (password, recovery code), shown instead: { code } just made
  // the card drawn again; its height eased from the old one to the new (Profil, Badges, Stats, Amis are not as tall)
  function render() {
    const panel = overlay?.querySelector('.panel');
    if (panel == null) return renderNow();
    const before = panel.getBoundingClientRect().height;
    renderNow();
    if (overlay == null || !panel.isConnected || before === 0 || overlay.classList.contains('docked')) return;
    panel.style.transition = 'none';
    panel.style.height = '';
    const after = panel.getBoundingClientRect().height;
    if (Math.abs(after - before) < 2) return;
    panel.style.height = before + 'px';
    void panel.offsetHeight;
    panel.style.transition = 'height 0.28s cubic-bezier(0.2, 0.8, 0.2, 1)';
    panel.style.height = after + 'px';
    clearTimeout(panel.apexEase);
    panel.apexEase = setTimeout(() => { panel.style.height = ''; panel.style.transition = ''; }, 320);
  }
  // the player's frame as the card's border too (the creator's, the VIP's…): their card wears it
  function paintCard(panel, f) {
    if (f == null) { panel.classList.remove('framed', 'glow-gold', 'glow-vip'); panel.style.removeProperty('--apx-frame'); return; }
    paintFrame(panel, f);
  }
  function renderNow() {
    if (overlay == null) return;
    const panel = overlay.querySelector('.panel');
    panel.textContent = '';
    paintCard(panel, null);
    if (required) return renderRequired(panel);
    if (viewing) return renderPlayer(panel, viewing);
    if (editing) return renderEditor(panel);
    if (securing) return renderSecurity(panel);
    overlay.dataset.view = account != null ? 'account' : 'login';
    const p = currentProfile();

    const header = el(panel, 'div', 'header');
    const car = el(header, 'img', 'car');
    car.src = 'images/car_thumbnail_placeholder.png';
    car.draggable = false;
    if (p) showCar(car, p.carStyle);
    paintFrame(car, pickedFrame());
    paintCard(panel, cardFrameOfSelf());
    const who = el(header, 'div', 'who');
    const title = el(who, 'h2');
    el(title, 'span', null, p ? p.nickname : tr('Profil', 'Profile'));
    nameMarks(title, statusOfSelf(), pickedBadges());
    const country = el(who, 'div', 'country');
    if (p?.countryCode) { flag(country, p.countryCode); el(country, 'span', null, countryName(p.countryCode)); }
    else el(country, 'span', null, tr('Pays non choisi', 'No country set'));
    if (account?.id) {
      // the number friends add you by: a click copies it
      const chip = el(who, 'button', 'player-id', idText(account.id));
      chip.title = tr('Votre numéro de joueur : cliquez pour le copier', 'Your player number: click to copy it');
      chip.addEventListener('click', () => {
        navigator.clipboard?.writeText(idText(account.id)).then(() => { chip.textContent = tr('Copié', 'Copied'); setTimeout(() => { chip.textContent = idText(account.id); }, 1200); }, () => {});
      });
    }
    const closeButton = el(header, 'button', 'close', '✕');
    closeButton.title = tr('Fermer', 'Close');
    closeButton.addEventListener('click', close);

    if (tab === 'stats' && !p) tab = 'profile';
    const tabs = el(panel, 'div', 'card-tabs');
    for (const [t, label] of [['profile', tr('Profil', 'Profile')], ['badges', tr('Badges', 'Badges')], ...(p ? [['stats', tr('Stats', 'Stats')]] : []), ['friends', tr('Amis', 'Friends')]]) {
      const button = el(tabs, 'button', t === tab ? 'active' : null, label);
      if (t === 'friends' && account && social.requests > 0) el(button, 'span', 'count', String(social.requests));
      button.addEventListener('click', () => { tab = t; render(); });
    }

    const body = el(panel, 'div', 'body');
    if (tab === 'friends') return renderFriends(body);
    if (tab === 'stats') return renderStats(body, p);
    if (tab === 'badges') return renderBadgeWall(body);
    if (p) {
      const tile = statTile(el(body, 'div', 'stats'));
      const tiles = {
        place: tile(tr('Meilleure place', 'Best place'), '…'),
        official: tile(tr('Pistes officielles', 'Official tracks'), '…'),
        distance: tile(tr('Distance parcourue', 'Distance driven'), '…'),
        wins: tile(tr('Courses gagnées', 'Races won'), '…'),
      };
      profileStats(p).then(s => {
        fill(tiles.official, `${s.official} / ${OFFICIAL_TRACKS.length}`);
        tiles.official.title = tr('Pistes officielles bouclées au moins une fois, circuits du mod compris', 'Official tracks finished at least once, the mod\'s circuits included');
        fill(tiles.distance, number(s.metres / 1000), 'km');
        tiles.distance.title = tr('Comptée depuis la version 2.17, sur tous vos PC', 'Counted since version 2.17, on all your PCs');
        fill(tiles.wins, String(s.wins));
        tiles.wins.title = tr(`Mode Course en multijoueur : ${s.races} course${s.races > 1 ? 's' : ''} terminée${s.races > 1 ? 's' : ''} contre d'autres joueurs`,
          `Race mode in multiplayer: ${s.races} race${s.races === 1 ? '' : 's'} finished against other players`);
        tiles.place.title = tr('Sur les classements en ligne des circuits du mod', 'On the online boards of the mod\'s circuits');
        if (!s.circuits.length) return fill(tiles.place, '—');
        bestPlace(s.hashes, s.circuits).then(best => fill(tiles.place, best ? 'P' + best.position : '—', best ? best.name : null));
      });
    }

    if (account != null) {
      const row = el(body, 'div', 'row');
      el(row, 'button', null, tr('Modifier le profil', 'Edit profile')).addEventListener('click', editProfile);
      el(row, 'button', null, tr('Modifier mes badges', 'Edit my badges')).addEventListener('click', editBadges);
      const now = el(row, 'button', null, tr('Synchroniser', 'Sync now'));
      now.disabled = !!syncing;
      now.addEventListener('click', () => { sync().catch(() => {}); render(); });
      const security = el(row, 'button', account.recovery ? null : 'warn', tr('Sécurité', 'Security'));
      security.addEventListener('click', () => { securing = {}; render(); });
      el(row, 'button', null, tr('Se déconnecter', 'Log out')).addEventListener('click', () => logOut().then(() => { render(); checkRequired(); }));
      if (!account.recovery) el(body, 'p', 'hint warn', tr('Pas encore de code de secours : sans lui, un mot de passe oublié ne se remplace pas. Créez-le dans Sécurité.',
        'No recovery code yet: without it, a forgotten password cannot be replaced. Make one in Security.'));
      const [state, kind] = accountState();
      const line = el(body, 'p', 'state account-line ' + kind);
      line.title = tr('Profils, records et fantômes, pistes perso et réglages suivent ce compte sur chaque PC où vous vous connectez.',
        'Profiles, records and ghosts, custom tracks and settings follow this account on every PC you log in on.');
      line.append(tr('Compte ', 'Account '), Object.assign(document.createElement('strong'), { textContent: account.name }), ' · ',
        syncing || lastError || lastSync == null ? (lastError || state) : tr('synchronisé ', 'synced ') + ago(lastSync));
      return;
    }

    const row = el(body, 'div', 'row');
    el(row, 'button', null, tr('Modifier le profil', 'Edit profile')).addEventListener('click', editProfile);
    el(body, 'h3', null, tr('Compte GoofyTrack', 'GoofyTrack account'));
    el(body, 'p', 'hint', tr('Connectez-vous pour retrouver vos profils, records, pistes perso et réglages sur tous vos PC.',
      'Log in to find your profiles, records, custom tracks and settings on all your PCs.'));
    loginForm(body);
  }

  // the login, account creation and recovery forms, on the card and on the required screen; unreachable: called when
  // the server cannot be reached (asleep, no internet)
  function loginForm(body, unreachable = null) {
    const modes = el(body, 'div', 'tabs');
    for (const [m, label] of [['login', tr('Se connecter', 'Log in')], ['create', tr('Créer un compte', 'Create an account')]]) {
      const button = el(modes, 'button', m === mode ? 'active' : null, label);
      button.addEventListener('click', () => { mode = m; render(); });
    }
    if (mode === 'recover') return renderRecover(body);
    const form = el(body, 'form');
    const field = (label, type, autocomplete) => {
      const l = el(form, 'label', null, label);
      const input = el(l, 'input');
      Object.assign(input, { type, autocomplete, spellcheck: false, required: true });
      return input;
    };
    // a new account: the name shown (the profile's, in the leaderboards and the rooms, which can change), then the
    // account's ID (to log in, and shown under the name with the account's number; it does not change)
    let display = null;
    if (mode === 'create') {
      display = field(tr('Nom affiché', 'Display name'), 'text', 'nickname');
      display.maxLength = 32;
      const now = currentProfile()?.nickname;
      if (!anonymousName(now)) display.value = now;
      el(form, 'p', 'hint', tr('Celui qu\'on voit dans les classements et en multijoueur. Vous pourrez le changer.',
        'The one shown in the leaderboards and in multiplayer. You can change it later.'));
    }
    const name = field(tr('Identifiant', 'Account ID'), 'text', 'username');
    name.maxLength = 20;
    const password = field(tr('Mot de passe', 'Password'), 'password', mode === 'create' ? 'new-password' : 'current-password');
    const confirm = mode === 'create' ? field(tr('Confirmer le mot de passe', 'Confirm password'), 'password', 'new-password') : null;
    el(form, 'p', 'hint', mode === 'create'
      ? tr('Identifiant : 3 à 20 lettres, chiffres, - _ ou point. Il sert à vous connecter, s\'affiche sous votre nom avec votre numéro (#0001) et ne change pas. La sauvegarde est chiffrée avec votre mot de passe : créez ensuite un code de secours (Sécurité) pour pouvoir le remplacer si vous l\'oubliez.',
        'Account ID: 3 to 20 letters, digits, - _ or dot. It logs you in, shows under your name with your number (#0001) and does not change. The save is encrypted with your password: then make a recovery code (Security) to replace it if you forget it.')
      : tr('Vos records, profils, pistes perso et réglages de ce PC sont fusionnés avec ceux du compte : rien n\'est perdu.',
        'This PC\'s records, profiles, custom tracks and settings are merged with the account\'s: nothing is lost.'));
    const status = el(form, 'p', 'state');
    const submit = el(form, 'button', 'primary', mode === 'create' ? tr('Créer le compte', 'Create account') : tr('Se connecter', 'Log in'));
    submit.type = 'submit';
    if (mode === 'login') {
      const forgot = el(form, 'button', 'link', tr('Mot de passe oublié ?', 'Forgot your password?'));
      forgot.type = 'button';
      forgot.addEventListener('click', () => { mode = 'recover'; render(); });
    }
    form.addEventListener('submit', event => {
      event.preventDefault();
      status.classList.remove('error');
      const shown = display ? display.value.trim() : null;
      if (display && anonymousName(shown)) { status.classList.add('error'); status.textContent = tr('Choisissez un vrai nom affiché, pas « Anonymous ».', 'Pick a real display name, not "Anonymous".'); return; }
      if (display && new TextEncoder().encode(shown).length >= 50) { status.classList.add('error'); status.textContent = tr('Nom affiché trop long.', 'Display name too long.'); return; }
      if (!/^[\p{L}\p{N}_.-]{3,20}$/u.test(name.value.trim())) { status.classList.add('error'); status.textContent = tr('Identifiant : 3 à 20 lettres, chiffres, - _ ou point.', 'Account ID: 3 to 20 letters, digits, - _ or dot.'); return; }
      if (mode === 'create' && anonymousName(name.value)) { status.classList.add('error'); status.textContent = tr('Choisissez un vrai identifiant, pas « Anonymous ».', 'Pick a real account ID, not "Anonymous".'); return; }
      if (mode === 'create' && password.value.length < 8) { status.classList.add('error'); status.textContent = tr('Mot de passe : 8 caractères au moins.', 'Password: 8 characters at least.'); return; }
      if (confirm && confirm.value !== password.value) { status.classList.add('error'); status.textContent = tr('Les mots de passe ne correspondent pas.', 'The passwords do not match.'); return; }
      submit.disabled = true;
      status.textContent = tr('Connexion… (le serveur peut mettre 30 s à se réveiller)', 'Connecting… (the server can take 30 s to wake up)');
      logIn(name.value, password.value, mode === 'create', shown).catch(e => {
        submit.disabled = false;
        status.classList.add('error');
        status.textContent = e.message;
        if (unreachable && serverDown(e)) unreachable();
      });
    });
  }

  // ---------------------------------------------------------------- required account (2.24)
  // Once the tutorial is done, the home screen asks for an account and cannot be closed without one: no more
  // "Anonymous" (the game's name for a new profile) on the boards and in the rooms. A player of an older version
  // with no account gets it at the next start. When the server cannot be reached, the player picks at least a real
  // name for their profile and plays; the account is asked again at the next start.
  let required = false;          // the required screen is shown
  let deferred = false;          // played without an account this time (server unreachable)
  let fallback = false;          // the server could not be reached: the name-only form is offered
  const anonymousName = name => /^\s*anonymous\s*$/i.test(String(name ?? '')) || String(name ?? '').trim() === '';
  const serverDown = e => e.status === 0 || e.status === 502 || e.status === 503 || e.status === 504;
  const tutorialDone = () => {
    const info = readJson(GAME + 'startup_info');     // the game's own (PolyTrack 0.6.3): no field means done
    return info != null && typeof info === 'object' && info.isTutorialCompleted !== false;
  };
  // ---- the tutorial (2.26): once its lap is done, a button leaves it; however it is left (that button, Escape), the
  // game goes back to the home screen, where the account is asked (checkRequired), instead of the track list (it was
  // a way round the account, playing as "Anonymous")
  let tutorialRun = null;        // { seen: time of the last frame, button } while the tutorial's track is driven
  let lastDriven = 0;            // the last frame of a game (any game): the in-game badge is shown meanwhile
  let leavingTutorial = 0;       // tries left to get back to the home screen
  const TUTORIAL_GONE_MS = 1500;   // no frame for that long: the tutorial's track was left
  function tutorialFrame(car) {
    lastDriven = performance.now();
    if (tutorialRun == null) {
      if (tutorialDone()) return;
      tutorialRun = { seen: 0, button: null };
    }
    tutorialRun.seen = performance.now();
    let finished = false;
    try { finished = car.hasFinished(); } catch (e) { /* not a car */ }
    if (finished && tutorialRun.button == null) {
      const ui = document.getElementById('ui');
      if (ui == null) return;
      const b = tutorialRun.button = document.createElement('button');
      b.className = 'apex-tutorial-done';
      b.textContent = tr('Terminer le didacticiel', 'Finish the tutorial');
      b.addEventListener('click', leaveTutorial);
      ui.appendChild(b);
    }
  }
  // the game's own way out: the Exit button of its end screen, else Escape (which asks first)
  function leaveTutorial() {
    const exit = [...document.querySelectorAll('#ui button')].find(b => b.querySelector('img[src="images/quit.svg"]') && b.offsetParent != null);
    if (exit) exit.click();
    else window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', bubbles: true }));
  }
  setInterval(() => {
    if (tutorialRun != null && performance.now() - tutorialRun.seen > TUTORIAL_GONE_MS) {
      tutorialRun.button?.remove();
      tutorialRun = null;
      leavingTutorial = 20;
    }
    if (leavingTutorial <= 0) return;
    if (homeReady()) { leavingTutorial = 0; checkRequired(); return; }
    leavingTutorial--;
    // back, screen after screen (the track page, the track list), until the home screen
    const back = [...document.querySelectorAll('#ui button')].find(b => b.querySelector('img[src="images/back.svg"]') && b.offsetParent != null && !b.disabled);
    back?.click();
  }, 400);

  // the profile's name and flag, as the game's own window would send them (saveProfile)
  function renameProfile(nickname) {
    try {
      const game = window.GoofyGame;
      if (game.profiles.getCurrentUserProfile().nickname === nickname) return;
      game.profiles.setNickname(nickname);
      const p = game.profiles.getCurrentUserProfile();
      Promise.resolve(game.api?.submitUserProfile(p.token, p.nickname, p.countryCode, p.carStyle)).catch(e => console.warn('GoofyTrack profile: PolyTrack server', e));
      scheduleBadge();
      sendPresence();
    } catch (e) { console.warn('GoofyTrack profile: name', e); }
  }
  // on the home screen: the screen when needed, and a logged-in player's "Anonymous" profile named after the account
  function checkRequired() {
    if (!homeReady() || !tutorialDone()) return;
    if (account != null) {
      if (anonymousName(currentProfile()?.nickname) && window.GoofyGame) renameProfile(account.name);
      return;
    }
    if (deferred || required) return;
    required = true;
    mode = 'create';
    fallback = false;
    call('GET', '/health').catch(() => {});    // wakes the server while the player types
    if (overlay) render(); else open();
  }

  function renderRequired(panel) {
    overlay.dataset.view = 'required';
    const header = el(panel, 'div', 'header');
    const who = el(header, 'div', 'who');
    el(who, 'h2', null, tr('Votre compte GoofyTrack', 'Your GoofyTrack account'));
    el(who, 'div', 'country', tr('Obligatoire pour jouer', 'Required to play'));
    const body = el(panel, 'div', 'body');
    el(body, 'p', 'hint', tr('Créez votre compte, ou connectez-vous si vous en avez déjà un. Vos records, profils et réglages vous suivent ensuite sur chaque PC.',
      'Create your account, or log in if you already have one. Your records, profiles and settings then follow you on every PC.'));
    loginForm(body, () => { if (!fallback) { fallback = true; renderFallback(fallbackBox); } });
    const fallbackBox = el(body, 'div');
    if (fallback) renderFallback(fallbackBox);
  }

  // the server cannot be reached: a real name for the profile at least, and the game until the next start
  function renderFallback(box) {
    box.textContent = '';
    el(box, 'h3', null, tr('Serveur injoignable', 'Server unreachable'));
    el(box, 'p', 'hint warn', tr('Le serveur ne répond pas pour l\'instant. Réessayez ci-dessus, ou choisissez au moins un nom affiché pour jouer : le compte vous sera redemandé au prochain lancement.',
      'The server does not answer right now. Try again above, or pick at least a name to play: the account will be asked again at the next start.'));
    const now = currentProfile()?.nickname;
    const f = smallForm(box, [[tr('Nom affiché', 'Display name'), 'text', 'nickname']], tr('Jouer sans compte pour l\'instant', 'Play without an account for now'));
    const [name] = f.inputs;
    name.maxLength = 32;
    if (!anonymousName(now)) name.value = now;
    f.form.addEventListener('submit', event => {
      event.preventDefault();
      const nickname = name.value.trim();
      if (anonymousName(nickname)) return f.fail(tr('Choisissez un vrai nom affiché, pas « Anonymous ».', 'Pick a real display name, not "Anonymous".'));
      if (new TextEncoder().encode(nickname).length >= 50) return f.fail(tr('Nom affiché trop long.', 'Display name too long.'));
      renameProfile(nickname);
      deferred = true;
      required = false;
      close();
    });
  }

  // a form of the account's views: its fields (label, type, autocomplete), a status line and its button
  function smallForm(parent, fields, label) {
    const form = el(parent, 'form');
    const inputs = fields.map(([text, type, autocomplete]) => {
      const l = el(form, 'label', null, text);
      const input = el(l, 'input');
      Object.assign(input, { type, autocomplete, spellcheck: false, required: true });
      return input;
    });
    const status = el(form, 'p', 'state');
    const submit = el(form, 'button', 'primary', label);
    submit.type = 'submit';
    const fail = text => { submit.disabled = false; status.className = 'state error'; status.textContent = text; };
    const busy = text => { submit.disabled = true; status.className = 'state'; status.textContent = text; };
    return { form, inputs, status, submit, fail, busy };
  }
  const newPasswordProblem = (password, confirm) => (password.length < 8 ? tr('Mot de passe : 8 caractères au moins.', 'Password: 8 characters at least.')
    : password !== confirm ? tr('Les mots de passe ne correspondent pas.', 'The passwords do not match.') : null);

  // login screen: a forgotten password, replaced with the recovery code
  function renderRecover(body) {
    el(body, 'p', 'hint', tr('Entrez le code de secours créé dans Sécurité, puis un nouveau mot de passe. Les autres PC du compte seront déconnectés.',
      'Enter the recovery code made in Security, then a new password. The account\'s other PCs will be logged out.'));
    const f = smallForm(body, [[tr('Identifiant', 'Account ID'), 'text', 'username'], [tr('Code de secours', 'Recovery code'), 'text', 'off'],
      [tr('Nouveau mot de passe', 'New password'), 'password', 'new-password'], [tr('Confirmer le mot de passe', 'Confirm password'), 'password', 'new-password']],
    tr('Remplacer le mot de passe', 'Replace the password'));
    const [name, code, password, confirm] = f.inputs;
    name.maxLength = 20;
    code.placeholder = 'XXXX-XXXX-XXXX-XXXX-XXXX';
    const back = el(f.form, 'button', 'link', tr('Retour à la connexion', 'Back to login'));
    back.type = 'button';
    back.addEventListener('click', () => { mode = 'login'; render(); });
    f.form.addEventListener('submit', event => {
      event.preventDefault();
      if (codeText(code.value).length !== 20) return f.fail(tr('Le code de secours a 20 lettres et chiffres.', 'The recovery code has 20 letters and digits.'));
      const problem = newPasswordProblem(password.value, confirm.value);
      if (problem) return f.fail(problem);
      f.busy(tr('Vérification… (le serveur peut mettre 30 s à se réveiller)', 'Checking… (the server can take 30 s to wake up)'));
      recoverAccount(name.value, code.value, password.value).catch(e => f.fail(e.status === 403 ? tr('Identifiant ou code de secours incorrect.', 'Wrong account ID or recovery code.') : e.message));
    });
  }

  // the account's security: its recovery code (made here, shown once) and its password
  function renderSecurity(panel) {
    overlay.dataset.view = 'security';
    const back = () => { securing = null; render(); };
    const header = el(panel, 'div', 'header');
    const who = el(header, 'div', 'who');
    el(who, 'h2', null, tr('Sécurité du compte', 'Account security'));
    el(who, 'div', 'country', account.name);
    const x = el(header, 'button', 'close', '✕');
    x.title = tr('Retour', 'Back');
    x.addEventListener('click', back);
    const body = el(panel, 'div', 'body');

    el(body, 'h3', null, tr('Code de secours', 'Recovery code'));
    if (securing.code) {
      el(body, 'p', 'hint', tr('Notez ce code maintenant et gardez-le à l\'abri : il ne sera plus affiché. Avec votre identifiant, il permet de remplacer un mot de passe oublié.',
        'Write this code down now and keep it safe: it will not be shown again. With your name, it replaces a forgotten password.'));
      const box = el(body, 'div', 'recovery-code', securing.code);
      box.title = tr('Cliquez pour copier', 'Click to copy');
      const row = el(body, 'div', 'row');
      const copyButton = el(row, 'button', null, tr('Copier', 'Copy'));
      const copied = el(row, 'span', 'hint');
      const copy = () => navigator.clipboard?.writeText(securing.code).then(() => { copied.textContent = tr('Copié !', 'Copied!'); }).catch(() => {});
      box.addEventListener('click', copy);
      copyButton.addEventListener('click', copy);
    } else {
      el(body, 'p', 'hint', account.recovery
        ? tr('Un code de secours est enregistré. En créer un nouveau remplace l\'ancien, qui ne marchera plus.', 'A recovery code is set. Making a new one replaces the old one, which stops working.')
        : tr('Aucun code de secours : si vous oubliez votre mot de passe, la copie en ligne de votre sauvegarde est perdue.', 'No recovery code: if you forget your password, the online copy of your save is lost.'));
      const status = el(body, 'p', 'state');
      const make = el(el(body, 'div', 'row'), 'button', account.recovery ? null : 'primary', account.recovery ? tr('Remplacer le code', 'Replace the code') : tr('Créer un code de secours', 'Make a recovery code'));
      make.addEventListener('click', async () => {
        make.disabled = true;
        status.className = 'state';
        status.textContent = tr('Création…', 'Making it…');
        try {
          const code = newRecoveryCode(), acc = account, rk = await recoveryKeys(keyNameOfAccount(acc), code);
          await call('POST', '/account/recovery', { recoveryAuth: rk.auth, wrap: await wrapKey(rk.key, acc.key) }, acc.session);
          acc.recovery = true;
          saveAccount();
          if (securing) { securing.code = code; render(); }
        } catch (e) { make.disabled = false; status.className = 'state error'; status.textContent = e.message; }
      });
    }

    el(body, 'h3', null, tr('Changer le mot de passe', 'Change the password'));
    const f = smallForm(body, [[tr('Mot de passe actuel', 'Current password'), 'password', 'current-password'],
      [tr('Nouveau mot de passe', 'New password'), 'password', 'new-password'], [tr('Confirmer le mot de passe', 'Confirm password'), 'password', 'new-password']],
    tr('Changer le mot de passe', 'Change the password'));
    const [current, password, confirm] = f.inputs;
    f.form.addEventListener('submit', async event => {
      event.preventDefault();
      const problem = newPasswordProblem(password.value, confirm.value);
      if (problem) return f.fail(problem);
      f.busy(tr('Changement…', 'Changing…'));
      try {
        const acc = account, now = await deriveKeys(keyNameOfAccount(acc), current.value), next = await deriveKeys(keyNameOfAccount(acc), password.value);
        await call('POST', '/account/password', { auth: now.auth, newAuth: next.auth, wrap: await wrapKey(next.key, acc.key) }, acc.session);
        f.form.reset();
        f.submit.disabled = false;
        f.status.className = 'state';
        f.status.textContent = tr('Mot de passe changé. Vos autres PC restent connectés.', 'Password changed. Your other PCs stay logged in.');
      } catch (e) { f.fail(e.status === 403 ? tr('Mot de passe actuel incorrect.', 'Wrong current password.') : e.message); }
    });
  }

  // the mod's tracks an account made, as chips
  function madeList(body, name) {
    const made = tracksBy(name);
    if (!made.length) return;
    el(body, 'h3', null, tr('Circuits créés', 'Tracks made') + ` · ${made.length}`);
    const list = el(body, 'div', 'made');
    for (const t of made) el(list, 'span', 'chip', t.name);
  }

  // ---------------------------------------------------------------- another player's card
  // who: an account name (a track's author) or number (a friend, a player of the room); from: 'friends' when
  // opened from the friends list, which the card then goes back to
  async function openPlayer(who, from = null) {
    const player = await fetchPlayer(who);
    if (player == null) {
      if (typeof who === 'number') notify(tr('Profil injoignable pour l\'instant.', 'This profile cannot be reached right now.'));
      return;
    }
    if (player.self) { viewing = null; tab = 'profile'; return overlay ? render() : open(); }   // your own: the profile card
    viewing = player;
    viewingFrom = from;
    if (overlay) render(); else open();
    // the card may be a minute old: refresh it (online, stats)
    players.delete(playerKey(who));
    fetchPlayer(who).then(fresh => { if (fresh && viewing?.id === fresh.id) { viewing = fresh; render(); } });
  }

  // ---------------------------------------------------------------- profile editor
  // The name, flag and badges, edited from the home screen. The name and flag go through the game's profiles
  // (window.GoofyGame, patch_bundle.js) and on to the PolyTrack server, as the game's own window would send
  // them: otherwise the server's older copy would come back at the next start.
  const COUNTRIES = 5569;        // webpack id of the game's country list (PolyTrack 0.6.3)
  let draft = null;              // { nickname, countryCode, badges, search, flagScroll, bodyScroll } being edited
  const norm = text => String(text || '').normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  function countryList() {
    try { return gameModule(COUNTRIES).O().map(c => ({ code: c.code, name: c.name, local: countryName(c.code) })).sort((a, b) => a.local.localeCompare(b.local)); }
    catch (e) { console.warn('GoofyTrack profile: country list', e); return []; }
  }
  function renderEditor(panel) {
    const p = currentProfile();
    const first = draft == null;
    draft ??= { nickname: p?.nickname || '', countryCode: p?.countryCode || null, badges: pickedBadges(), bestTrack: get(BEST_KEY), frame: pickedFrame().id, search: '' };
    const back = () => { editing = false; draft = null; render(); };

    const header = el(panel, 'div', 'header');
    const car = el(header, 'img', 'car');
    car.src = 'images/car_thumbnail_placeholder.png';
    car.draggable = false;
    if (p) showCar(car, p.carStyle);
    paintFrame(car, pickedFrame(draft.frame));     // the frame being picked, below
    const who = el(header, 'div', 'who');
    el(who, 'h2', null, tr('Modifier le profil', 'Edit profile'));
    el(who, 'div', 'country', tr('Nom affiché, drapeau et badges', 'Display name, flag and badges'));
    const x = el(header, 'button', 'close', '✕');
    x.title = tr('Retour', 'Back');
    x.addEventListener('click', back);

    const body = el(panel, 'div', 'body editor');
    const nameLabel = el(body, 'label', null, tr('Nom affiché', 'Display name'));
    const name = el(nameLabel, 'input');
    Object.assign(name, { type: 'text', value: anonymousName(draft.nickname) ? '' : draft.nickname, placeholder: tr('Votre nom affiché', 'Your display name'), spellcheck: false, maxLength: 32 });
    name.addEventListener('input', () => { draft.nickname = name.value; });
    el(body, 'p', 'hint', tr('Affiché dans les classements et en ligne.', 'Shown in the leaderboards and online.'));

    const flagTitle = el(body, 'h3', null, tr('Drapeau', 'Flag'));
    const flagPicked = el(flagTitle, 'span', 'picked');
    const search = el(body, 'input', 'flag-search');
    Object.assign(search, { type: 'search', placeholder: tr('Rechercher un pays', 'Search a country'), value: draft.search, spellcheck: false });
    const grid = el(body, 'div', 'flags');
    const countries = [{ code: null, name: 'None', local: tr('Aucun drapeau', 'No flag') }].concat(countryList());
    const fill = () => {
      flagPicked.textContent = ' · ' + (draft.countryCode ? countryName(draft.countryCode) : tr('aucun', 'none'));
      grid.textContent = '';
      const q = norm(draft.search);
      for (const c of countries) {
        if (q && !norm(c.local).includes(q) && !norm(c.name).includes(q)) continue;
        const b = el(grid, 'button', 'flag-option' + (c.code === draft.countryCode ? ' selected' : ''));
        if (c.code) flag(b, c.code);
        el(b, 'span', null, c.local);
        b.title = c.local;
        b.addEventListener('click', () => { draft.countryCode = c.code; fill(); });
      }
    };
    search.addEventListener('input', () => { draft.search = search.value; fill(); });
    fill();
    // the flag picked in view, inside the list only (not the whole panel); then where the player left it, as the
    // panel is drawn again (presence, sync)
    const picked = grid.querySelector('.selected');
    if (draft.flagScroll != null) grid.scrollTop = draft.flagScroll;
    else if (picked) grid.scrollTop = picked.offsetTop - grid.clientHeight / 2 + picked.offsetHeight / 2;
    const kept = draft;          // still there once the editor is closed (draft = null), as the list scrolls one last time
    grid.addEventListener('scroll', () => { kept.flagScroll = grid.scrollTop; });

    const badgesTitle = el(body, 'h3');
    const owned = shownBadges(ownedBadges());
    if (account == null) el(body, 'p', 'hint', tr('Connectez-vous à un compte GoofyTrack pour gagner des badges.', 'Log in to a GoofyTrack account to earn badges.'));
    else if (!owned.length) el(body, 'p', 'hint', tr('Pas encore de badge : roulez 500 km, ou passez 5 heures au volant. Tous les badges sont dans l\'onglet Badges de votre carte.',
      'No badge yet: drive 500 km, or spend 5 hours driving. Every badge is on the Badges tab of your card.'));
    // redrawn in place, not with the whole panel: the flag list keeps its scroll and the flag picked in view
    const list = owned.length ? el(body, 'div', 'badge-list') : null;
    const fillBadges = () => {
      badgesTitle.textContent = tr('Badges', 'Badges') + ' · ' + draft.badges.length + ' / ' + MAX_BADGES;
      if (list == null) return;
      list.textContent = '';
      for (const id of owned) {
        const on = draft.badges.includes(id);
        const b = el(list, 'button', 'badge-option' + (on ? ' selected' : ''));
        badgeMarks(b, [id]);
        el(b, 'span', 'label', badgeInfo(id)?.label || id);
        b.disabled = !on && draft.badges.length >= MAX_BADGES;
        b.addEventListener('click', () => { draft.badges = on ? draft.badges.filter(other => other !== id) : [...draft.badges, id]; fillBadges(); });
      }
    };
    fillBadges();
    if (list) el(body, 'p', 'hint', tr('Deux au plus, à côté de votre nom.', 'Two at most, next to your name.'));
    if (editFocus === 'badges') { editFocus = null; requestAnimationFrame(() => { body.scrollTop = badgesTitle.offsetTop - body.offsetTop - 8; }); }

    // the frame: the colours for everyone, the frames won while their badge is owned (locked otherwise, with how to win them)
    const frameTitle = el(body, 'h3', null, tr('Cadre', 'Frame'));
    const framePicked = el(frameTitle, 'span', 'picked');
    const frames = el(body, 'div', 'frame-list');
    const fillFrames = () => {
      framePicked.textContent = ' · ' + frameLabel(pickedFrame(draft.frame));
      frames.textContent = '';
      for (const f of FRAMES) {
        const allowed = frameAllowed(f, frameKeys());
        const b = el(frames, 'button', 'frame-option' + (f.id === pickedFrame(draft.frame).id ? ' selected' : '') + (allowed ? '' : ' locked'));
        b.style.setProperty('--apx-frame', f.ring.startsWith('#') ? `linear-gradient(${f.ring}, ${f.ring})` : f.ring);
        b.title = frameLabel(f) + (f.hint ? ' · ' + tr(f.hint[0], f.hint[1]) : '');
        b.disabled = !allowed;
        b.addEventListener('click', () => { draft.frame = f.id; fillFrames(); paintFrame(car, pickedFrame(draft.frame)); });
      }
    };
    fillFrames();

    // the best place shown on the card, when the player holds it on several circuits (the boards come a moment later)
    const placeBox = el(body, 'div');
    if (p) profileStats(p).then(s => boardPlaces(s.hashes, s.circuits)).then(all => {
      const tied = tiedBest(all);
      if (tied.length < 2 || !placeBox.isConnected) return;
      el(placeBox, 'h3', null, tr('Meilleure place affichée', 'Best place shown'));
      const options = el(placeBox, 'div', 'badge-list');
      const fillPlaces = () => {
        options.textContent = '';
        const picked = tied.find(e => e.id === draft.bestTrack) || tied[0];
        for (const e of tied) {
          const b = el(options, 'button', 'badge-option' + (e === picked ? ' selected' : ''));
          el(b, 'span', 'label', 'P' + e.position + tr(' sur ', ' at ') + e.name);
          b.addEventListener('click', () => { draft.bestTrack = e.id; fillPlaces(); });
        }
      };
      fillPlaces();
      el(placeBox, 'p', 'hint', tr('Vous tenez cette place sur plusieurs circuits : choisissez celui que votre profil montre.',
        'You hold this place on several circuits: pick the one your profile shows.'));
    });

    const status = el(body, 'p', 'state');
    const actions = el(body, 'div', 'actions');
    el(actions, 'button', null, tr('Annuler', 'Cancel')).addEventListener('click', back);
    const save = el(actions, 'button', 'primary', tr('Enregistrer', 'Save'));
    save.addEventListener('click', () => {
      const nickname = draft.nickname.trim();
      if (anonymousName(nickname)) { status.className = 'state error'; status.textContent = tr('Choisissez un vrai nom affiché, pas « Anonymous ».', 'Pick a real display name, not "Anonymous".'); return; }
      if (new TextEncoder().encode(nickname).length >= 50) { status.className = 'state error'; status.textContent = tr('Nom affiché trop long.', 'Display name too long.'); return; }
      saveProfile(nickname, draft.countryCode, draft.badges, draft.bestTrack, draft.frame);
      back();
    });
    if (draft.bodyScroll != null) body.scrollTop = draft.bodyScroll;
    body.addEventListener('scroll', () => { kept.bodyScroll = body.scrollTop; });
    if (first) name.focus();
  }

  function saveProfile(nickname, countryCode, badges, bestTrack, frame) {
    // the badges first: a game that fails on the name or flag must not lose them
    try {
      storage.setItem(BADGES_KEY, JSON.stringify(badges));      // watched: synced
      if (bestTrack && bestTrack !== get(BEST_KEY)) storage.setItem(BEST_KEY, bestTrack);
      if (frame && frame !== get(FRAME_KEY)) storage.setItem(FRAME_KEY, frame);
    } catch (e) { /* storage full */ }
    try {
      const game = window.GoofyGame;
      const before = game.profiles.getCurrentUserProfile();
      if (before.nickname !== nickname || before.countryCode !== countryCode) {
        game.profiles.setNickname(nickname);
        game.profiles.setCountryCode(countryCode);
        const p = game.profiles.getCurrentUserProfile();
        Promise.resolve(game.api?.submitUserProfile(p.token, p.nickname, p.countryCode, p.carStyle)).catch(e => console.warn('GoofyTrack profile: PolyTrack server', e));
      }
    } catch (e) { console.warn('GoofyTrack profile: name and flag', e); }
    scheduleBadge();
    sendPresence();      // friends see the new name, flag and badges at once
  }

  function renderPlayer(panel, v) {
    overlay.dataset.view = 'player';
    const header = el(panel, 'div', 'header');
    if (viewingFrom === 'friends') {
      const back = el(header, 'button', 'back-to', tr('Amis', 'Friends'));
      back.insertAdjacentHTML('afterbegin', '<img src="images/ui/back.svg" alt="">');
      back.addEventListener('click', () => { viewing = null; viewingFrom = null; tab = 'friends'; render(); });
    }
    const car = el(header, 'img', 'car');
    car.src = 'images/car_thumbnail_placeholder.png';
    car.draggable = false;
    if (v.carStyle) showCar(car, v.carStyle, false);
    paintFrame(car, v.self ? pickedFrame() : frameOfPlayer(v));
    paintCard(panel, v.self ? cardFrameOfSelf() : cardFrameOfPlayer(v));
    const who = el(header, 'div', 'who');
    const title = el(who, 'h2');
    el(title, 'span', null, v.nickname);
    if (v.self) nameMarks(title, statusOfSelf(), pickedBadges());
    else nameMarks(title, statusOfPlayer(v), badgesOfPlayer(v));
    const country = el(who, 'div', 'country');
    if (v.countryCode) { flag(country, v.countryCode); el(country, 'span', null, countryName(v.countryCode)); }
    el(who, 'span', 'player-id', idText(v.id));
    // their car in the garage, where you can turn round it (apex-livery.js); back to this profile after
    if (!v.self && typeof v.carStyle === 'string' && v.carStyle && window.ApexGarage?.view) {
      const visit = el(who, 'button', 'garage-visit', tr('Explorer son garage', 'Explore their garage'));
      visit.insertAdjacentHTML('afterbegin', '<img src="images/customize.svg" alt="">');
      const allowed = window.ApexGarage.viewAllowed?.() !== false;
      visit.disabled = !allowed;
      visit.title = allowed ? tr('Voir sa voiture sous tous les angles', 'See their car from every side') : tr('Pas pendant une course ni un tournoi', 'Not during a race or a tournament');
      visit.addEventListener('click', () => {
        const id = v.id, from = viewingFrom;
        close();
        if (!window.ApexGarage.view(v.carStyle, v.nickname, () => openPlayer(id, from), { country: v.countryCode || null, countryName: v.countryCode ? countryName(v.countryCode) : null })) openPlayer(id, from);
      });
    }
    const closeButton = el(header, 'button', 'close', '✕');
    closeButton.title = tr('Fermer', 'Close');
    closeButton.addEventListener('click', close);

    const body = el(panel, 'div', 'body');
    const line = el(body, 'p', 'state');
    line.append(tr('Compte ', 'Account '), Object.assign(document.createElement('strong'), { textContent: v.name }), ' · ' + stateText(v));
    // the friend actions first: the stats run long
    const row = el(body, 'div', 'row');
    if (account == null) {
      el(body, 'p', 'hint', tr('Connectez-vous à un compte GoofyTrack pour ajouter ce joueur en ami.', 'Log in to a GoofyTrack account to add this player as a friend.'));
    } else if (v.friend) {
      el(row, 'span', 'tag', tr('Vous êtes amis', 'You are friends'));
      if (v.room && homeReady()) el(row, 'button', 'primary', tr('Rejoindre sa room', 'Join their room')).addEventListener('click', () => joinRoom(v.room));
    } else if (v.requested) {
      el(row, 'span', 'tag', tr('Demande d\'ami envoyée', 'Friend request sent'));
    } else {
      // they asked first (a server older than 2.20.2 does not say): adding them makes you friends
      const add = el(row, 'button', 'primary', v.asked ? tr('Accepter sa demande d\'ami', 'Accept their friend request') : tr('Ajouter en ami', 'Add as a friend'));
      add.addEventListener('click', () => {
        add.disabled = true;
        friendsCall('POST', { action: 'add', id: v.id })
          .then(out => { viewing = { ...v, friend: !!out.friends, requested: !out.friends }; render(); sendPresence(); })
          .catch(() => { add.disabled = false; });
      });
    }

    statSections(body, v.stats || {}, v.best || null);
    if (v.stats && v.stats.metres == null) {
      el(body, 'p', 'hint', tr('Distance, temps, vitesse et courses : visibles quand ce joueur aura lancé GoofyTrack 2.20.2.',
        'Distance, time, speed and races: shown once this player has started GoofyTrack 2.20.2.'));
    }
    madeList(body, v.name);
  }

  // ---------------------------------------------------------------- friends tab
  let friendsTimer = null, removing = null;
  function renderFriends(body) {
    if (account == null) {
      el(body, 'p', 'hint', tr('Connectez-vous à un compte GoofyTrack pour ajouter vos amis, voir qui joue et rejoindre leurs rooms en un clic.',
        'Log in to a GoofyTrack account to add your friends, see who is playing and join their rooms in one click.'));
      el(el(body, 'div', 'row'), 'button', 'primary', tr('Se connecter', 'Log in')).addEventListener('click', () => { tab = 'profile'; render(); });
      return;
    }
    const form = el(body, 'form', 'add-friend');
    const input = el(form, 'input');
    Object.assign(input, { type: 'text', placeholder: tr('Numéro d\'un ami, ex. #0002', 'A friend\'s number, e.g. #0002'), maxLength: 8, spellcheck: false, autocomplete: 'off' });
    const add = el(form, 'button', 'primary', tr('Ajouter', 'Add'));
    add.type = 'submit';
    const status = el(body, 'p', 'state');
    form.addEventListener('submit', event => {
      event.preventDefault();
      const id = input.value.trim().replace(/^#/, '');
      status.className = 'state';
      if (!/^\d{1,6}$/.test(id)) { status.classList.add('error'); status.textContent = tr('Entrez le numéro d\'un joueur, par exemple #0002.', 'Enter a player\'s number, e.g. #0002.'); return; }
      add.disabled = true;
      friendsCall('POST', { action: 'add', id: Number(id) })
        .then(out => { status.textContent = out.friends ? tr('Vous êtes maintenant amis.', 'You are now friends.') : tr('Demande envoyée.', 'Request sent.'); input.value = ''; loadFriends(); })
        .catch(e => {
          status.classList.add('error');
          status.textContent = e.status === 404 ? tr('Aucun joueur avec ce numéro.', 'No player with this number.')
            : e.status === 400 ? tr('C\'est votre propre numéro.', 'That is your own number.') : e.message;
        })
        .finally(() => { add.disabled = false; });
    });
    el(body, 'div', 'friends-list', tr('Chargement…', 'Loading…'));
    loadFriends();
    confirmRemove();
  }

  const STATE_ORDER = { hosting: 0, room: 0, menu: 1, playing: 1, offline: 2 };
  const stateText = f => (f.state === 'hosting' ? tr('Héberge une room', 'Hosting a room')
    : f.state === 'room' ? tr('Dans une room', 'In a room')
    : f.state === 'menu' ? tr('En ligne', 'Online')
    : f.state === 'playing' ? tr('En jeu', 'Playing')
    : f.lastSeen ? tr('Vu ', 'Seen ') + ago(f.lastSeen) : tr('Hors ligne', 'Offline'));

  // the list follows itself every 10 s while it is shown
  async function loadFriends() {
    clearTimeout(friendsTimer);
    if (overlay == null || tab !== 'friends' || account == null) return;
    friendsTimer = setTimeout(loadFriends, 10000);
    let data;
    try { data = await friendsCall('GET'); } catch (e) {
      const list = overlay?.querySelector('.friends-list');
      if (list) { list.textContent = ''; el(list, 'p', 'state error', e.message); }
      return;
    }
    const list = overlay?.querySelector('.friends-list');
    if (list == null || tab !== 'friends') return;
    list.textContent = '';
    if (social.requests !== data.requests.length) { social.requests = data.requests.length; scheduleBadge(); }
    const act = (action, id) => friendsCall('POST', { action, id }).catch(() => {}).then(loadFriends);

    if (data.requests.length) {
      el(list, 'h3', null, tr('Demandes reçues', 'Friend requests'));
      for (const r of data.requests) friendRow(list, r, [[tr('Accepter', 'Accept'), 'primary', () => act('accept', r.id)], [tr('Refuser', 'Decline'), null, () => act('decline', r.id)]]);
    }
    const online = data.friends.filter(f => f.online).length;
    el(list, 'h3', null, tr('Amis', 'Friends') + ` · ${online} ${tr('en ligne', 'online')}`);
    if (!data.friends.length) {
      el(list, 'p', 'hint', tr(`Pas encore d'amis : donnez votre numéro ${idText(account.id)} à vos amis, ou ajoutez le leur ci-dessus.`,
        `No friends yet: give your number ${idText(account.id)} to your friends, or add theirs above.`));
    }
    data.friends.sort((a, b) => STATE_ORDER[a.state] - STATE_ORDER[b.state] || a.nickname.localeCompare(b.nickname));
    for (const f of data.friends) {
      const actions = [];
      if (f.room) actions.push([tr('Rejoindre', 'Join'), 'primary', () => joinRoom(f.room)]);
      actions.push(['✕', 'remove', () => { removing = { id: f.id, nickname: f.nickname }; confirmRemove(); }]);
      friendRow(list, f, actions);
    }
    if (data.sent.length) {
      el(list, 'h3', null, tr('Demandes envoyées', 'Requests sent'));
      for (const s of data.sent) friendRow(list, s, [[tr('Annuler', 'Cancel'), null, () => act('cancel', s.id)]]);
    }
  }

  // "remove this friend?" over the card, until answered (kept as the card is drawn again: removing)
  function confirmRemove() {
    const panel = overlay?.querySelector('.panel');
    if (panel == null || removing == null || panel.querySelector(':scope > .apx-confirm')) return;
    const who = removing;
    const back = el(panel, 'div', 'apx-confirm');
    const box = el(back, 'div', 'box');
    const text = el(box, 'p');
    text.append(tr('Êtes-vous sûr de vouloir retirer ', 'Are you sure you want to remove '), Object.assign(document.createElement('strong'), { textContent: who.nickname }),
      tr(' de vos amis ?', ' from your friends?'));
    const row = el(box, 'div', 'row');
    const done = () => { removing = null; back.remove(); };
    el(row, 'button', null, tr('Annuler', 'Cancel')).addEventListener('click', done);
    el(row, 'button', 'danger', tr('Retirer', 'Remove')).addEventListener('click', () => {
      done();
      friendsCall('POST', { action: 'remove', id: who.id }).catch(() => {}).then(loadFriends);
    });
    back.addEventListener('click', event => { if (event.target === back) done(); });
  }

  function friendRow(list, f, actions) {
    const row = el(list, 'div', 'friend ' + f.state);
    // a click (not on its buttons) opens the player's card
    row.tabIndex = 0;
    row.title = tr('Voir le profil de ', 'See the profile of ') + f.nickname;
    const show = event => { if (event.target.closest('button') == null) openPlayer(f.id, 'friends'); };
    row.addEventListener('click', show);
    row.addEventListener('keydown', event => { if (event.key === 'Enter') show(event); });
    const car = el(row, 'img', 'car');
    car.src = 'images/car_thumbnail_placeholder.png';
    car.draggable = false;
    if (f.carStyle && homeReady()) showCar(car, f.carStyle, false);
    if (frameOfPlayer(f) !== FRAMES[0]) paintFrame(car, frameOfPlayer(f));   // the friends list rings only a frame picked (or a VIP's)
    const text = el(row, 'div', 'text');
    const name = el(text, 'div', 'name');
    flag(name, f.countryCode);
    el(name, 'span', null, f.nickname);
    nameMarks(name, statusOfPlayer(f), badgesOfPlayer(f));
    el(text, 'div', 'sub', `${f.name} · ${idText(f.id)}`);
    el(text, 'div', 'presence ' + f.state, stateText(f));
    const buttons = el(row, 'div', 'actions');
    for (const [label, className, action] of actions) {
      const b = el(buttons, 'button', className, label);
      if (label === '✕') b.title = tr('Retirer de vos amis', 'Remove from your friends');
      b.addEventListener('click', action);
    }
  }

  function open() {
    if (overlay != null) return;
    overlay = document.createElement('div');
    overlay.className = 'apex-account' + (homeReady() || document.querySelector('#ui .track-info-ui, #ui .track-selection-ui, #ui .apex-shop') ? '' : ' docked');   // in a game: bottom right, the game seen beside it (2.26)
    overlay.addEventListener('click', event => { if (event.target === overlay) close(); });
    // typing a name must not drive the game
    for (const type of ['keydown', 'keyup', 'keypress']) overlay.addEventListener(type, event => { if (event.key !== 'Escape') event.stopPropagation(); });
    el(overlay, 'div', 'panel');
    document.getElementById('ui').appendChild(overlay);
    document.addEventListener('keydown', onKey, true);
    render();
  }

  // the account view follows the sync; the login form and the friends tab are left alone (what is typed in
  // them stays; the friends list follows itself), unless the player was logged out meanwhile
  function refresh() {
    scheduleBadge();
    if (overlay == null) return;
    if (overlay.dataset.view === 'account' && account == null) return render();
    if (tab === 'profile' && account != null) render();
  }

  const STYLE = `
#ui .menu-ui > .apex-profile {
  position: absolute; z-index: 3; top: 16px; left: calc(16px + var(--safe-area-horizontal, 0px));
  display: flex; align-items: center; gap: 12px; max-width: 320px; padding: 6px 20px 6px 6px; cursor: pointer; outline: none;
  border-radius: var(--apx-r-pill, 999px); background-color: var(--apx-glass-strong, rgba(10, 12, 17, 0.92));
  box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)), var(--apx-shadow, 0 18px 50px rgba(0, 0, 0, 0.45));
  color: var(--apx-fg, #f3f5f8); font-family: var(--apx-font, sans-serif); text-align: left; pointer-events: auto;
  transition: background-color 0.15s;
}
#ui .menu-ui > .apex-profile:hover, #ui .menu-ui > .apex-profile:focus-visible { background-color: var(--apx-ink-700, #222835); }
/* the home screen only: not while it loads, nor over the track selection */
#ui .menu-ui.loading-screen > .apex-profile, #ui .menu-ui:has(> .main-buttons-container.hidden) > .apex-profile { display: none; }
#ui .apex-profile .car, #ui .apex-account .header .car {
  flex: none; width: 56px; height: 56px; border-radius: 50%; object-fit: cover;
  background: radial-gradient(circle at 50% 45%, #4a5266, #1c2029 75%); box-shadow: 0 0 0 2px var(--apx-accent, #e00a14);
}
/* the frame picked (paintFrame): a ring drawn by the border, which takes gradients */
#ui .apex-profile img.car.framed, #ui .apex-account img.car.framed {
  margin: -2px; border: 2px solid transparent; box-shadow: none;
  background: radial-gradient(circle at 50% 45%, #4a5266, #1c2029 75%) padding-box, var(--apx-frame) border-box;
}
#ui .apex-profile img.car.glow-gold, #ui .apex-account img.car.glow-gold { box-shadow: 0 0 10px rgba(242, 194, 48, 0.55); }
#ui .apex-profile img.car.glow-vip, #ui .apex-account img.car.glow-vip { animation: apx-frame-vip 2.8s ease-in-out infinite; }
@keyframes apx-frame-vip { 0%, 100% { box-shadow: 0 0 6px rgba(180, 92, 255, 0.55); } 50% { box-shadow: 0 0 14px rgba(255, 95, 168, 0.85); } }
@media (prefers-reduced-motion: reduce) { #ui .car.glow-vip { animation: none; box-shadow: 0 0 8px rgba(180, 92, 255, 0.6); } }
#ui .apex-account button.warn { box-shadow: inset 0 0 0 1px var(--apx-warn, #ffb020); }
#ui .apex-account .hint.warn { color: var(--apx-warn, #ffb020); }
#ui .apex-account button.link { align-self: flex-start; padding: 2px 0; background: none; font-size: 13px; text-decoration: underline; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-account button.link:hover:not(:disabled) { background: none; color: var(--apx-fg, #f3f5f8); }
#ui .apex-account .recovery-code {
  margin: 4px 0 10px 0; padding: 14px; border-radius: var(--apx-r-md, 12px); text-align: center; cursor: copy; user-select: all;
  font-family: ui-monospace, Consolas, monospace; font-size: 20px; font-weight: 700; letter-spacing: 0.08em;
  background-color: var(--apx-fill, rgba(255, 255, 255, 0.055)); box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09));
}
#ui .apex-account .frame-list { display: flex; flex-wrap: wrap; gap: 10px; margin-bottom: 8px; }
#ui .apex-account .frame-option {
  width: 38px; height: 38px; padding: 0; border-radius: 50%; border: 4px solid transparent;
  background: linear-gradient(#1c2029, #1c2029) padding-box, var(--apx-frame) border-box;   /* a plain colour is only allowed in the last layer */
}
#ui .apex-account .frame-option:hover:not(:disabled) { background: linear-gradient(#2a3040, #2a3040) padding-box, var(--apx-frame) border-box; }
#ui .apex-account .frame-option.selected { outline: 2px solid var(--apx-fg, #f3f5f8); outline-offset: 3px; }
#ui .apex-account button.frame-option.locked { opacity: 0.3; cursor: not-allowed; }
#ui .apex-profile .text { min-width: 0; }
#ui .apex-profile .name { display: flex; align-items: center; gap: 8px; font-size: 18px; font-weight: 700; letter-spacing: 0.02em; white-space: nowrap; }
#ui .apex-profile .name > span { overflow: hidden; text-overflow: ellipsis; }
#ui .apex-profile .flag, #ui .apex-account .flag { flex: none; width: 22px; height: auto; border-radius: 3px; }
#ui .apex-profile .status { display: flex; align-items: center; gap: 6px; margin-top: 2px; font-size: 13px; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-profile .status::before { content: ""; width: 7px; height: 7px; border-radius: 50%; background-color: #4ff0a1; }
#ui .apex-profile .status.busy::before { background-color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-profile .status.offline::before { background-color: var(--apx-warn, #ffb020); }
#ui .apex-profile .status.out { color: var(--apx-accent, #e00a14); font-weight: 600; }
#ui .apex-profile .status.out::before { display: none; }

#ui .apex-account {
  position: absolute; inset: 0; z-index: 100; display: flex; align-items: flex-start; justify-content: flex-start;
  padding: 84px 16px 16px calc(16px + var(--safe-area-horizontal, 0px)); box-sizing: border-box;
  background-color: rgba(0, 0, 0, 0.35); pointer-events: auto;
}
#ui .apex-account[data-view="required"] { align-items: center; justify-content: center; padding: 16px; background-color: rgba(0, 0, 0, 0.6); }
#ui .apex-account > .panel {
  display: flex; flex-direction: column; width: min(400px, calc(100% - 32px)); max-height: 100%;
  border-radius: var(--apx-r-lg, 18px); background-color: var(--apx-glass-strong, rgba(10, 12, 17, 0.92));
  box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)), var(--apx-shadow, 0 18px 50px rgba(0, 0, 0, 0.45));
  backdrop-filter: var(--apx-blur, blur(22px)); color: var(--apx-fg, #f3f5f8); font-family: var(--apx-font, sans-serif); text-align: left;
}
#ui .apex-account .header { display: flex; align-items: center; gap: 16px; padding: 20px 20px 16px 22px; border-bottom: 1px solid var(--apx-line, rgba(255, 255, 255, 0.09)); }
#ui .apex-account .header .car { width: 88px; height: 88px; border-radius: var(--apx-r-md, 12px); }
#ui .apex-account .who { flex: 1; min-width: 0; }
#ui .apex-account h2 { margin: 0 0 6px 0; font-size: 22px; font-weight: 700; letter-spacing: 0.02em; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
#ui .apex-account h3 { margin: 18px 0 6px 0; font-size: 14px; font-weight: 700; letter-spacing: 0.1em; text-transform: uppercase; }
#ui .apex-account .country { display: flex; align-items: center; gap: 8px; font-size: 14px; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-account .header .close { align-self: flex-start; }
#ui .apex-account .stats { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin-bottom: 14px; }
#ui .apex-account .stat { padding: 10px 12px; border-radius: var(--apx-r-md, 12px); background-color: var(--apx-fill, rgba(255, 255, 255, 0.055)); }
#ui .apex-account .stat .label { font-size: 12px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-account .stat .value { margin-top: 2px; font-size: 22px; font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
#ui .apex-account .stat .sub { margin-left: 8px; font-size: 13px; font-weight: 400; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-account .board-places { display: flex; flex-direction: column; gap: 6px; margin-bottom: 14px; }
#ui .apex-account .board-place { display: flex; align-items: center; gap: 10px; padding: 8px 12px; border-radius: var(--apx-r-md, 12px); background-color: var(--apx-fill, rgba(255, 255, 255, 0.055)); }
#ui .apex-account .board-place .pos { min-width: 44px; font-weight: 700; }
#ui .apex-account .board-place.p1 .pos { color: #f2c230; }
#ui .apex-account .board-place.p2 .pos { color: #cdd3dc; }
#ui .apex-account .board-place.p3 .pos { color: #cd8540; }
#ui .apex-account button {
  padding: 9px 16px; border: none; border-radius: var(--apx-r-pill, 999px); cursor: pointer; font: inherit; font-size: 14px;
  color: var(--apx-fg, #f3f5f8); background-color: var(--apx-fill, rgba(255, 255, 255, 0.055));
}
#ui .apex-account button:hover:not(:disabled) { background-color: var(--apx-fill-hover, rgba(255, 255, 255, 0.11)); }
#ui .apex-account button:disabled { opacity: 0.5; cursor: default; }
#ui .apex-account button.primary { color: var(--apx-accent-ink, #fff); background-color: var(--apx-accent, #e00a14); font-weight: 600; }
#ui .apex-account button.primary:hover:not(:disabled) { filter: brightness(1.12); background-color: var(--apx-accent, #e00a14); }
#ui .apex-account .close { width: 36px; height: 36px; padding: 0; border-radius: 50%; font-size: 16px; }
#ui .apex-account .body { overflow-y: auto; padding: 16px 22px 20px 22px; font-size: 15px; }
#ui .apex-account .tabs { display: flex; gap: 6px; margin: 10px 0 14px 0; padding: 4px; border-radius: var(--apx-r-pill, 999px); background-color: var(--apx-fill, rgba(255, 255, 255, 0.055)); }
#ui .apex-account .tabs button { flex: 1; background: none; }
#ui .apex-account .tabs button.active { background-color: var(--apx-ink-700, #222835); font-weight: 600; }
#ui .apex-account form { display: flex; flex-direction: column; gap: 12px; }
#ui .apex-account label { display: flex; flex-direction: column; gap: 6px; font-size: 13px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-account input {
  padding: 10px 14px; border: none; border-radius: var(--apx-r-md, 12px); outline: none; font: inherit; font-size: 16px;
  text-transform: none; letter-spacing: normal; user-select: text;
  color: var(--apx-fg, #f3f5f8); background-color: var(--apx-fill, rgba(255, 255, 255, 0.055));
  box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09));
}
#ui .apex-account input:focus { box-shadow: inset 0 0 0 2px var(--apx-accent, #e00a14); }
#ui .apex-account p { margin: 0 0 12px 0; line-height: 1.45; }
#ui .apex-account form p { margin: 0; }
#ui .apex-account .hint { font-size: 13px; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-account .state { min-height: 1.45em; font-size: 14px; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-account .state strong { color: var(--apx-fg, #f3f5f8); }
#ui .apex-account .state.error, #ui .apex-account .state.offline { color: #ff6b6b; }
#ui .apex-account .row { display: flex; flex-wrap: wrap; gap: 8px; margin: 4px 0 12px 0; }
#ui .apex-profile .verified, #ui .apex-account .verified { flex: none; display: inline-flex; width: 18px; height: 18px; color: #f7c21a; }
#ui .apex-account h2 .verified { width: 22px; height: 22px; }
/* the statuses next to a name drawn by the game or a room (player list, standings: markName), sized to its text */
#ui .player-list-ui .verified, #ui .apex-room-board .verified {
  flex: none; display: inline-flex; vertical-align: middle; width: 1em; height: 1em; margin-left: 6px; color: #f7c21a;
}
#ui .player-list-ui .verified.vip, #ui .apex-room-board .verified.vip { width: 1.6em; filter: drop-shadow(0 0 3px rgba(180, 92, 255, 0.55)); }
#ui .player-list-ui .verified svg, #ui .apex-room-board .verified svg { width: 100%; height: 100%; }
/* a VIP's name: outlined in violet, everywhere it is shown (2.26) */
#ui .apx-vip-name {
  text-shadow: -1px -1px 0 #8f3dff, 1px -1px 0 #8f3dff, -1px 1px 0 #8f3dff, 1px 1px 0 #8f3dff, 0 0 10px rgba(162, 77, 255, 0.7);
}
#ui .apx-vip-name .badge-km, #ui .apx-vip-name .badge-podium, #ui .apx-vip-name .verified, #ui .apx-vip-name .tag { text-shadow: none; }
#ui .apex-profile .verified.vip, #ui .apex-account .verified.vip, #ui .track-info-ui .verified.vip { width: 28px; height: 18px; }
#ui .apex-account h2 .verified.vip { width: 35px; height: 22px; }
#ui .apex-profile .verified.vip, #ui .apex-account .verified.vip, #ui .track-info-ui .verified.vip {
  filter: drop-shadow(0 0 3px rgba(180, 92, 255, 0.55)); animation: apx-vip-glow 2.8s ease-in-out infinite;
}
@keyframes apx-vip-glow { 50% { filter: drop-shadow(0 0 6px rgba(255, 111, 174, 0.9)); } }
@media (prefers-reduced-motion: reduce) { #ui .verified.vip { animation: none; } }
#ui .apex-profile .verified svg, #ui .apex-account .verified svg { width: 100%; height: 100%; }
#ui .apex-account h2 { display: flex; align-items: center; gap: 8px; }
#ui .apex-profile .badge-podium, #ui .apex-account .badge-podium, #ui .track-info-ui .badge-podium {
  flex: none; display: inline-flex; align-items: center; gap: 3px; height: 20px; padding: 0 7px 0 4px; box-sizing: border-box;
  border-radius: 6px; background: linear-gradient(160deg, #ffe58a 0%, #f2c230 45%, #c48f0a 100%); color: #2a1d02;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.55), inset 0 -1px 0 rgba(0, 0, 0, 0.25), 0 1px 3px rgba(0, 0, 0, 0.4);
  font-size: 12px; font-weight: 800; letter-spacing: 0.03em; line-height: 1; white-space: nowrap; text-transform: none; cursor: default;
}
#ui .apex-profile .badge-podium svg, #ui .apex-account .badge-podium svg, #ui .track-info-ui .badge-podium svg { width: 15px; height: 15px; flex: none; }
#ui .apex-profile .badge-podium path, #ui .apex-account .badge-podium path, #ui .track-info-ui .badge-podium path {
  fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linejoin: round; stroke-linecap: round;
}
#ui .apex-profile .badge-podium.p2, #ui .apex-account .badge-podium.p2, #ui .track-info-ui .badge-podium.p2 {
  background: linear-gradient(160deg, #ffffff 0%, #cdd3dc 45%, #8b95a3 100%); color: #1b2129;
}
#ui .apex-profile .badge-podium.p3, #ui .apex-account .badge-podium.p3, #ui .track-info-ui .badge-podium.p3 {
  background: linear-gradient(160deg, #f6cfa6 0%, #cd8540 45%, #8c4f1c 100%); color: #2b1505;
}
#ui .apex-account h2 .badge-podium { height: 24px; padding: 0 8px 0 5px; font-size: 14px; }
#ui .apex-account h2 .badge-podium svg { width: 19px; height: 19px; }
/* distance badges (badgeMarks): the podium's shape, a road, the tier's colour */
#ui .apex-profile .badge-km, #ui .apex-account .badge-km, #ui .track-info-ui .badge-km, #ui .apex-badge-toast .badge-km {
  flex: none; display: inline-flex; align-items: center; gap: 3px; height: 20px; padding: 0 7px 0 4px; box-sizing: border-box;
  border-radius: 6px; color: #fff; text-shadow: 0 1px 1px rgba(0, 0, 0, 0.35);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.45), inset 0 -1px 0 rgba(0, 0, 0, 0.25), 0 1px 3px rgba(0, 0, 0, 0.4);
  font-size: 12px; font-weight: 800; letter-spacing: 0.03em; line-height: 1; white-space: nowrap; text-transform: none; cursor: default;
}
#ui .badge-km svg { width: 15px; height: 15px; flex: none; }
#ui .badge-km path { fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linecap: round; }
#ui .badge-km.green { background: linear-gradient(160deg, #8ef5ae 0%, #2bb673 45%, #13813f 100%); color: #03200e; text-shadow: none; }
#ui .badge-km.blue { background: linear-gradient(160deg, #a9cdff 0%, #2f7bff 45%, #1546a8 100%); }
#ui .badge-km.purple { background: linear-gradient(160deg, #d6bcff 0%, #9b5cff 45%, #5a2bb3 100%); }
#ui .badge-km.gold { background: linear-gradient(160deg, #ffe58a 0%, #f2c230 45%, #c48f0a 100%); color: #2a1d02; text-shadow: none; }
#ui .badge-km.red { background: linear-gradient(160deg, #ffa3a3 0%, #e00a14 45%, #8f070c 100%); }
#ui .badge-km.world { background: linear-gradient(120deg, #2bb673, #2f7bff 35%, #9b5cff 60%, #ff5fa8 80%, #f7c21a); animation: apx-world-glow 2.8s ease-in-out infinite; }
/* the TGV record: the V150's silver, steel blue and violet, a light running along it */
#ui .badge-km.tgv { background: linear-gradient(100deg, #5a2bb3 0%, #2f5fd0 30%, #c9d3e6 55%, #2f5fd0 80%, #5a2bb3 100%); background-size: 220% 100%; animation: apx-tgv-run 2.2s linear infinite; }
@keyframes apx-tgv-run { from { background-position: 100% 0; } to { background-position: -120% 0; } }
@keyframes apx-world-glow { 50% { box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.45), 0 0 9px rgba(155, 92, 255, 0.85); } }
@media (prefers-reduced-motion: reduce) { #ui .badge-km.world, #ui .badge-km.tgv { animation: none; } }
#ui .apex-account h2 .badge-km { height: 24px; padding: 0 8px 0 5px; font-size: 14px; }
#ui .apex-account h2 .badge-km svg { width: 19px; height: 19px; }
/* the Badges tab (renderBadgeWall) */
#ui .apex-account .badge-wall { display: flex; flex-direction: column; gap: 6px; margin-bottom: 14px; }
#ui .apex-account .badge-tile {
  display: flex; align-items: flex-start; gap: 12px; width: 100%; box-sizing: border-box; padding: 10px 12px; border: none;
  border-radius: var(--apx-r-md, 12px); text-align: left; font: inherit; color: var(--apx-fg, #f3f5f8);
  background-color: var(--apx-fill, rgba(255, 255, 255, 0.055));
}
#ui .apex-account button.badge-tile { cursor: pointer; }
#ui .apex-account button.badge-tile:hover { background-color: var(--apx-ink-700, #222835); }
#ui .apex-account .badge-tile .mark { flex: none; display: flex; min-width: 58px; padding-top: 1px; }
#ui .apex-account .badge-tile .text { flex: 1; min-width: 0; }
#ui .apex-account .badge-tile .name { font-size: 15px; font-weight: 700; }
#ui .apex-account .badge-tile .how { font-size: 12px; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-account .badge-tile .progress { height: 4px; margin: 6px 0 3px 0; border-radius: 2px; overflow: hidden; background-color: rgba(255, 255, 255, 0.1); }
#ui .apex-account .badge-tile .progress span { display: block; height: 100%; border-radius: 2px; background-color: var(--apx-accent, #e00a14); }
#ui .apex-account .badge-tile .shown { margin-top: 3px; font-size: 12px; font-weight: 700; color: var(--apx-accent, #e00a14); }
#ui .apex-account .badge-tile.locked .mark, #ui .apex-account .badge-circuit .place.locked { filter: grayscale(1); opacity: 0.35; }
#ui .apex-account .badge-tile.selected, #ui .apex-account .badge-circuit .place.selected {
  background-color: var(--apx-accent-soft, rgba(224, 10, 20, 0.18)); box-shadow: inset 0 0 0 2px var(--apx-accent, #e00a14);
}
#ui .apex-account .badge-circuits { display: flex; flex-direction: column; gap: 6px; margin-bottom: 14px; }
#ui .apex-account .badge-circuit {
  display: flex; align-items: center; gap: 6px; padding: 6px 8px 6px 12px; border-radius: var(--apx-r-md, 12px);
  background-color: var(--apx-fill, rgba(255, 255, 255, 0.055));
}
#ui .apex-account .badge-circuit .name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 14px; font-weight: 600; color: var(--apx-fg, #f3f5f8); }
#ui .apex-account .badge-circuit .place { display: inline-flex; padding: 4px; border: none; border-radius: 8px; background: none; }
#ui .apex-account .badge-circuit button.place { cursor: pointer; }
#ui .apex-account .badge-circuit button.place:hover { background-color: var(--apx-ink-700, #222835); }
#ui .apex-account .badge-tile .badge-podium, #ui .apex-account .badge-tile .badge-km, #ui .apex-account .badge-tile .verified,
#ui .apex-account .badge-circuit .badge-podium { cursor: inherit; }
/* a badge just won (announceBadge): at the top of the screen, a few seconds */
#ui .apex-badge-toast {
  position: absolute; top: 22px; left: 50%; z-index: 102; transform: translateX(-50%); display: flex; align-items: center; gap: 16px;
  padding: 12px 22px 12px 16px; border-radius: 16px; pointer-events: auto; cursor: pointer; font-family: var(--apx-font, sans-serif);
  color: var(--apx-fg, #f3f5f8); background-color: var(--apx-glass-strong, rgba(10, 12, 17, 0.92));
  box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)), 0 0 0 2px var(--apx-accent, #e00a14), var(--apx-shadow, 0 18px 50px rgba(0, 0, 0, 0.45));
  animation: apx-badge-in 0.5s cubic-bezier(0.2, 1.4, 0.4, 1); transition: opacity 0.5s, transform 0.5s;
}
#ui .apex-badge-toast.gone { opacity: 0; transform: translate(-50%, -14px); }
@keyframes apx-badge-in { from { opacity: 0; transform: translate(-50%, -18px) scale(0.92); } }
@media (prefers-reduced-motion: reduce) { #ui .apex-badge-toast { animation: none; transition: none; } }
#ui .apex-badge-toast .mark { display: flex; padding: 0 12px; }
#ui .apex-badge-toast .mark .badge-km { transform: scale(1.7); }
#ui .apex-badge-toast .title { font-size: 12px; font-weight: 800; letter-spacing: 0.1em; text-transform: uppercase; color: var(--apx-accent, #e00a14); }
#ui .apex-badge-toast .name { font-size: 19px; font-weight: 800; }
#ui .apex-badge-toast .sub { font-size: 13px; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-account .editor h3 { margin-top: 16px; }
#ui .apex-account .editor .flag-search { width: 100%; box-sizing: border-box; margin-bottom: 8px; }
#ui .apex-account .editor h3 .picked { font-weight: 400; letter-spacing: 0.04em; text-transform: none; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-account .flags { position: relative; display: grid; grid-template-columns: 1fr 1fr; gap: 6px; max-height: 210px; overflow-y: auto; margin-bottom: 4px; padding-right: 4px; }
#ui .apex-account .flag-option, #ui .apex-account .badge-option {
  display: flex; align-items: center; gap: 8px; min-width: 0; padding: 8px 10px; border-radius: var(--apx-r-md, 12px); text-align: left;
}
#ui .apex-account .flag-option span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
#ui .apex-account .flag-option.selected, #ui .apex-account .badge-option.selected {
  background-color: var(--apx-accent-soft, rgba(224, 10, 20, 0.18)); box-shadow: inset 0 0 0 2px var(--apx-accent, #e00a14);
}
#ui .apex-account .badge-list { display: flex; flex-direction: column; gap: 6px; margin-bottom: 8px; }
#ui .apex-account .editor .actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 6px; }
#ui .apex-account h2 > span:first-child { overflow: hidden; text-overflow: ellipsis; }
#ui .apex-account .player-id {
  margin-top: 8px; padding: 3px 10px; font-size: 13px; font-weight: 700; letter-spacing: 0.08em;
  color: var(--apx-fg, #f3f5f8); background-color: var(--apx-ink-700, #222835);
}
#ui .apex-account span.player-id { display: inline-block; padding: 3px 10px; border-radius: var(--apx-r-pill, 999px); }
#ui .apex-account .garage-visit {
  display: flex; align-items: center; gap: 8px; margin-top: 10px; padding: 8px 14px; border: none; border-radius: var(--apx-r-pill, 999px); cursor: pointer;
  font: inherit; font-size: 14px; font-weight: 700; color: var(--apx-fg, #f3f5f8); background-color: var(--apx-fill, rgba(255, 255, 255, 0.08));
  box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09));
}
#ui .apex-account .garage-visit:hover:not(:disabled) { background-color: var(--apx-accent, #e00a14); color: var(--apx-accent-ink, #fff); }
#ui .apex-account .garage-visit:disabled { cursor: default; opacity: 0.45; }
#ui .apex-account .garage-visit img { width: 18px; height: 18px; filter: brightness(0) invert(1); }
#ui .apex-account .made { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 14px; }
#ui .apex-account .made .chip, #ui .apex-account .tag {
  padding: 5px 12px; border-radius: var(--apx-r-pill, 999px); font-size: 13px;
  color: var(--apx-fg, #f3f5f8); background-color: var(--apx-fill, rgba(255, 255, 255, 0.055));
}
#ui .track-info-ui .track-author > span.apex-author {
  display: inline-flex; align-items: center; gap: 5px; cursor: pointer; pointer-events: auto;
  text-decoration: underline; text-decoration-color: var(--apx-accent, #e00a14); text-underline-offset: 3px;
}
#ui .track-info-ui .track-author > span.apex-author:hover { color: var(--apx-accent, #e00a14); }
#ui .track-info-ui .track-author .verified { display: inline-flex; width: 16px; height: 16px; color: #f7c21a; }
#ui .track-info-ui .track-author .verified svg { width: 100%; height: 100%; }
#ui .track-info-ui .track-author .verified.vip { width: 25px; height: 16px; }
#ui .apex-account .card-tabs { display: flex; gap: 6px; margin: 12px 22px 0 22px; padding: 4px; border-radius: var(--apx-r-pill, 999px); background-color: var(--apx-fill, rgba(255, 255, 255, 0.055)); }
#ui .apex-account .card-tabs button { flex: 1; background: none; }
#ui .apex-account .card-tabs button.active { background-color: var(--apx-ink-700, #222835); font-weight: 600; }
#ui .apex-account .card-tabs .count {
  display: inline-block; min-width: 18px; margin-left: 8px; padding: 1px 5px; border-radius: 999px; box-sizing: border-box;
  font-size: 12px; font-weight: 700; color: var(--apx-accent-ink, #fff); background-color: var(--apx-accent, #e00a14);
}
#ui .apex-account .add-friend { flex-direction: row; gap: 8px; margin-bottom: 6px; }
#ui .apex-account .add-friend input { flex: 1; min-width: 0; font-size: 15px; }
#ui .apex-account .friends-list { color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); font-size: 14px; }
#ui .apex-account .friends-list h3 { margin: 14px 0 8px 0; color: var(--apx-fg, #f3f5f8); }
#ui .apex-account .friend { display: flex; align-items: center; gap: 12px; padding: 8px 10px; margin-bottom: 6px; border-radius: var(--apx-r-md, 12px); background-color: var(--apx-fill, rgba(255, 255, 255, 0.055)); }
#ui .apex-account .friend { cursor: pointer; outline: none; transition: background-color 0.15s; }
#ui .apex-account .friend:hover, #ui .apex-account .friend:focus-visible { background-color: var(--apx-fill-hover, rgba(255, 255, 255, 0.11)); }
#ui .apex-account > .panel > .back {
  align-self: flex-start; margin: 12px 0 -6px 16px; padding: 5px 12px; font-size: 13px; border-radius: var(--apx-r-pill, 999px);
}
#ui .apex-account .friend .car {
  flex: none; width: 46px; height: 46px; border-radius: 50%; object-fit: cover;
  background: radial-gradient(circle at 50% 45%, #4a5266, #1c2029 75%);
}
#ui .apex-account .friend.offline .car { opacity: 0.55; }
#ui .apex-account .friend .text { flex: 1; min-width: 0; }
#ui .apex-account .friend .name { display: flex; align-items: center; gap: 6px; font-size: 15px; font-weight: 700; color: var(--apx-fg, #f3f5f8); white-space: nowrap; }
#ui .apex-account .friend .name > span:not(.verified) { overflow: hidden; text-overflow: ellipsis; }
#ui .apex-account .friend .flag { width: 18px; }
#ui .apex-account .friend .sub { font-size: 12px; }
#ui .apex-account .friend .presence { display: flex; align-items: center; gap: 6px; font-size: 12px; }
#ui .apex-account .friend .presence::before { content: ""; width: 7px; height: 7px; border-radius: 50%; background-color: var(--apx-fg-subtle, rgba(243, 245, 248, 0.35)); }
#ui .apex-account .friend .presence.menu::before, #ui .apex-account .friend .presence.playing::before { background-color: #4ff0a1; }
#ui .apex-account .friend .presence.hosting { color: var(--apx-fg, #f3f5f8); font-weight: 600; }
#ui .apex-account .friend .presence.hosting::before { background-color: var(--apx-accent, #e00a14); }
#ui .apex-account .friend .actions { display: flex; gap: 6px; }
#ui .apex-account .friend .actions button { padding: 7px 12px; font-size: 13px; }
#ui .apex-account .friend .actions .remove { width: 30px; height: 30px; padding: 0; border-radius: 50%; }
#ui .apex-account .friend .actions .danger { color: #fff; background-color: #b3261e; }
#ui .apex-account > .panel { position: relative; }
#ui .apex-account .apx-confirm {
  position: absolute; inset: 0; z-index: 5; display: flex; align-items: center; justify-content: center;
  border-radius: inherit; background-color: rgba(0, 0, 0, 0.55);
}
#ui .apex-account .apx-confirm .box {
  width: calc(100% - 48px); padding: 18px 20px; border-radius: var(--apx-r-md, 12px); background-color: rgba(16, 18, 24, 0.98);
  box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)), 0 10px 30px rgba(0, 0, 0, 0.5);
}
#ui .apex-account .apx-confirm p { margin: 0 0 16px 0; font-size: 15px; line-height: 1.4; }
#ui .apex-account .apx-confirm .row { justify-content: flex-end; margin: 0; }
#ui .apex-account .apx-confirm .danger { color: #fff; background-color: #b3261e; }
#ui .apex-account .badge-count { display: flex; align-items: center; justify-content: space-between; gap: 10px; margin-bottom: 4px; }
#ui .apex-account .badge-count .state { margin: 0; }
#ui .apex-account .account-line { margin: 4px 0 0 0; }
#ui .menu-ui .apex-profile.requests::after {
  content: ""; position: absolute; top: 4px; left: 48px; width: 12px; height: 12px; border-radius: 50%;
  background-color: var(--apx-accent, #e00a14); box-shadow: 0 0 0 2px var(--apx-glass-strong, rgba(10, 12, 17, 0.92));
}
#ui .apex-account-toast {
  position: absolute; left: 50%; bottom: 24px; z-index: 101; transform: translateX(-50%); display: flex; align-items: center; gap: 12px;
  padding: 10px 12px 10px 20px; border-radius: var(--apx-r-pill, 999px); pointer-events: auto; font-family: var(--apx-font, sans-serif); font-size: 15px;
  color: var(--apx-fg, #f3f5f8); background-color: var(--apx-glass-strong, rgba(10, 12, 17, 0.92));
  box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)), var(--apx-shadow, 0 18px 50px rgba(0, 0, 0, 0.45));
}
#ui .apex-account-toast button {
  padding: 6px 14px; border: none; border-radius: var(--apx-r-pill, 999px); cursor: pointer; font: inherit; font-size: 14px;
  color: var(--apx-fg, #f3f5f8); background-color: var(--apx-fill, rgba(255, 255, 255, 0.055));
}
#ui .apex-account-toast button:first-of-type { color: var(--apx-accent-ink, #fff); background-color: var(--apx-accent, #e00a14); }
#ui .apex-account-toast button:last-of-type { color: var(--apx-fg, #f3f5f8); background-color: var(--apx-fill, rgba(255, 255, 255, 0.055)); }
#ui.apex-has-ingame .apex-room-board { top: 80px; }
#ui .apex-account.docked {
  align-items: flex-end; justify-content: flex-end; padding: 84px calc(16px + var(--safe-area-horizontal, 0px)) 96px 16px;
  background: none; pointer-events: none;
}
#ui .apex-account.docked > .panel { pointer-events: auto; width: min(420px, calc(100% - 32px)); }
#ui .apex-ingame { position: absolute; top: 14px; right: calc(16px + var(--safe-area-horizontal, 0px)); z-index: 99; pointer-events: auto; font-family: var(--apx-font, sans-serif); }
/* the ☰ on the left, the car in its frame on the right (2.26) */
#ui .apex-ingame > .badge {
  position: relative; display: flex; flex-direction: row-reverse; align-items: center; gap: 10px; padding: 5px 5px 5px 14px; border: none; cursor: pointer;
  border-radius: var(--apx-r-pill, 999px); color: var(--apx-fg, #f3f5f8); background-color: var(--apx-glass-strong, rgba(10, 12, 17, 0.92));
  box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)), var(--apx-shadow, 0 18px 50px rgba(0, 0, 0, 0.45));
}
#ui .apex-ingame > .badge:hover { background-color: var(--apx-ink-700, #222835); }
#ui .apex-ingame .car {
  width: 44px; height: 44px; border-radius: 50%; object-fit: cover;
  background: radial-gradient(circle at 50% 45%, #4a5266, #1c2029 75%); box-shadow: 0 0 0 2px var(--apx-accent, #e00a14);
}
#ui .apex-ingame img.car.framed { margin: -2px; border: 2px solid transparent; box-shadow: none; background: radial-gradient(circle at 50% 45%, #4a5266, #1c2029 75%) padding-box, var(--apx-frame) border-box; }
#ui .apex-ingame .burger { width: 24px; height: 24px; }
#ui .apex-ingame .burger path { fill: none; stroke: currentColor; stroke-width: 2.4; stroke-linecap: round; }
#ui .apex-ingame.requests > .badge::after {
  content: ""; position: absolute; top: 3px; right: 3px; width: 12px; height: 12px; border-radius: 50%;
  background-color: var(--apx-accent, #e00a14); box-shadow: 0 0 0 2px var(--apx-glass-strong, rgba(10, 12, 17, 0.92));
}
#ui .apex-ingame > .menu {
  position: absolute; top: calc(100% + 8px); right: 0; display: flex; flex-direction: column; gap: 2px; min-width: 240px; padding: 6px;
  border-radius: var(--apx-r-md, 12px); background-color: var(--apx-glass-strong, rgba(10, 12, 17, 0.96));
  box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)), var(--apx-shadow, 0 18px 50px rgba(0, 0, 0, 0.45));
}
#ui .apex-ingame .item {
  display: flex; align-items: center; gap: 10px; padding: 10px 12px; border: none; border-radius: var(--apx-r-sm, 8px); cursor: pointer;
  font: inherit; font-size: 15px; font-weight: 600; text-align: left; color: var(--apx-fg, #f3f5f8); background: none;
}
#ui .apex-ingame .item:hover:not(:disabled) { background-color: var(--apx-fill, rgba(255, 255, 255, 0.08)); }
#ui .apex-ingame .item:disabled { opacity: 0.4; cursor: default; }
#ui .apex-ingame .item .label { flex: 1; }
#ui .apex-ingame .item .count { padding: 1px 7px; border-radius: 999px; font-size: 12px; color: #fff; background-color: var(--apx-accent, #e00a14); }
#ui .apex-shortcut .apex-fixed-key { cursor: default; pointer-events: none; }
#ui .apex-ingame kbd {
  padding: 2px 7px; border-radius: 5px; font-family: inherit; font-size: 12px; font-weight: 700;
  color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.25));
}
#ui .apex-tutorial-done {
  position: absolute; left: 50%; bottom: 120px; z-index: 102; transform: translateX(-50%); padding: 16px 34px; border: none; cursor: pointer;
  border-radius: var(--apx-r-pill, 999px); pointer-events: auto; font-family: var(--apx-font, sans-serif); font-size: 22px; font-weight: 800;
  color: var(--apx-accent-ink, #fff); background-color: var(--apx-accent, #e00a14); box-shadow: var(--apx-shadow, 0 18px 50px rgba(0, 0, 0, 0.45));
  animation: apex-alert-in 0.3s ease-out;
}
#ui .track-info-ui > .side-panel.apex-ghosts > .opponents-title,
#ui .track-info-ui > .side-panel.apex-ghosts > .opponents-container { display: none; }
#ui .track-info-ui > .side-panel > .apex-ghost-panel {
  display: flex; flex-direction: column; gap: 8px; margin: auto 12px 12px; padding: 14px; border-radius: var(--apx-r-lg, 14px);
  font-family: var(--apx-font, sans-serif); color: var(--apx-fg, #f3f5f8); background-color: var(--apx-fill, rgba(255, 255, 255, 0.04));
  box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09));
}
#ui .track-info-ui > .side-panel > .apex-ghost-panel ~ .button.watch { margin-top: 0; }
#ui .leaderboard-ui > .container > button.main.selected { box-shadow: inset 0 0 0 2px var(--apx-accent, #e00a14); }
#ui .apex-ghost-panel .title {
  font-size: 13px; font-weight: 600; letter-spacing: 0.22em; text-transform: uppercase; text-align: center; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.62));
}
#ui .apex-ghost-panel .hint { margin: 0; font-size: 15px; line-height: 1.35; text-align: center; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-ghost-panel .hint.warn { color: var(--apx-accent, #e00a14); }
#ui .apex-ghost-panel .who { display: flex; align-items: center; justify-content: center; gap: 10px; }
#ui .apex-ghost-panel .who .name { font-size: 20px; font-weight: 800; overflow-wrap: anywhere; }
#ui .apex-ghost-panel .who .off {
  width: 28px; height: 28px; padding: 0; border: none; border-radius: 50%; cursor: pointer; font: inherit; font-size: 13px;
  color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); background-color: var(--apx-fill, rgba(255, 255, 255, 0.08));
}
#ui .apex-ghost-panel .who .off:hover { color: var(--apx-fg, #f3f5f8); }
#ui .apex-ghost-panel .row { display: flex; gap: 8px; }
#ui .apex-ghost-panel .row > .button { flex: 1 1 0; min-width: 0; }
#ui .apex-ghost-panel .button {
  margin: 0; height: 44px; padding: 0 12px; border-radius: var(--apx-r-md, 12px); font-size: 14px; font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase;
}
#ui .apex-ghost-panel .button:disabled { cursor: default; opacity: 0.5; }
#ui .apex-board-pick {
  position: absolute; inset: 0; z-index: 103; display: flex; align-items: center; justify-content: center; pointer-events: auto;
  background-color: rgba(8, 10, 14, 0.55); font-family: var(--apx-font, sans-serif);
}
#ui .apex-board-pick .card {
  display: flex; flex-direction: column; gap: 10px; width: min(380px, calc(100% - 32px)); padding: 20px; border-radius: var(--apx-r-md, 12px);
  color: var(--apx-fg, #f3f5f8); background-color: var(--apx-glass-strong, rgba(10, 12, 17, 0.96));
  box-shadow: inset 0 0 0 1px var(--apx-line, rgba(255, 255, 255, 0.09)), var(--apx-shadow, 0 18px 50px rgba(0, 0, 0, 0.45));
}
#ui .apex-board-pick .name { margin-bottom: 4px; font-size: 22px; font-weight: 800; overflow-wrap: anywhere; }
#ui .apex-board-pick button {
  padding: 11px 16px; border: none; border-radius: var(--apx-r-pill, 999px); cursor: pointer; font: inherit; font-size: 16px; font-weight: 700;
  color: var(--apx-fg, #f3f5f8); background-color: var(--apx-fill, rgba(255, 255, 255, 0.08));
}
#ui .apex-board-pick button.primary { color: var(--apx-accent-ink, #fff); background-color: var(--apx-accent, #e00a14); }
#ui .apex-board-pick button.cancel { background: none; font-weight: 500; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-board-pick button:disabled { cursor: default; opacity: 0.5; }
#ui .apex-board-pick .hint { margin: 2px 0 0; font-size: 13px; line-height: 1.4; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-alert {
  position: absolute; left: 50%; top: 84px; z-index: 102; transform: translateX(-50%); display: flex; align-items: center; gap: 16px;
  min-width: 300px; max-width: min(520px, calc(100% - 32px)); padding: 12px 14px 12px 18px; border-radius: var(--apx-r-sm, 8px);
  pointer-events: auto; font-family: var(--apx-font, sans-serif); color: var(--apx-fg, #f3f5f8);
  background-color: var(--apx-glass-strong, rgba(10, 12, 17, 0.92)); border-left: 6px solid var(--apx-accent, #e00a14);
  box-shadow: var(--apx-shadow, 0 18px 50px rgba(0, 0, 0, 0.45)); animation: apex-alert-in 0.25s ease-out; transition: opacity 0.4s, transform 0.4s;
}
#ui .apex-alert.pit { border-left-color: #f2c230; }
#ui .apex-alert.gone { opacity: 0; transform: translate(-50%, -12px); }
@keyframes apex-alert-in { from { opacity: 0; transform: translate(-50%, -12px); } }
@media (prefers-reduced-motion: reduce) { #ui .apex-alert { animation: none; transition: none; } }
#ui .apex-alert .words { flex: 1; min-width: 0; }
#ui .apex-alert .title { font-size: 18px; font-weight: 800; letter-spacing: 0.06em; text-transform: uppercase; }
#ui .apex-alert.pit .title { color: #f2c230; }
#ui .apex-alert .text { margin-top: 2px; font-size: 14px; color: var(--apx-fg-muted, rgba(243, 245, 248, 0.75)); }
#ui .apex-alert button {
  padding: 7px 16px; border: none; border-radius: var(--apx-r-pill, 999px); cursor: pointer; font: inherit; font-size: 14px; font-weight: 700;
  color: var(--apx-accent-ink, #fff); background-color: var(--apx-accent, #e00a14);
}
`;

  window.addEventListener('DOMContentLoaded', () => {
    document.head.appendChild(document.createElement('style')).textContent = STYLE;
    // the badge comes with the home screen, and its car once the home screen's buttons are shown
    let shown = null;
    new MutationObserver(() => {
      addBadge();
      linkAuthor();
      const now = homeReady();
      if (now !== shown) { shown = now; scheduleBadge(); sendPresence(); checkRequired(); }   // friends see whether the player is in the menu
    }).observe(document.getElementById('ui'), { childList: true, subtree: true, attributes: true, attributeFilter: ['class'] });
  });
  setInterval(() => { if (overlay != null && account != null && tab === 'profile' && !syncing) render(); }, 30000);   // "synced x min ago"

  window.ApexAccount = {
    ready, sync, open,
    boardEntry,                              // a time of a leaderboard clicked (patch_bundle.js, 2.26)
    boardWatch,                              // the times a track page's Watch replays (patch_bundle.js, 2.27)
    driving: tutorialFrame,                  // the car being driven, every frame (patch_bundle.js): the tutorial's end, the in-game badge
    shortcuts,                               // GoofyTrack's shortcuts, in the settings menu (patch_bundle.js)
    presence: () => sendPresence(),          // the room changed (apex-lobby.js): friends see it at once
    get name() { return account?.name ?? null; },
    get id() { return account?.id ?? null; },     // the account's number, told to the players of a room (apex-room.js)
    // the profile picked in the game { token, nickname, countryCode, carStyle } or null (apex-tournament.js)
    profile: () => currentProfile(),
    // the players ranked on one stat of their card (apex-rankings.js, 2.26): { players, top: [...], me }; logged in,
    // the server also says where the player stands
    rankings: stat => call('GET', 'account/rankings?stat=' + encodeURIComponent(stat), null, account?.session),
    // a player's statuses next to their name ({ verified, vip }: the server's), as on the cards (2.26)
    statusMarks: (parent, player) => statusMarks(parent, statusOfPlayer(player)),
    // by account number (apex-room.js): the marks next to a name, and the statuses known now ({ creator, vip } or null)
    markName,
    cachedStatus: id => (Number.isSafeInteger(id) && id > 0 ? cachedStatus(id) : null),
    // a player's card by account number, from the room's player list (apex-room.js); null: a player with no account
    openPlayer: id => {
      if (Number.isSafeInteger(id) && id > 0) return openPlayer(id);
      notify(tr('Ce joueur n\'est pas connecté à un compte GoofyTrack.', 'This player is not logged in to a GoofyTrack account.'));
    },
    // the garage's unlockable items this account owns (apex-rarity.js), as the server last said
    get unlocks() { return Array.isArray(account?.unlocks) ? account.unlocks : []; },
    // the Goofy Coins (2.27): the balance as the server last said ({ coins, frags, free, inv, rules... } or null), the
    // items owned ('pattern:12'..., null while unknown: nothing locked), and the requests of apex-economy.js
    get economy() { return account?.eco ?? null; },
    get inventory() { return Array.isArray(account?.eco?.inv) ? account.eco.inv : null; },
    economyCall,
    // the friends and where they are (apex-home.js, 2.30): { friends: [{ id, nickname, online, state, room... }] } or null
    friends: () => (account ? call('GET', '/account/friends', null, account.session).catch(() => null) : Promise.resolve(null)),
    joinRoom: code => joinRoom(code),
    // a player's car in their frame, and their name with flag and marks, as in the friends list (apex-home.js)
    avatar: (img, f) => {
      img.src = 'images/car_thumbnail_placeholder.png';
      img.draggable = false;
      if (f?.carStyle && homeReady()) showCar(img, f.carStyle, false);
      paintFrame(img, frameOfPlayer(f));
    },
    nameTag: (parent, f) => { flag(parent, f?.countryCode); el(parent, 'span', null, f?.nickname ?? '?'); nameMarks(parent, statusOfPlayer(f), badgesOfPlayer(f)); },
    openFriends,
    carImage,                                // a car style drawn from a point of view (apex-economy.js)
    // a creator gives coins to a player by number, or takes some (from the console: ApexAccount.giveCoins(42, 500))
    giveCoins: (id, coins) => economyCall('POST', '/account/coins', { id, coins }),
    // a creator gives an unlockable item to a player by number, or takes it back (from the console:
    // ApexAccount.unlock('mp4_7a', 42) or ApexAccount.unlock('mp4_7a', 42, false)); the server checks who asks
    unlock: async (item, id, give = true) => {
      if (account == null) throw new Error('not logged in');
      const out = await call('POST', '/account/unlock', { item, id, give }, account.session);
      if (out.id === account.id) sendPresence();
      return out;
    },
    // added to the multiplayer server's address when hosting a room (patch_bundle.js): friends see the room
    hostQuery: () => (account ? '&account=' + account.session : ''),
    // a creator of GoofyTrack (the server's CREATOR_IDS): the special tournaments are theirs (apex-tournament.js); the
    // server checks the session sent with them
    creator: () => account?.verified === 'creator',
    creatorSession: () => (account?.verified === 'creator' ? account.session : null),
  };
})();
