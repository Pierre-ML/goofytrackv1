// Apex frame pacing: settings > Graphics > "FPS limit" (30 / 60 / unlimited).
// The webview runs without frame rate limit (see src-tauri/src/window/mod.rs), so the game renders as fast as
// it can. Unlimited (0) leaves requestAnimationFrame alone; 30 and 60 queue the callbacks and run them once per
// interval. Loaded before the game: it wraps requestAnimationFrame before the engine's render loop starts.
(function () {
  'use strict';

  // Texts the mod adds to the settings menu, in the game's languages (codes as in its translations)
  const TEXTS = {
    limit: { en: 'FPS limit', ar: 'حد FPS', 'de-DE': 'FPS-Limit', 'es-ES': 'Límite de FPS', 'fr-FR': 'Limite de FPS', 'it-IT': 'Limite di FPS', 'ja-JP': 'FPS上限', 'ko-KR': 'FPS 제한', 'pl-PL': 'Limit FPS', 'pt-BR': 'Limite de FPS', 'pt-PT': 'Limite de FPS', 'ru-RU': 'Ограничение FPS', 'tr-TR': 'FPS sınırı', 'uk-UA': 'Обмеження FPS', 'zh-CN': 'FPS 上限', 'zh-TW': 'FPS 上限' },
    unlimited: { en: 'Unlimited', ar: 'غير محدود', 'de-DE': 'Unbegrenzt', 'es-ES': 'Ilimitado', 'fr-FR': 'Illimité', 'it-IT': 'Illimitato', 'ja-JP': '無制限', 'ko-KR': '무제한', 'pl-PL': 'Bez limitu', 'pt-BR': 'Ilimitado', 'pt-PT': 'Ilimitado', 'ru-RU': 'Без ограничений', 'tr-TR': 'Sınırsız', 'uk-UA': 'Без обмежень', 'zh-CN': '无限制', 'zh-TW': '無限制' },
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

  const REREAD_MS = 500;    // the setting is read twice a second: a change applies without a restart
  const EARLY_MS = 2;       // wake up this long before the due time (setTimeout is not exact), then use rAF
  const TOLERANCE_MS = 1;   // a frame that comes this early still counts as due (display jitter)
  const FIRST_ID = 0x40000000;   // ids of queued callbacks: far above the ids the browser hands out

  let interval = 0;         // ms between two frames, 0: no limit
  let lastRead = -Infinity;
  const refresh = now => {
    if (now - lastRead < REREAD_MS) return;
    lastRead = now;
    const s = window.ApexSettings;
    const fps = s == null ? 0 : parseInt(s.manager.getSetting(s.ids.ApexFpsLimit), 10);
    interval = fps === 30 || fps === 60 ? 1000 / fps : 0;
  };

  let queue = new Map();    // id -> callback, waiting for the next slot
  let nextId = FIRST_ID;
  let due = 0;              // time the next frame is due (accumulator: no drift)
  let pumping = false;

  const report = e => { try { window.reportError(e); } catch (_) { setTimeout(() => { throw e; }); } };

  // Waits for the due time without spinning on rAF: a timer up to EARLY_MS before, then the native rAF.
  const pump = () => {
    const wait = due - performance.now();
    if (wait > EARLY_MS) setTimeout(pump, wait - EARLY_MS);
    else nativeRaf(frame);
  };
  const frame = ts => {
    const now = performance.now();
    if (now < due - TOLERANCE_MS) { pump(); return; }    // too early (vsync faster than the limit)
    due = now - due > interval || interval === 0 ? now + interval : due + interval;
    const run = queue;
    queue = new Map();
    pumping = false;
    for (const cb of run.values()) {
      try { cb(ts); } catch (e) { report(e); }
    }
    // callbacks registered while running have been queued: they wait for the next slot
    if (queue.size > 0 && !pumping) { pumping = true; pump(); }
  };

  window.requestAnimationFrame = cb => {
    const now = performance.now();
    refresh(now);
    if (interval === 0 && queue.size === 0) return nativeRaf(cb);    // no limit: straight to the browser
    const id = nextId++;
    queue.set(id, cb);
    if (!pumping) {
      pumping = true;
      if (due === 0 || now - due > interval) due = now;   // idle for long: the first frame is not delayed
      pump();
    }
    return id;
  };
  window.cancelAnimationFrame = id => {
    if (!queue.delete(id)) nativeCancel(id);
  };

  window.ApexFrame = {
    label: key => translate(key),
  };
})();
