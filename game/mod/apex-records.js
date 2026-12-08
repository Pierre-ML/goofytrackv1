// Apex records: the leaderboards, all of them on the GoofyTrack server (server/records.js) since 2.29.
//
// patch_bundle.js sends every leaderboard request of the game there, in PolyTrack's format, so the game's
// leaderboard screen, ghosts and "Watch" work unchanged: the mod's circuits and the official tracks alike.
// Each record keeps the car it was set with.
//
// The PolyTrack token never leaves the game: a record is signed with a secret derived from it, and the
// player is known on the boards by its public hash (the profile's tokenHash).
(() => {
  'use strict';

  const SHA256_MODULE = 1312;     // webpack id of the game's sha256 (PolyTrack 0.6.3)

  let webpackRequire = null;
  const sha256 = text => {
    if (webpackRequire == null) window.webpackChunk.push([[Symbol('apex-records')], {}, r => { webpackRequire = r; }]);
    return webpackRequire(SHA256_MODULE).sha256(text);
  };
  const hash = token => sha256(token);                                  // = the profile's tokenHash
  const secret = token => sha256('goofytrack-records:' + token);
  const server = () => String(window.GOOFY_SERVER || 'https://goofytrack.onrender.com/');

  // ---------------------------------------------------------------- ghosts that no longer replay (2.26)
  // The game found a ghost that does not reach the finish in its time: the track or the physics changed since it was
  // set. Its name goes in the game's message, and it is reported to our server (signed as the
  // records are), which takes it off the board once two players have seen it fail on a build other than the record's.
  const french = () => String(window.apexLanguage || navigator.language || '').toLowerCase().startsWith('fr');
  const reported = new Set();     // trackId:nickname:frames, once per game
  let invalid = [];               // names of the ghosts found since the last message
  function invalidGhost(sceneTrack, settings, build) {
    try {
      const nickname = String(settings?.nickname || '').trim(), frames = settings?.time?.numberOfFrames;
      if (nickname && !invalid.includes(nickname)) invalid.push(nickname);
      const trackId = sceneTrack?.getTrackData?.().getId?.();
      if (typeof trackId !== 'string' || !nickname || !(frames > 0)) return;
      const key = trackId + ':' + nickname + ':' + frames;
      if (reported.has(key)) return;
      reported.add(key);
      const p = window.ApexAccount?.profile?.();
      if (p == null || typeof p.token !== 'string') return;
      const body = new URLSearchParams({ userToken: secret(p.token), userTokenHash: hash(p.token), trackId, nickname, frames: String(frames), build: String(build || '') });
      fetch(server() + 'invalidRecord', { method: 'POST', body }).catch(() => { /* next time */ });
    } catch (e) { console.warn('GoofyTrack records: invalid ghost', e); }
  }
  function invalidText() {
    const names = invalid;
    invalid = [];
    if (names.length === 0) return null;
    const who = names.join(', ');
    return french()
      ? `Fantôme invalide : ${who}. La piste ou le jeu a changé depuis ce temps, il ne retombe plus sur son chrono. Il est signalé et sera retiré du classement.`
      : `Invalid ghost: ${who}. The track or the game changed since this time was set, it no longer replays to its time. It is reported and will be taken off the board.`;
  }

  // the day a record was set, as on a calendar: 07/12/26 (the leaderboards, patch_bundle.js)
  function date(d) {
    if (!(d instanceof Date) || isNaN(d)) return '';
    const two = n => String(n).padStart(2, '0');
    return two(d.getDate()) + '/' + two(d.getMonth() + 1) + '/' + two(d.getFullYear() % 100);
  }

  window.ApexRecords = {
    date,
    invalidGhost,
    invalidText,
    hash,
    secret,
  };
})();
