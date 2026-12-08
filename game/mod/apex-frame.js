// Apex frame pacing: settings > Graphics > "FPS limit" (30 / 60 / 120 / 144 / 240 / V-Sync).
// The webview keeps its vsync (src-tauri/src/window/mod.rs): the native requestAnimationFrame fires once per screen
// frame, and the physics worker, which ticks on its own requestAnimationFrame, keeps in step with the page. The game
// shows the car where the worker's last state puts it, without interpolation: any other rhythm (timers, no vsync,
// up to 2.30) leaves it standing still on some frames and jumping on the next ones, a stutter at any FPS.
//
// "V-Sync" (0) runs every screen frame. A limit runs the callbacks on the screen frames closest to its own rhythm
// (skips the others); a limit close to the screen's rate (within SNAP) runs every screen frame too: skipping one now
// and then would be uneven. Loaded before the game: it wraps requestAnimationFrame before the render loop starts.
(function () {
  'use strict';

  // Texts the mod adds to the settings menu, in the game's languages (codes as in its translations)
  const TEXTS = {
    limit: { en: 'FPS limit', ar: 'حد FPS', 'de-DE': 'FPS-Limit', 'es-ES': 'Límite de FPS', 'fr-FR': 'Limite de FPS', 'it-IT': 'Limite di FPS', 'ja-JP': 'FPS上限', 'ko-KR': 'FPS 제한', 'pl-PL': 'Limit FPS', 'pt-BR': 'Limite de FPS', 'pt-PT': 'Limite de FPS', 'ru-RU': 'Ограничение FPS', 'tr-TR': 'FPS sınırı', 'uk-UA': 'Обмеження FPS', 'zh-CN': 'FPS 上限', 'zh-TW': 'FPS 上限' },
    sync: { en: 'V-Sync' },
  };
  // the game's language (none for English), else the system's: the exact code first, then the language alone
  const translate = key => {
    const texts = TEXTS[key], lang = String(window.apexLanguage || navigator.language || '');
    if (texts[lang]) return texts[lang];
    const code = Object.keys(texts).find(c => c.split('-')[0] === lang.split('-')[0].toLowerCase());
    return code ? texts[code] : texts.en;
  };

  const nativeRaf = window.requestAnimationFrame.bind(window);
  const nativeCancel = window.cancelAnimationFrame.bind(window);

  const REREAD_MS = 500;      // the setting is read twice a second: a change applies without a restart
  const SNAP = 1.15;          // a limit at most 15 % under the screen's rate runs every screen frame
  const FIRST_ID = 0x40000000;   // ids of queued callbacks: far above the ids the browser hands out
  const CHOICES = [30, 60, 120, 144, 240];

  let limit = 0;              // ms between two frames, 0: every screen frame
  let lastRead = -Infinity;
  const refresh = now => {
    if (now - lastRead < REREAD_MS) return;
    lastRead = now;
    const s = window.ApexSettings;
    if (s == null) return;
    const value = parseInt(s.manager.getSetting(s.ids.ApexFpsLimit), 10);
    limit = CHOICES.includes(value) ? 1000 / value : 0;   // 0 (V-Sync), or anything unknown
  };

  let period = 1000 / 60;     // the screen's frame time, measured on frames that follow each other
  let lastNative = 0;
  let chained = false;        // the native frame was asked for by the previous one (its gap is one screen frame)
  let pending = 0;            // native request under way
  let running = false;        // callbacks being run: new ones wait, the frame asks for the next one after them
  let queue = new Map();      // id -> callback, waiting for the next frame run
  let nextId = FIRST_ID;
  let due = 0;                // time the next limited frame is due (accumulator: no drift)

  const report = e => { try { window.reportError(e); } catch (_) { setTimeout(() => { throw e; }); } };
  const ask = () => { chained = true; pending = nativeRaf(frame); };

  const frame = ts => {
    pending = 0;
    const now = performance.now();
    const gap = now - lastNative;
    if (chained && gap > 2 && gap < 100) period += (gap - period) * 0.1;
    lastNative = now;
    refresh(now);
    const every = limit === 0 || limit <= period * SNAP;
    if (!every && now + period / 2 < due) { ask(); return; }   // the next screen frame is closer to the due time
    due = every || now - due > limit ? now + limit : due + limit;
    const run = queue;
    queue = new Map();
    running = true;
    for (const cb of run.values()) {
      try { cb(ts); } catch (e) { report(e); }
    }
    running = false;
    // callbacks registered while running have been queued: they wait for the next frame
    if (queue.size > 0 && pending === 0) ask();
  };

  window.requestAnimationFrame = cb => {
    refresh(performance.now());
    const id = nextId++;
    queue.set(id, cb);
    if (pending === 0 && !running) { chained = false; pending = nativeRaf(frame); }
    return id;
  };
  window.cancelAnimationFrame = id => {
    if (!queue.delete(id)) nativeCancel(id);
  };

  window.ApexFrame = {
    label: key => translate(key),
  };
})();
