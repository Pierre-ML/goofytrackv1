// Apex timer (2.30): the time of the run as the Figma, in every mode (driving, replays, watching a room).
//
//   [ MEILLEUR ]  [   title (the mode, or the driver watched and their flag)   ]  [ ÉCART ]
//   [  1:04.124 ]  [               0:42.617                                     ]  [ -0.214 ]
//                  [ S1 -0.120 | S2 -0.094 | S3 ...  (one sector per checkpoint) ]
//
// Sectors: green faster than the reference, violet the best of the session, yellow slower, grey to come. With many
// checkpoints the row shows a few sectors at a time and slides along as they are passed.
// Fed every frame by apex-hud.js (driving) and apex-spectate.js (replays, rooms: they come first), through show().
// The game's own timer is hidden while this one is up, and comes back when nothing feeds this one any more.
(() => {
  'use strict';

  const VISIBLE = 6;               // sectors shown at once
  const STALE = 1500;              // ms without news: the overlay goes
  const french = () => String(window.apexLanguage || navigator.language || '').toLowerCase().startsWith('fr');
  const tr = (fr, en) => (french() ? fr : en);

  let box = null, parts = null, lastAt = 0, lastSource = null, lastKey = '', chapters = null;
  const sessionBest = new Map();   // track key -> [best duration of each sector]

  const fmt = ms => {
    if (!(ms >= 0)) return '—';
    const m = Math.floor(ms / 60000), s = Math.floor(ms / 1000) % 60;
    return m + ':' + String(s).padStart(2, '0') + '.' + String(Math.floor(ms % 1000)).padStart(3, '0');
  };
  const signed = s => (s < 0 ? '−' : '+') + Math.abs(s).toFixed(3);

  function build() {
    const ui = document.getElementById('ui');
    if (ui == null) return false;
    box = document.createElement('div');
    box.className = 'apex-timer';
    box.innerHTML = '<div class="tile best"><span class="label"></span><b class="value"></b></div>'
      + '<div class="main"><div class="title"><img class="flag" alt=""><span class="text"></span></div><div class="time"></div>'
      + '<div class="sectors"><div class="track"></div></div></div>'
      + '<div class="tile gap"><span class="label"></span><b class="value"></b></div>';
    ui.appendChild(box);
    parts = {
      bestLabel: box.querySelector('.best .label'), best: box.querySelector('.best .value'),
      gapTile: box.querySelector('.gap'), gapLabel: box.querySelector('.gap .label'), gap: box.querySelector('.gap .value'),
      flag: box.querySelector('.title .flag'), title: box.querySelector('.title .text'), time: box.querySelector('.time'),
      sectors: box.querySelector('.sectors'), track: box.querySelector('.sectors .track'),
    };
    return true;
  }
  const set = (node, text) => { if (node.textContent !== text) node.textContent = text; };

  // data: { source, key, title, flag, time, best, delta, total, splits, ref, finished }
  //   time, best: ms; delta: seconds; total: checkpoints of the track; splits, ref: frames (ms) of each checkpoint
  //   passed then of the finish, for this run and for the reference
  function show(data) {
    const now = performance.now();
    // the spectator's picture comes first: driving's is left aside while it is fresh
    if (data.source !== 'spectate' && lastSource === 'spectate' && now - lastAt < STALE) return;
    lastAt = now;
    lastSource = data.source;
    if ((box == null || !box.isConnected) && !build()) return;
    const ui = document.getElementById('ui');
    ui.classList.add('apex-timer-on');
    box.classList.toggle('replay', ui.querySelector(':scope > .game-ui > .time-bar-ui, .time-bar-ui') != null);

    set(parts.bestLabel, tr('Meilleur', 'Best'));
    set(parts.best, data.best != null ? fmt(data.best) : '—');
    set(parts.gapLabel, tr('Écart', 'Gap'));
    set(parts.gap, data.delta != null ? signed(data.delta) : '—');
    parts.gapTile.classList.toggle('ahead', data.delta != null && data.delta < 0);
    parts.gapTile.classList.toggle('behind', data.delta != null && data.delta > 0);
    set(parts.title, data.title || '');
    const flagSrc = data.flag ? 'images/countries/' + data.flag + '.svg' : '';
    if (parts.flag.getAttribute('src') !== flagSrc) { if (flagSrc) parts.flag.setAttribute('src', flagSrc); else parts.flag.removeAttribute('src'); }
    parts.flag.hidden = !flagSrc;
    set(parts.time, fmt(data.time));

    // the sectors
    // a replay: each sector is a chapter, a click goes to the moment the driver started it
    chapters = typeof data.seek === 'function' && Array.isArray(data.chapters) ? { seek: data.seek, at: data.chapters } : null;
    parts.sectors.classList.toggle('chapters', chapters != null);
    const count = data.total > 0 ? data.total + 1 : 0;
    parts.sectors.hidden = count === 0;
    if (count === 0) return;
    const splits = data.splits || [], ref = data.ref || null;
    const key = (chapters ? 'c' : '') + count + '|' + splits.join(',') + '|' + (ref ? ref.join(',') : '') + '|' + french();
    if (key === lastKey) return;
    lastKey = key;
    let bests = null;
    if (data.key != null) {
      bests = sessionBest.get(data.key) || [];
      sessionBest.set(data.key, bests);
    }
    if (parts.track.children.length !== count) {
      parts.track.textContent = '';
      for (let i = 0; i < count; i++) {
        const cell = parts.track.appendChild(document.createElement('div'));
        cell.className = 'sector';
        cell.addEventListener('click', () => {
          if (chapters == null || (i > 0 && chapters.at[i - 1] == null)) return;
          chapters.seek(i > 0 ? chapters.at[i - 1] : 0);
        });
      }
    }
    const current = data.finished ? -1 : splits.length;
    for (let i = 0; i < count; i++) {
      const cell = parts.track.children[i];
      const done = i < splits.length;
      let cls = 'sector', text = 'S' + (i + 1);
      if (done) {
        const d = splits[i] - (i > 0 ? splits[i - 1] : 0);
        const r = ref && ref.length > i ? ref[i] - (i > 0 ? ref[i - 1] : 0) : null;
        if (r != null) {
          const diff = (d - r) / 1000;
          const best = bests ? bests[i] : null;
          cls += diff <= 0 && (best == null || d <= best) && data.source === 'race' ? ' best' : diff <= 0 ? ' faster' : ' slower';
          text += ' ' + signed(diff);
        } else { cls += ' done'; text += ' ' + (d / 1000).toFixed(3); }
        if (bests && data.source === 'race' && (bests[i] == null || d < bests[i])) bests[i] = d;
      } else if (i === current) cls += ' now';
      if (cell.className !== cls) cell.className = cls;
      set(cell, text);
    }
    // many sectors: the row slides so that the one being driven stays in view
    parts.sectors.classList.toggle('many', count > VISIBLE);
    parts.track.style.setProperty('--cells', String(Math.min(count, VISIBLE)));
    const at = current < 0 ? count - 1 : current;
    const first = count > VISIBLE ? Math.max(0, Math.min(at - Math.floor(VISIBLE / 2), count - VISIBLE)) : 0;
    parts.track.style.setProperty('--shift', String(first));
  }

  function hide() {
    box?.remove();
    box = null; parts = null; lastKey = '';
    document.getElementById('ui')?.classList.remove('apex-timer-on');
  }
  setInterval(() => { if (box != null && performance.now() - lastAt > STALE) hide(); }, 200);

  // the frames at which a run passed each checkpoint, then its finish, from a replay (getFrame(frames) -> car state)
  const splitCache = new WeakMap();
  function replaySplits(replay, finish) {
    if (replay == null || !(finish > 0)) return null;
    const cached = splitCache.get(replay);
    if (cached && cached.finish === finish) return cached.splits;
    const end = replay.getFrame(finish);
    if (end == null) return null;                     // still being simulated
    const passed = end.nextCheckpointIndex | 0, splits = [];
    for (let k = 1; k <= passed; k++) {
      let lo = splits.length ? splits[splits.length - 1] : 0, hi = finish;
      while (lo < hi) {
        const mid = (lo + hi) >> 1, s = replay.getFrame(mid);
        if (s != null && (s.nextCheckpointIndex | 0) >= k) hi = mid; else lo = mid + 1;
      }
      splits.push(lo);
    }
    splits.push(finish);
    splitCache.set(replay, { finish, splits });
    return splits;
  }
  // the checkpoints of the track, as the game's counter writes them ("2/4")
  function checkpoints() {
    const text = document.querySelector('#ui .checkpoint-ui span')?.textContent || '';
    const m = text.match(/(\d+)\s*\/\s*(\d+)/);
    return m ? Number(m[2]) : 0;
  }

  window.ApexTimer = { show, hide, replaySplits, checkpoints, format: fmt };
})();
