// Parity test: the JS server (sources/server/server.js) and the Rust one (goofy-server) side by side.
//
// Both start on their own port with an empty data folder of their own and no GITHUB_TOKEN (local files). The same
// requests go to both, covering every route and the WebSocket protocol; the answers are compared (status, the headers
// the game reads, the body), once what is random or tied to the clock is put aside (sessions, codes, ids, dates, the
// cards drawn). Then the files each one saved are compared, and each server is restarted on the files the JS one
// wrote, to check the Rust one reads them as they are.
//
//   cargo build -p goofy-server && node crates/goofy-server/tests/parity/parity.mjs [path to goofy-server]
//   (or: cargo test -p goofy-server --test parity -- --ignored)
//
// The JS server needs its `ws` package: it is installed (npm) into the temporary copy of sources/server.
import { spawn, execSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const crate = path.resolve(here, '../..');
const repo = path.resolve(crate, '../..');
const exe = process.platform === 'win32' ? '.exe' : '';
const rustBin = process.argv[2] || process.env.GOOFY_SERVER_BIN || path.join(repo, 'target', 'debug', 'goofy-server' + exe);
if (!fs.existsSync(rustBin)) { console.error(`no ${rustBin}: cargo build -p goofy-server first`); process.exit(2); }

// ---------------------------------------------------------------- the two servers
const work = fs.mkdtempSync(path.join(os.tmpdir(), 'goofy-parity-'));
const nodeDir = path.join(work, 'node'), rustDir = path.join(work, 'rust');
fs.mkdirSync(nodeDir); fs.mkdirSync(rustDir);
for (const f of fs.readdirSync(path.join(repo, 'sources', 'server'))) {
  if (/\.(js|json)$/.test(f) && !['records.json', 'accounts.json', 'tournaments.json'].includes(f)) fs.copyFileSync(path.join(repo, 'sources', 'server', f), path.join(nodeDir, f));
}
for (const f of fs.readdirSync(path.join(crate, 'data'))) fs.copyFileSync(path.join(crate, 'data', f), path.join(nodeDir, f));
const cachedModules = path.join(repo, 'sources', 'server', 'node_modules');
if (fs.existsSync(path.join(cachedModules, 'ws'))) fs.cpSync(cachedModules, path.join(nodeDir, 'node_modules'), { recursive: true });
else execSync('npm install --no-audit --no-fund --loglevel=error', { cwd: nodeDir, stdio: 'inherit', shell: true });

const baseEnv = { ...process.env };
for (const k of ['GITHUB_TOKEN', 'GIST_ID', 'ACCOUNTS_GIST_ID', 'TOURNAMENTS_GIST_ID', 'RECORDS_FILE', 'ACCOUNTS_FILE', 'TOURNAMENTS_FILE', 'RENDER',
  'ICE_SERVERS', 'UNLOCKS', 'RESERVED_IDS', 'REMOVED_ACCOUNTS', 'RENAMED_ACCOUNTS', 'CREATOR_IDS', 'VIP_IDS', 'NICKNAMES', 'PURGED_RECORDS', 'GOOFY_DATA_DIR', 'GOOFY_STATIC_DIR']) delete baseEnv[k];
const PORTS = { node: 18000 + Math.floor(Math.random() * 1000), rust: 19000 + Math.floor(Math.random() * 1000) };

const children = [];
function start(side, dataDir) {
  const env = { ...baseEnv, PORT: String(PORTS[side]) };
  let child;
  if (side === 'node') child = spawn(process.execPath, ['server.js'], { cwd: dataDir, env, stdio: ['ignore', 'pipe', 'pipe'] });
  else child = spawn(rustBin, [], { cwd: dataDir, env: { ...env, GOOFY_DATA_DIR: dataDir }, stdio: ['ignore', 'pipe', 'pipe'] });
  const log = fs.createWriteStream(path.join(work, `${side}.log`), { flags: 'a' });
  child.stdout.pipe(log); child.stderr.pipe(log);
  children.push(child);
  return child;
}
async function stop(child) {
  if (child.exitCode != null || child.signalCode != null) return;
  const done = new Promise(r => child.once('exit', r));
  child.kill(process.platform === 'win32' ? undefined : 'SIGTERM');
  await done;
}
const sleep = ms => new Promise(r => setTimeout(r, ms));
async function ready(side) {
  for (let i = 0; i < 200; i++) {
    try {
      const t = await (await fetch(`http://127.0.0.1:${PORTS[side]}/health`)).text();
      if (/records on .* account\(s\)/.test(t)) {
        const tt = await fetch(`http://127.0.0.1:${PORTS[side]}/tournaments`);
        if (tt.status === 200) return;
      }
    } catch {}
    await sleep(100);
  }
  throw new Error(`${side} server did not come up (see ${work})`);
}

// ---------------------------------------------------------------- comparing
const ISO = /^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z$/;
const RANDOM_KEYS = new Set(['session', 'key', 'inviteCode', 'code', 'room', 'salt', 'hash']);
// what is random or tied to the clock, put aside; `draws`: the garage items and counters the crates change
function normalize(v, draws = false, keyName = '') {
  if (Array.isArray(v)) return v.map(x => normalize(x, draws, keyName));
  if (v && typeof v === 'object') {
    const out = {};
    for (const [k, x] of Object.entries(v)) {
      if (draws && ['inv', 'dups', 'pity', 'copies'].includes(k)) out[k] = '<drawn>';
      else if (draws && k === 'items' && Array.isArray(x)) out[k] = x.map(i => (i && typeof i === 'object' ? { id: '<item>', rarity: typeof i.rarity, duplicate: typeof i.duplicate } : i));
      else out[k] = normalize(x, draws, k);
    }
    return out;
  }
  if (typeof v === 'string') {
    if (ISO.test(v)) return '<iso>';
    if (RANDOM_KEYS.has(keyName)) return `<${keyName}>`;
    if (/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/.test(v)) return '<uuid>';
    if (keyName === 'id' && /^[0-9a-f]{12}$/.test(v)) return '<listing>';
    if (keyName === 'listing') return '<listing>';
  }
  if (typeof v === 'number' && v > 1.7e12 && v < 2.2e12) return '<ms>';
  return v;
}
const HEADERS = ['content-type', 'cache-control', 'access-control-allow-origin', 'access-control-allow-methods', 'access-control-allow-headers', 'access-control-max-age'];

const results = { passed: 0, failed: [] };
function compare(label, a, b) {
  const x = JSON.stringify(a), y = JSON.stringify(b);
  if (x === y) results.passed++;
  else results.failed.push({ label, node: x.slice(0, 1500), rust: y.slice(0, 1500) });
}

// per side: sessions and anything else learned from the answers
const ctx = { node: { s: {}, listing: {} }, rust: { s: {}, listing: {} } };
async function call(side, r) {
  const headers = { ...(r.headers || {}) };
  let body;
  if (r.json !== undefined) { body = typeof r.json === 'string' ? r.json : JSON.stringify(r.json); headers['Content-Type'] = 'application/json'; }
  if (r.form) { body = new URLSearchParams(r.form).toString(); headers['Content-Type'] = 'application/x-www-form-urlencoded'; }
  if (r.as) headers.Authorization = 'Bearer ' + ctx[side].s[r.as];
  const res = await fetch(`http://127.0.0.1:${PORTS[side]}${r.path}`, { method: r.method || 'GET', headers, body });
  const text = await res.text();
  let parsed = text;
  if ((res.headers.get('content-type') || '').includes('json')) { try { parsed = JSON.parse(text); } catch {} }
  const h = {};
  for (const k of HEADERS) if (res.headers.has(k)) h[k] = res.headers.get(k);
  return { status: res.status, headers: h, body: parsed };
}
// the same request to both; `r` may depend on the side (its sessions); `after(side, answer)` learns from it
async function both(label, r, { draws = false, after, ignore } = {}) {
  const out = {};
  for (const side of ['node', 'rust']) {
    const req = typeof r === 'function' ? r(side, ctx[side]) : r;
    out[side] = await call(side, req);
    if (after) after(side, out[side].body);
  }
  const norm = x => { const n = normalize(x, draws); if (ignore) ignore(n.body); return n; };
  compare(label, norm(out.node), norm(out.rust));
  return out;
}

// ---------------------------------------------------------------- the requests
const hex = (c, n = 64) => c.repeat(n).slice(0, n);
const official = JSON.parse(fs.readFileSync(path.join(crate, 'data', 'official_tracks.json'), 'utf8'));
const modTracks = JSON.parse(fs.readFileSync(path.join(crate, 'data', 'mod_tracks.json'), 'utf8'));
const MOD = modTracks[0], GAME = official.find(t => !modTracks.includes(t)) || official[1];
const users = { a: { hash: hex('a'), token: hex('1') }, b: { hash: hex('b'), token: hex('2') }, c: { hash: hex('c'), token: hex('3') } };
const record = (u, track, frames, more = {}) => ({ userTokenHash: users[u].hash, userToken: users[u].token, nickname: 'Player ' + u, countryCode: 'fr', carStyle: 'style-' + u, trackId: track, frames: String(frames), recording: 'rec-' + u + frames, build: 'b1', ...more });
const AUTH = { shyn: hex('5'), bob: hex('6'), cara: hex('7'), dan: hex('8') };
const WRAP = 'A'.repeat(44);
const saveSession = name => (side, body) => { if (body && body.session) ctx[side].s[name] = body.session; };

async function http() {
  await both('health', { path: '/health' });
  await both('root', { path: '/' });
  await both('iceServers', { path: '/iceServers' });
  await both('iceServers POST', { method: 'POST', path: '/iceServers' });
  await both('404', { path: '/nothing' });
  await both('404 query', { path: '/nothing?x=1' });
  await both('rooms empty', { path: '/rooms?mod=b1' });
  await both('rooms none', { path: '/rooms' });
  await both('trackOfTheWeek', { path: '/trackOfTheWeek' });
  await both('trackOfTheWeek DELETE', { method: 'DELETE', path: '/trackOfTheWeek' });

  // ------------------------------------------------ records
  await both('leaderboard empty', { path: `/leaderboard?trackId=${MOD}` });
  await both('leaderboard no track', { path: '/leaderboard' });
  await both('record bad request', { method: 'POST', path: '/leaderboard', form: { trackId: 'x' } });
  await both('record bad frames', { method: 'POST', path: '/leaderboard', form: record('a', MOD, 0) });
  await both('record bad frames 2', { method: 'POST', path: '/leaderboard', form: record('a', MOD, '12.5') });
  await both('record bad recording', { method: 'POST', path: '/leaderboard', form: record('a', MOD, 1000, { recording: '' }) });
  await both('record bad profile', { method: 'POST', path: '/leaderboard', form: record('a', MOD, 1000, { nickname: '  ' }) });
  await both('record anonymous', { method: 'POST', path: '/leaderboard', form: record('a', MOD, 1000, { nickname: ' AnonYmous ' }) });
  await both('record bad country', { method: 'POST', path: '/leaderboard', form: record('a', MOD, 1000, { countryCode: 'fra' }) });
  await both('record unknown track', { method: 'POST', path: '/leaderboard', form: record('a', hex('e'), 1000) });
  await both('record a', { method: 'POST', path: '/leaderboard', form: record('a', MOD, 50000) });
  await both('record a wrong token', { method: 'POST', path: '/leaderboard', form: record('a', MOD, 40000, { userToken: hex('9') }) });
  await both('record b', { method: 'POST', path: '/leaderboard', form: record('b', MOD, 45000) });
  await both('record c', { method: 'POST', path: '/leaderboard', form: record('c', MOD, 47000, { countryCode: '' }) });
  await both('record c 2', { method: 'POST', path: '/leaderboard', form: record('c', MOD, 47000, { countryCode: 'DE' }) });
  await both('record a slower', { method: 'POST', path: '/leaderboard', form: record('a', MOD, 60000, { nickname: 'Renamed' }) });
  await both('record a better', { method: 'POST', path: '/leaderboard', form: record('a', MOD, 44000) });
  await both('record official', { method: 'POST', path: '/leaderboard', form: record('b', GAME, 30000) });
  await both('record no country', { method: 'POST', path: '/leaderboard', form: (() => { const f = record('c', GAME, 31000); delete f.countryCode; return f; })() });
  await both('leaderboard', { path: `/leaderboard?trackId=${MOD}&userTokenHash=${users.c.hash}` });
  await both('leaderboard page', { path: `/leaderboard?trackId=${MOD}&skip=1&amount=1` });
  await both('leaderboard amount 0', { path: `/leaderboard?trackId=${MOD}&skip=-3&amount=0` });
  await both('leaderboard amount x', { path: `/leaderboard?trackId=${MOD}&skip=1x&amount=500` });
  await both('user entry', { path: `/leaderboardUserEntry?trackId=${MOD}&userTokenHash=${users.b.hash}` });
  await both('user entry none', { path: `/leaderboardUserEntry?trackId=${MOD}` });
  await both('recordings', { path: '/recordings?ids=8000000000000000,8000000000000002,12,,abc' });
  await both('recordings none', { path: '/recordings' });
  await both('carStyle', { method: 'POST', path: '/carStyle', form: { userTokenHash: users.a.hash, userToken: users.a.token, trackId: GAME, frames: '33000', carStyle: 'car-a' } });
  await both('carStyle slower', { method: 'POST', path: '/carStyle', form: { userTokenHash: users.a.hash, userToken: users.a.token, trackId: GAME, frames: '34000', carStyle: 'car-x' } });
  await both('carStyle bad', { method: 'POST', path: '/carStyle', form: { userTokenHash: users.a.hash, userToken: users.a.token, trackId: GAME, frames: '34000', carStyle: '' } });
  await both('carStyles', { path: `/carStyles?trackId=${GAME}&users=${users.a.hash},${users.b.hash}` });
  await both('carStyles none', { path: '/carStyles' });
  await both('carStyle GET', { path: '/carStyle' });
  await both('leaderboard PUT', { method: 'PUT', path: '/leaderboard' });
  await both('invalidRecord unknown', { method: 'POST', path: '/invalidRecord', form: { userTokenHash: hex('d'), userToken: hex('4'), trackId: MOD, nickname: 'Player b', frames: '45000', build: 'b2' } });
  await both('invalidRecord same build', { method: 'POST', path: '/invalidRecord', form: { userTokenHash: users.a.hash, userToken: users.a.token, trackId: MOD, nickname: 'player B', frames: '45000', build: 'b1' } });
  await both('invalidRecord 1', { method: 'POST', path: '/invalidRecord', form: { userTokenHash: users.a.hash, userToken: users.a.token, trackId: MOD, nickname: 'player B', frames: '45000', build: 'b2' } });
  await both('invalidRecord 1 again', { method: 'POST', path: '/invalidRecord', form: { userTokenHash: users.a.hash, userToken: users.a.token, trackId: MOD, nickname: 'player B', frames: '45000', build: 'b2' } });
  await both('invalidRecord 2', { method: 'POST', path: '/invalidRecord', form: { userTokenHash: users.c.hash, userToken: users.c.token, trackId: MOD, nickname: 'player B', frames: '45000', build: 'b3' } });
  await both('invalidRecord none', { method: 'POST', path: '/invalidRecord', form: { userTokenHash: users.c.hash, userToken: users.c.token, trackId: MOD, nickname: 'nobody', frames: '1' } });
  await both('leaderboard after', { path: `/leaderboard?trackId=${MOD}&userTokenHash=${users.a.hash}` });

  // ------------------------------------------------ accounts
  await both('OPTIONS account', { method: 'OPTIONS', path: '/account/login' });
  await both('OPTIONS records', { method: 'OPTIONS', path: '/leaderboard' });
  await both('register bad', { method: 'POST', path: '/account/register', json: { name: 'x', auth: AUTH.shyn } });
  await both('register not json', { method: 'POST', path: '/account/register', json: 'not json' });
  await both('register null', { method: 'POST', path: '/account/register', json: 'null' });
  await both('register anonymous', { method: 'POST', path: '/account/register', json: { name: 'Anonymous', auth: AUTH.shyn } });
  await both('register removed', { method: 'POST', path: '/account/register', json: { name: 'Chloooo', auth: AUTH.shyn } });
  await both('register shyn', { method: 'POST', path: '/account/register', headers: { 'X-Forwarded-For': '10.0.0.1' }, json: { name: 'Shyn', auth: AUTH.shyn } }, { after: saveSession('shyn') });
  await both('register taken', { method: 'POST', path: '/account/register', headers: { 'X-Forwarded-For': '10.0.0.1' }, json: { name: 'SHYN', auth: AUTH.shyn } });
  await both('register bob', { method: 'POST', path: '/account/register', headers: { 'X-Forwarded-For': '10.0.0.2' }, json: { name: ' Bob ', auth: AUTH.bob } }, { after: saveSession('bob') });
  await both('register cara', { method: 'POST', path: '/account/register', headers: { 'X-Forwarded-For': '10.0.0.3' }, json: { name: 'Cara.é', auth: AUTH.cara } }, { after: saveSession('cara') });
  await both('register dan', { method: 'POST', path: '/account/register', headers: { 'X-Forwarded-For': '10.0.0.4' }, json: { name: 'dan_42', auth: AUTH.dan } }, { after: saveSession('dan') });
  for (let i = 0; i < 6; i++) await both('register limit ' + i, { method: 'POST', path: '/account/register', headers: { 'X-Forwarded-For': '10.9.9.9, 1.1.1.1' }, json: { name: 'Lim' + i, auth: AUTH.dan } });
  await both('login wrong', { method: 'POST', path: '/account/login', json: { name: 'Bob', auth: AUTH.dan } });
  await both('login unknown', { method: 'POST', path: '/account/login', json: { name: 'Nobody', auth: AUTH.dan } });
  await both('login bob', { method: 'POST', path: '/account/login', json: { name: 'bob', auth: AUTH.bob } }, { after: saveSession('bob2') });
  await both('keyname', { method: 'POST', path: '/account/keyname', json: { name: 'Bob' } });
  await both('keyname unknown', { method: 'POST', path: '/account/keyname', json: { name: 'whoever' } });
  await both('keyname bad', { method: 'POST', path: '/account/keyname', json: { name: '!' } });
  await both('not found', { path: '/account/nothing' });
  await both('no session', { path: '/account/save' });
  await both('bad session', { path: '/account/save', headers: { Authorization: 'Bearer ' + hex('f') } });
  await both('save get', { path: '/account/save', as: 'bob' });
  await both('save put bad', { method: 'PUT', path: '/account/save', as: 'bob', json: { version: 0, blob: 'not base64!' } });
  await both('save put', { method: 'PUT', path: '/account/save', as: 'bob', json: { version: 0, blob: 'QUJD' } });
  await both('save put conflict', { method: 'PUT', path: '/account/save', as: 'bob', json: { version: 0, blob: 'REVG' } });
  await both('save put string version', { method: 'PUT', path: '/account/save', as: 'bob', json: { version: '1', blob: 'REVG' } });
  await both('save get have', { path: '/account/save?have=1', as: 'bob' });
  await both('save get have other', { path: '/account/save?have=0', as: 'bob' });
  await both('save not json', { method: 'PUT', path: '/account/save', as: 'bob', json: '[1' });
  await both('password bad', { method: 'POST', path: '/account/password', as: 'bob', json: { auth: AUTH.bob, newAuth: AUTH.cara, wrap: 'x' } });
  await both('password wrong', { method: 'POST', path: '/account/password', as: 'bob', json: { auth: AUTH.dan, newAuth: AUTH.cara, wrap: WRAP } });
  await both('password', { method: 'POST', path: '/account/password', as: 'bob', json: { auth: AUTH.bob, newAuth: hex('9'), wrap: WRAP } });
  await both('login new password', { method: 'POST', path: '/account/login', json: { name: 'Bob', auth: hex('9') } });
  await both('recovery', { method: 'POST', path: '/account/recovery', as: 'bob', json: { recoveryAuth: hex('a'), wrap: WRAP + 'B' } });
  await both('recover wrong', { method: 'POST', path: '/account/recover', json: { name: 'Bob', recoveryAuth: hex('b') } });
  await both('recover none', { method: 'POST', path: '/account/recover', json: { name: 'Cara.é', recoveryAuth: hex('a') } });
  await both('recover', { method: 'POST', path: '/account/recover', json: { name: 'Bob', recoveryAuth: hex('a') } });
  await both('reset bad', { method: 'POST', path: '/account/reset', json: { name: 'Bob', recoveryAuth: hex('a'), auth: hex('c'), wrap: '' } });
  await both('reset', { method: 'POST', path: '/account/reset', json: { name: 'Bob', recoveryAuth: hex('a'), auth: hex('c'), wrap: WRAP } }, { after: saveSession('bob') });
  await both('old session gone', { path: '/account/save', as: 'bob2' });

  // presence, badges, coins
  const profile = (u, more = {}) => ({ nickname: ' Name ' + u + ' ', countryCode: 'fr', carStyle: 'car', tokenHash: users[u].hash, tokenHashes: [users[u].hash, 'nope', users[u].hash], badges: ['creator', 'km:500', 'vip', 'x'], bestTrack: MOD, frame: 'gold',
    stats: { tracks: 3, metres: 123456, timedMetres: 100000, seconds: 4000, wins: 2.5, races: -1, topKmh: 300 }, distance: 600000, driving: 20000, vmax: 5800, raceWins: 1, tournamentWins: 'x', tracksDone: 12, ...more });
  await both('presence shyn', { method: 'POST', path: '/account/presence', as: 'shyn', json: { state: 'playing', room: 'ab-cd 12', profile: profile('a') } });
  await both('presence bob', { method: 'POST', path: '/account/presence', as: 'bob', json: { state: 'menu', profile: profile('b', { frame: 'vip' }) } });
  await both('presence cara', { method: 'POST', path: '/account/presence', as: 'cara', json: { profile: profile('c', { frame: 'nope', stats: { metres: 123456, seconds: 4000, timedMetres: 200000 } }) } });
  await both('presence dan array', { method: 'POST', path: '/account/presence', as: 'dan', json: { profile: [1] } });
  await both('presence again', { method: 'POST', path: '/account/presence', as: 'shyn', json: { state: 'menu', profile: profile('a') } });
  await both('presence not object', { method: 'POST', path: '/account/presence', as: 'shyn', json: '3' });
  await both('economy', { path: '/account/economy', as: 'bob' });
  await both('finish bad', { method: 'POST', path: '/account/finish', as: 'bob', json: { trackId: 'x' } });
  await both('finish', { method: 'POST', path: '/account/finish', as: 'bob', json: { trackId: GAME } });
  await both('finish too soon', { method: 'POST', path: '/account/finish', as: 'bob', json: { trackId: GAME } });
  const week = (await call('node', { path: '/trackOfTheWeek' })).body.current;
  await both('finish weekly', { method: 'POST', path: '/account/finish', as: 'cara', json: { trackId: week.trackId } });
  await both('starter', { method: 'POST', path: '/account/starter', as: 'bob', json: { styles: ['AAAA'] } });
  await both('craft', { method: 'POST', path: '/account/craft', as: 'bob', json: { item: 'pattern:3' } });
  await both('bundle bad', { method: 'POST', path: '/account/bundle', as: 'bob', json: { bundle: 'nope' } });
  await both('bundle', { method: 'POST', path: '/account/bundle', as: 'bob', json: { bundle: 'calibra' } });
  await both('bundle owned', { method: 'POST', path: '/account/bundle', as: 'bob', json: { bundle: 'calibra' } });
  await both('bundle poor', { method: 'POST', path: '/account/bundle', as: 'dan', json: { bundle: 'calibra' } });
  await both('chest bad', { method: 'POST', path: '/account/chest', as: 'bob', json: { type: 'gold' } });
  await both('chest poor', { method: 'POST', path: '/account/chest', as: 'bob', json: { type: 'weekly' } });
  await both('chest secret none', { method: 'POST', path: '/account/chest', as: 'bob', json: { type: 'secret' } });
  await both('scrap none', { method: 'POST', path: '/account/scrap', as: 'bob', json: { item: 'pattern:3' } });
  await both('scrap bad', { method: 'POST', path: '/account/scrap', as: 'bob', json: { item: 'pattern:0' } });
  // creators
  await both('unlock not creator', { method: 'POST', path: '/account/unlock', as: 'bob', json: { id: 1, item: 'r26' } });
  await both('unlock no player', { method: 'POST', path: '/account/unlock', as: 'shyn', json: { id: 99, item: 'r26' } });
  await both('unlock bad item', { method: 'POST', path: '/account/unlock', as: 'shyn', json: { id: 3, item: 'nope' } });
  await both('unlock icon', { method: 'POST', path: '/account/unlock', as: 'shyn', json: { id: '3', item: 'mp4_7a' } });
  await both('unlock icon take', { method: 'POST', path: '/account/unlock', as: 'shyn', json: { id: 3, item: 'mp4_7a', give: false } });
  await both('unlock item', { method: 'POST', path: '/account/unlock', as: 'shyn', json: { id: 3, item: 'pattern:3' } });
  await both('unlock item 2', { method: 'POST', path: '/account/unlock', as: 'shyn', json: { id: 4, item: 'pattern:5' } });
  await both('coins bad', { method: 'POST', path: '/account/coins', as: 'shyn', json: { id: 3, coins: 0 } });
  await both('coins', { method: 'POST', path: '/account/coins', as: 'shyn', json: { id: 3, coins: 1234.9 } });
  await both('coins take', { method: 'POST', path: '/account/coins', as: 'shyn', json: { id: 4, coins: -99999 } });
  await both('coins not creator', { method: 'POST', path: '/account/coins', as: 'bob', json: { id: 3, coins: 5 } });
  // friends
  await both('friends add self', { method: 'POST', path: '/account/friends', as: 'bob', json: { action: 'add', id: 3 } });
  await both('friends add none', { method: 'POST', path: '/account/friends', as: 'bob', json: { action: 'add', id: '#77' } });
  await both('friends add', { method: 'POST', path: '/account/friends', as: 'bob', json: { action: 'add', id: '#1' } });
  await both('friends add again', { method: 'POST', path: '/account/friends', as: 'bob', json: { action: 'add', id: 1 } });
  await both('friends accept none', { method: 'POST', path: '/account/friends', as: 'cara', json: { action: 'accept', id: 1 } });
  await both('friends bob->cara', { method: 'POST', path: '/account/friends', as: 'bob', json: { action: 'add', id: 4 } });
  await both('friends bob->dan', { method: 'POST', path: '/account/friends', as: 'bob', json: { action: 'add', id: 5 } });
  await both('friends list shyn', { path: '/account/friends', as: 'shyn' });
  await both('friends accept', { method: 'POST', path: '/account/friends', as: 'shyn', json: { action: 'accept', id: 3 } });
  await both('friends decline', { method: 'POST', path: '/account/friends', as: 'cara', json: { action: 'decline', id: 3 } });
  await both('friends cancel', { method: 'POST', path: '/account/friends', as: 'bob', json: { action: 'cancel', id: 5 } });
  await both('friends bad', { method: 'POST', path: '/account/friends', as: 'bob', json: { action: 'hug', id: 5 } });
  await both('friends list bob', { path: '/account/friends', as: 'bob' });
  await both('friends remove', { method: 'POST', path: '/account/friends', as: 'bob', json: { action: 'remove', id: 1 } });
  await both('friends add back', { method: 'POST', path: '/account/friends', as: 'bob', json: { action: 'add', id: 1 } });
  await both('friends accept back', { method: 'POST', path: '/account/friends', as: 'shyn', json: { action: 'add', id: 3 } });
  // cards and rankings
  await both('player by name', { path: '/account/player?name=%20shyn' });
  await both('player by id', { path: '/account/player?id=%233', as: 'shyn' });
  await both('player by hash', { path: `/account/player?hash=${users.c.hash}`, as: 'bob' });
  await both('player none', { path: '/account/player?name=nobody' });
  await both('player self', { path: '/account/player?id=3', as: 'bob' });
  for (const stat of ['metres', 'avgSpeed', 'wins', 'topKmh', 'nope']) await both('rankings ' + stat, { path: `/account/rankings?stat=${stat}`, as: 'bob' });
  await both('rankings none', { path: '/account/rankings' });
  // races
  const race = (uid, standings, more = {}) => ({ uid, kind: 'race', special: false, grid: 4, seconds: 200, standings, ...more });
  await both('race bad', { method: 'POST', path: '/account/race', as: 'bob', json: race('xyz', [3, 4]) });
  await both('race dup', { method: 'POST', path: '/account/race', as: 'bob', json: race('0123456789abcdef', [3, 3]) });
  await both('race not in', { method: 'POST', path: '/account/race', as: 'bob', json: race('0123456789abcdef', [1, 4]) });
  await both('race alone', { method: 'POST', path: '/account/race', as: 'bob', json: race('0123456789abcdef', [3, null]) });
  await both('race short', { method: 'POST', path: '/account/race', as: 'bob', json: race('0123456789abcdef', [3, 4], { seconds: 30 }) });
  await both('race wait', { method: 'POST', path: '/account/race', as: 'bob', json: race('0123456789abcdef', [4, null, 3, 1]) });
  await both('race other', { method: 'POST', path: '/account/race', as: 'cara', json: race('0123456789abcdef', [4, null, 3, 1], { seconds: 201 }) });
  await both('race agree', { method: 'POST', path: '/account/race', as: 'shyn', json: race('0123456789abcdef', [4, null, 3, 1]) });
  await both('race late', { method: 'POST', path: '/account/race', as: 'cara', json: race('0123456789abcdef', [4, null, 3, 1]) });
  await both('race endurance', { method: 'POST', path: '/account/race', as: 'cara', json: race('fedcba9876543210', [4, 3], { kind: 'endurance', seconds: 10, special: true }) });
  await both('race endurance 2', { method: 'POST', path: '/account/race', as: 'bob', json: race('fedcba9876543210', [4, 3], { kind: 'endurance', seconds: 10, special: true }) });
  await both('presence news', { method: 'POST', path: '/account/presence', as: 'cara', json: { state: 'menu' } });
  // a personal best on a circuit of the mod pays an account playing with that profile
  await both('record pays', { method: 'POST', path: '/leaderboard', form: record('b', MOD, 30000) });
  await both('presence record news', { method: 'POST', path: '/account/presence', as: 'bob', json: {} });
  // the market
  await both('market', { path: '/account/market', as: 'bob' });
  await both('market bad action', { method: 'POST', path: '/account/market', as: 'bob', json: { action: 'steal' } });
  await both('market not tradable', { method: 'POST', path: '/account/market', as: 'bob', json: { action: 'list', item: 'pattern:0', price: 100, days: 1 } });
  await both('market bad price', { method: 'POST', path: '/account/market', as: 'bob', json: { action: 'list', item: 'pattern:3', price: 10, days: 1 } });
  await both('market bad days', { method: 'POST', path: '/account/market', as: 'bob', json: { action: 'list', item: 'pattern:3', price: 100, days: 2 } });
  await both('market not yours', { method: 'POST', path: '/account/market', as: 'bob', json: { action: 'list', item: 'pattern:7', price: 100, days: 1 } });
  const learn = name => (side, body) => { const l = body?.mine?.list?.[0]; if (l) ctx[side].listing[name] = l.id; };
  await both('market list', { method: 'POST', path: '/account/market', as: 'bob', json: { action: 'list', item: 'pattern:3', price: 1000, days: 3 } }, { after: learn('one') });
  await both('market list 2', { method: 'POST', path: '/account/market', as: 'cara', json: { action: 'list', item: 'pattern:5', price: '777', days: '7' } }, { after: learn('two') });
  await both('market view dan', { path: '/account/market', as: 'dan' });
  await both('market buy own', s => ({ method: 'POST', path: '/account/market', as: 'bob', json: { action: 'buy', listing: ctx[s].listing.one } }));
  await both('market buy poor', (s => ({ method: 'POST', path: '/account/market', as: 'dan', json: { action: 'buy', listing: ctx[s].listing.one } })));
  await both('market buy', (s => ({ method: 'POST', path: '/account/market', as: 'shyn', json: { action: 'buy', listing: ctx[s].listing.one } })));
  await both('market buy gone', (s => ({ method: 'POST', path: '/account/market', as: 'shyn', json: { action: 'buy', listing: ctx[s].listing.one } })));
  await both('market cancel gone', { method: 'POST', path: '/account/market', as: 'cara', json: { action: 'cancel', listing: 'nope' } });
  await both('market cancel', (s => ({ method: 'POST', path: '/account/market', as: 'cara', json: { action: 'cancel', listing: ctx[s].listing.two } })));
  await both('market seller', { path: '/account/market', as: 'bob' });
  await both('economy seller', { path: '/account/economy', as: 'bob' });
  // the crates: the cards are drawn, only their shape is compared from here on
  await both('chest daily', { method: 'POST', path: '/account/chest', as: 'bob', json: { type: 'daily' } }, { draws: true });
  await both('chest daily again', { method: 'POST', path: '/account/chest', as: 'bob', json: { type: 'daily' } }, { draws: true });
  await both('chest epic', { method: 'POST', path: '/account/chest', as: 'bob', json: { type: 'epic' } }, { draws: true });
  await both('chest weekly', { method: 'POST', path: '/account/chest', as: 'cara', json: { type: 'weekly' } }, { draws: true });
  await both('scrap after', { method: 'POST', path: '/account/scrap', as: 'bob', json: { item: 'pattern:3' } }, { draws: true });
  await both('logout', { method: 'POST', path: '/account/logout', as: 'dan' });
  await both('after logout', { path: '/account/economy', as: 'dan' });
  await both('account GET on POST route', { path: '/account/logout', as: 'bob' });

  // ------------------------------------------------ tournaments
  const who = (u, more = {}) => ({ userTokenHash: users[u].hash, userToken: users[u].token, nickname: 'T' + u, countryCode: 'FR', ...more });
  await both('tournaments empty', { path: '/tournaments' });
  await both('tournament bad', { method: 'POST', path: '/tournaments/create', form: who('a', { trackId: 'x', trackName: 'n', minutes: '20' }) });
  await both('tournament bad duration', { method: 'POST', path: '/tournaments/create', form: who('a', { trackId: MOD, trackName: 'Loop', minutes: '5' }) });
  await both('tournament bad country', { method: 'POST', path: '/tournaments/create', form: who('a', { countryCode: 'f1', trackId: MOD, trackName: 'Loop', minutes: '20' }) });
  await both('tournament wrong token', { method: 'POST', path: '/tournaments/create', form: who('a', { userToken: hex('0'), trackId: MOD, trackName: 'Loop', minutes: '20' }) });
  await both('tournament create', { method: 'POST', path: '/tournaments/create', form: who('a', { trackId: MOD, trackName: '  Killer Loop  ', minutes: '20' }) });
  await both('tournament special', s => ({ method: 'POST', path: '/tournaments/create', form: who('b', { countryCode: '', nickname: '', trackId: GAME, trackName: 'Official', minutes: '60', session: ctx[s].s.shyn }) }));
  await both('tournament time', { method: 'POST', path: '/tournaments/time', form: who('b', { id: '1', frames: '40000' }) });
  await both('tournament time c', { method: 'POST', path: '/tournaments/time', form: who('c', { id: '1', frames: '41000' }) });
  await both('tournament time slower', { method: 'POST', path: '/tournaments/time', form: who('b', { id: '1', frames: '42000', nickname: 'New' }) });
  await both('tournament time better', { method: 'POST', path: '/tournaments/time', form: who('c', { id: '1', frames: '39000' }) });
  await both('tournament time none', { method: 'POST', path: '/tournaments/time', form: who('c', { id: '9', frames: '39000' }) });
  await both('tournament time bad', { method: 'POST', path: '/tournaments/time', form: who('c', { id: '1', frames: '-1' }) });
  await both('tournament stop not host', { method: 'POST', path: '/tournaments/stop', form: who('b', { id: '1' }) });
  await both('tournament stop', { method: 'POST', path: '/tournaments/stop', form: who('a', { id: '1' }) });
  await both('tournament time closed', { method: 'POST', path: '/tournaments/time', form: who('b', { id: '1', frames: '1000' }) });
  await both('tournaments', { path: `/tournaments?userTokenHash=${users.c.hash}` });
  await both('tournaments GET create', { path: '/tournaments/create' });
  await both('tournaments POST list', { method: 'POST', path: '/tournaments' });
}

// ---------------------------------------------------------------- WebSockets
function socket(side, p) {
  const ws = new WebSocket(`ws://127.0.0.1:${PORTS[side]}${p}`);
  const got = [];
  let waiters = [];
  ws.onmessage = e => { got.push(JSON.parse(e.data)); waiters.forEach(w => w()); };
  ws.onclose = () => { got.push({ closed: true }); waiters.forEach(w => w()); };
  const opened = new Promise((res, rej) => { ws.onopen = res; ws.onerror = rej; });
  return {
    ws, got, opened,
    send: m => ws.send(typeof m === 'string' ? m : JSON.stringify(m)),
    // the next `n` messages (closing counts as one)
    async take(n = 1) {
      for (let i = 0; i < 50 && got.length < n; i++) await new Promise(r => { waiters.push(r); setTimeout(r, 100); });
      waiters = [];
      return got.splice(0, n);
    },
  };
}
async function sockets() {
  const sides = {};
  for (const side of ['node', 'rust']) {
    const log = [], S = ctx[side];
    const host = socket(side, `/multiplayer/host?mod=b1&account=${S.s.shyn}`);
    await host.opened;
    host.send({ type: 'ping' }); log.push(['pong', await host.take()]);
    host.send({ type: 'roomInfo', info: { host: 'early' } });
    host.send({ type: 'createInvite', nickname: 'H'.repeat(40) });
    const [invite] = await host.take(); log.push(['createInvite', invite]);
    host.send({ type: 'createInvite' }); log.push(['createInvite again', await host.take()]);
    host.send({ type: 'roomInfo', info: { host: 'Shyn\u0001', countryCode: 'FR', track: 'Loop', mode: 'race', players: 2, maxPlayers: 8, phase: 'lobby', laps: 3, special: true } });
    await sleep(100);
    log.push(['rooms', (await call(side, { path: '/rooms?mod=b1' })).body]);
    log.push(['rooms other build', (await call(side, { path: '/rooms?mod=b2' })).body]);
    log.push(['friends see the room', (await call(side, { path: '/account/friends', as: 'bob' })).body.friends]);
    // a player joining
    const join = socket(side, '/multiplayer/join?mod=b1');
    await join.opened;
    join.send({ inviteCode: invite.inviteCode.toLowerCase().replace(/(...)/, '$1-'), offer: { sdp: 'o' }, version: '0.6.3', mods: [], isModsVanillaCompatible: true, nickname: 'J', countryCode: 'fr', carStyle: 'c' });
    const [joinInvite] = await host.take(); log.push(['joinInvite', joinInvite]);
    host.send({ type: 'acceptJoin', session: joinInvite.session, answer: { sdp: 'a' }, version: 'x', extra: 1 });
    log.push(['acceptJoin', await join.take()]);
    join.send({ candidate: { c: 1 } }); join.send({ nothing: 1 });
    log.push(['iceCandidate to host', await host.take()]);
    host.send({ type: 'iceCandidate', session: joinInvite.session, candidate: null });
    log.push(['iceCandidate to join', await join.take()]);
    host.send({ type: 'iceCandidate', session: 'nobody', candidate: 1 });
    join.ws.close();
    log.push(['joinDisconnect', await host.take()]);
    // a join with no version, then declined
    const j2 = socket(side, '/multiplayer/join?mod=b1');
    await j2.opened;
    j2.send({ inviteCode: invite.inviteCode, offer: 'o' });
    const [inv2] = await host.take(); log.push(['joinInvite no version', inv2]);
    host.send({ type: 'declineJoin', session: inv2.session, reason: 'Full' });
    log.push(['declineJoin', await j2.take(2)]);
    log.push(['joinDisconnect 2', await host.take()]);
    // wrong code, wrong build, not JSON
    const j3 = socket(side, '/multiplayer/join?mod=b1'); await j3.opened;
    j3.send({ inviteCode: 'ZZZZZZ' }); log.push(['expired', await j3.take(2)]);
    const j4 = socket(side, '/multiplayer/join?mod=b2'); await j4.opened;
    j4.send({ inviteCode: invite.inviteCode }); log.push(['other build', await j4.take(2)]);
    const j5 = socket(side, '/multiplayer/join'); await j5.opened;
    j5.send('not json'); log.push(['not json', await j5.take()]);
    // the host leaves: its players are told
    const j6 = socket(side, '/multiplayer/join?mod=b1'); await j6.opened;
    j6.send({ inviteCode: invite.inviteCode, version: '1' }); await host.take();
    host.ws.close();
    log.push(['host gone', await j6.take(2)]);
    await sleep(100);
    log.push(['rooms after', (await call(side, { path: '/rooms?mod=b1' })).body]);
    // a host coming back with its key gets its code back
    const h2 = socket(side, '/multiplayer/host?mod=b1'); await h2.opened;
    h2.send({ type: 'createInvite', key: invite.key });
    const [back] = await h2.take();
    log.push(['same code back', back.inviteCode === invite.inviteCode, { ...back, inviteCode: '<code>', key: '<key>' }]);
    h2.send('[1,2]'); h2.send('{"type":"roomInfo","info":[]}'); await sleep(100);
    log.push(['rooms array info', (await call(side, { path: '/rooms?mod=b1' })).body]);
    h2.ws.close();
    await sleep(100);
    sides[side] = log;
  }
  for (let i = 0; i < sides.node.length; i++) compare('ws ' + sides.node[i][0], normalize(sides.node[i]), normalize(sides.rust[i]));
}

// ---------------------------------------------------------------- the files
function savedFiles(dir) {
  const out = {};
  for (const f of ['records.json', 'accounts.json', 'tournaments.json']) {
    const p = path.join(dir, f);
    out[f] = fs.existsSync(p) ? JSON.parse(fs.readFileSync(p, 'utf8')) : null;
  }
  return out;
}
function normalizeFiles(files) {
  const n = normalize(files, true);
  for (const a of n['accounts.json'] || []) {
    a.sessions = a.sessions.map(() => '<session>');
    if (a.recovery) a.recovery.hash = '<hash>';
    // the crates' draws changed these: the counters and the dates are random from there on
    if (a.eco) { a.eco.daily = typeof a.eco.daily; }
  }
  return n;
}

// ---------------------------------------------------------------- run
let failedRun = false;
try {
  start('node', nodeDir); start('rust', rustDir);
  await ready('node'); await ready('rust');
  await http();
  await sockets();
  await both('health after', { path: '/health' });
  // the saves (5 s after the last change), then the files compared
  await sleep(6500);
  const nf = savedFiles(nodeDir), rf = savedFiles(rustDir);
  for (const f of Object.keys(nf)) compare('file ' + f, normalizeFiles(nf)[f], normalizeFiles(rf)[f]);
  for (const c of [...children]) await stop(c);
  // both restarted on the files the JS server wrote: the Rust one reads them as they are
  const again = path.join(work, 'again'); fs.mkdirSync(again);
  for (const f of ['records.json', 'accounts.json', 'tournaments.json']) if (fs.existsSync(path.join(nodeDir, f))) fs.copyFileSync(path.join(nodeDir, f), path.join(again, f));
  start('node', nodeDir); start('rust', again);
  await ready('node'); await ready('rust');
  await both('reload health', { path: '/health' });
  await both('reload leaderboard', { path: `/leaderboard?trackId=${MOD}&userTokenHash=${users.b.hash}` });
  await both('reload login', { method: 'POST', path: '/account/login', json: { name: 'Bob', auth: hex('c') } }, { after: saveSession('bob'), draws: true });
  await both('reload save', { path: '/account/save', as: 'bob' });
  await both('reload economy', { path: '/account/economy', as: 'bob' }, { draws: true });
  await both('reload player', { path: '/account/player?id=1' });
  await both('reload tournaments', { path: '/tournaments' });
  await both('reload carStyles', { path: `/carStyles?trackId=${GAME}&users=${users.a.hash}` });
} catch (e) {
  console.error(e);
  failedRun = true;
} finally {
  for (const c of children) await stop(c);
}

for (const f of results.failed) console.log(`DIFF ${f.label}\n  node: ${f.node}\n  rust: ${f.rust}`);
console.log(`parity: ${results.passed} same, ${results.failed.length} different (logs and files in ${work})`);
process.exit(failedRun || results.failed.length ? 1 : 0);
