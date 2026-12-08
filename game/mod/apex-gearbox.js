// Apex gearbox: the engine's sound goes through the gears, as a real F1's does, rather than rising with the speed in
// one long crescendo. The revs climb in a gear, fall at each upshift (the ignition cut for a few hundredths of a
// second), climb again; lifting, they go down with the car, and braking the box shifts down early, each downshift
// blipping them back up, so the sound comes down in steps. The engaged gear is shown by the speedometer.
//
// The calculation (the gears by body, the revs, the shifts, the cut, the blip, the smoothing) is Rust, in
// crates/goofy-logic/src/gearbox.rs, compiled to WebAssembly and loaded by apex-logic.js; this file keeps the speedometer's
// display and the public API. Until the module is loaded the game's own sound plays and no gear is shown.
//
// Sound and display only: the game's physics knows no gears and is not touched (records and rooms stay as they are).
// The game calls window.ApexGearbox.engine() from its engine sound, every frame and for every car it plays, and
// window.ApexGearbox.hud() from its speedometer, with the player's car (patch_bundle.js).
(() => {
  'use strict';

  // km/h at the shift point, gear by gear (the game reads ApexGearbox.GEARS; the box itself is in Rust)
  const GEARS = [100, 140, 178, 214, 248, 282, 315];
  // a body's own gearbox (build_car.js), by the body, as the id of its gears table in Rust: the Laguna GT's six speeds
  // and the Calibra's five (any other body: the F1's seven, id 0)
  const BODY_GEARS = { 3: 3, 4: 4 };

  // a car's block of f64 in the Rust module's memory, as in gearbox.rs
  const GEAR = 0, SOUND_AT = 6, PITCH = 8, GAIN = 9, CUTTING = 10, LEN = 11;

  // A car's gearbox: { ptr } to its block (started at the first use, when the module is loaded)
  function box(car) {
    if (car.apxGearbox == null) {
      const ptr = ApexLogic.exports.alloc_f64(LEN);
      ApexLogic.exports.gearbox_init(ptr);
      car.apxGearbox = { ptr };
    }
    return car.apxGearbox;
  }

  function label(g) {
    const gear = ApexLogic.f64(g.ptr, LEN)[GEAR];
    return gear < 0 ? 'R' : gear === 0 ? 'N' : String(gear);
  }

  // ---------------------------------------------------------------- the gear by the speedometer
  let gearEl = null;
  function showGear(text) {
    const box = document.querySelector('#ui .speedometer-ui > .box');
    if (box == null) return;
    if (gearEl == null || gearEl.parentNode !== box) {
      gearEl = document.createElement('div');
      gearEl.className = 'apex-gear';
      box.insertBefore(gearEl, box.firstChild);
    }
    if (gearEl.textContent !== text) gearEl.textContent = text;
  }
  // the revs under the speed (2.30): 12 lights, green, then yellow, then red near the shift point
  let revsEl = null, revsLit = -1;
  const REV_LIGHTS = 12;
  function showRevs(lit) {
    const sp = document.querySelector('#ui .speedometer-ui');
    if (sp == null) return;
    if (revsEl == null || revsEl.parentNode !== sp) {
      revsEl = document.createElement('div');
      revsEl.className = 'apex-revs';
      for (let i = 0; i < REV_LIGHTS; i++) revsEl.appendChild(document.createElement('span')).className = i < 7 ? 'g' : i < 10 ? 'y' : 'r';
      sp.appendChild(revsEl);
      revsLit = -1;
    }
    if (lit === revsLit) return;
    revsLit = lit;
    [...revsEl.children].forEach((c, i) => c.classList.toggle('on', i < lit));
  }
  const style = document.createElement('style');
  style.textContent = `
#ui .speedometer-ui > .box { display: flex; align-items: stretch; justify-content: flex-end; }
/* a small red tag apart from the speed (2.26): gear 7 at 200 km/h no longer reads "7 200" */
#ui .speedometer-ui > .box > .apex-gear {
  margin: 0 14px 0 2px; padding: 4px 7px 3px 7px; min-width: 0.8em; align-self: center;
  line-height: 1; font-size: 18px; font-weight: 800; text-align: center;
  border-radius: 6px; color: #ff6a70; background-color: rgba(224, 10, 20, 0.16);
  box-shadow: inset 0 0 0 1px rgba(255, 106, 112, 0.6);
}
`;
  document.head.appendChild(style);

  window.ApexGearbox = {
    GEARS,
    // From the engine's sound (this = the car): the sound to play, or null for the game's own
    // accelerating: the game's own; down: the brake key; ground; brakeLight; body: the car's (BODY_GEARS)
    engine(car, accelerating, down, ground, brakeLight, body) {
      try {
        const logic = ApexLogic.exports;
        if (logic == null) return null; // the logic is not loaded yet: the game's own sound
        const g = box(car);
        logic.gearbox_engine(
          g.ptr,
          BODY_GEARS[body] ?? 0,
          car.getSpeedKmh(),
          accelerating ? 1 : 0,
          down && brakeLight ? 1 : 0,
          down && !brakeLight && accelerating ? 1 : 0,
          ground ? 1 : 0,
          car.hasStarted() && !car.hasFinished() ? 1 : 0,
          performance.now() / 1000
        );
        const s = ApexLogic.f64(g.ptr, LEN);
        return { pitch: s[PITCH], gain: s[GAIN], cutting: s[CUTTING] !== 0 };
      } catch (e) {
        return null;
      }
    },
    // From the speedometer, with the player's car
    hud(car) {
      try {
        if (car == null) return;
        const logic = ApexLogic.exports;
        if (logic == null) return;
        const g = box(car);
        // no sound playing (sound off, or not yet loaded): the box moves on here
        if (!(performance.now() / 1000 - ApexLogic.f64(g.ptr, LEN)[SOUND_AT] < 0.2)) {
          const { up, down } = car.getControls();
          const running = car.hasStarted() && !car.hasFinished();
          logic.gearbox_hud(g.ptr, car.getSpeedKmh(), running && up && !down ? 1 : 0, down ? 1 : 0, running ? 1 : 0, performance.now() / 1000);
        }
        showGear(label(g));
        showRevs(logic.gearbox_revs_lit(g.ptr));
      } catch (e) { /* the gear is an extra: never in the game's way */ }
    },
  };
})();
