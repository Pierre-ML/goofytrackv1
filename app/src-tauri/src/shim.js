// GoofyTrack: window.electron for the game (PolyTrack 0.6.3 code), backed by Tauri.
// Rust puts window.__GOOFY_ARGV__ and window.__GOOFY_MIGRATION__ in front of this script.
(function () {
  'use strict';
  var MARKER = 'goofytrack:electron-migrated';

  // the Tauri globals may not exist yet when this runs: every call looks them up when it is made
  function invoke(cmd, args) {
    try {
      var t = window.__TAURI_INTERNALS__;
      if (t && typeof t.invoke === 'function') return Promise.resolve(t.invoke(cmd, args || {}));
    } catch (e) { return Promise.reject(e); }
    return Promise.reject(new Error('Tauri is not ready'));
  }
  function quiet(p) { p.catch(function () {}); return p; }

  // 1. saves of the Electron app (file:// origin), copied once, before any script of the game reads them
  try {
    var mig = window.__GOOFY_MIGRATION__;
    if (mig && typeof mig === 'object' && window.localStorage.getItem(MARKER) === null) {
      Object.keys(mig).forEach(function (k) { window.localStorage.setItem(k, mig[k]); });
      window.localStorage.setItem(MARKER, '1');
      try { quiet(invoke('mark_storage_migrated')); } catch (e) {}
    }
  } catch (e) { /* storage unavailable: the game plays without the old saves */ }

  // 2. window.electron
  var fullscreen = false;
  var listeners = [];

  function setCache(on) { fullscreen = !!on; }
  function refresh() { quiet(invoke('is_fullscreen').then(setCache)); }

  function setFullscreen(on) {
    setCache(on);
    quiet(invoke('set_fullscreen', { on: !!on }));
  }

  window.electron = {
    quit: function () { quiet(invoke('quit')); },
    log: function (text) { quiet(invoke('log_message', { text: String(text) })); },
    setFullscreen: setFullscreen,
    isFullscreen: function () { return fullscreen; },
    addFullscreenChangeListener: function (listener) { listeners.push(listener); },
    getArgv: function () { return window.__GOOFY_ARGV__; },
    openLauncher: function () { window.location.href = '/?update=1'; return Promise.resolve(null); },
  };

  // the cache starts from the real state as soon as Tauri answers
  (function init(tries) {
    var t = window.__TAURI_INTERNALS__;
    if (t && typeof t.invoke === 'function') { refresh(); return; }
    if (tries > 0) setTimeout(function () { init(tries - 1); }, 25);
  })(200);

  function subscribe() {
    refresh();
    try {
      var ev = window.__TAURI__ && window.__TAURI__.event;
      if (!ev) return;
      ev.listen('fullscreen-change', function (e) {
        setCache(e.payload);
        listeners.slice().forEach(function (l) { try { l(); } catch (err) { console.error(err); } });
      });
    } catch (e) {}
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', subscribe);
  else subscribe();

  // 3. F11 and Alt+Enter
  window.addEventListener('keydown', function (e) {
    if (e.repeat) return;
    if (e.code === 'F11' || (e.altKey && e.code === 'Enter')) {
      e.preventDefault();
      e.stopImmediatePropagation();
      setFullscreen(!fullscreen);
    }
  }, true);

  // 4. window.open: external links (checked by Rust) go to the browser
  window.open = function (url) {
    if (url != null) quiet(invoke('open_external', { url: String(url) }));
    return null;
  };

  // 5. a page that asks "leave the page?" never blocks the reload or the quit
  var add = window.addEventListener.bind(window);
  window.addEventListener = function (type, fn, opts) {
    if (type === 'beforeunload') return;
    return add(type, fn, opts);
  };
  try { Object.defineProperty(window, 'onbeforeunload', { get: function () { return null; }, set: function () {}, configurable: true }); } catch (e) {}
  add('beforeunload', function (e) { e.stopImmediatePropagation(); }, true);
})();
