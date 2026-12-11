// Apex collisions: cars hit each other in race rooms.
//
// The physics (Bullet, compiled to WebAssembly) simulates every player's car alone in its own world,
// on that player's machine; the other cars are only drawn. This file makes them solid:
//
//   game page      the other cars are drawn where they are now (dead reckoning from their last
//                  network updates) instead of 150 ms in the past, and their position and speed are
//                  handed to the physics worker every frame
//   physics worker after every physics step (1000 per second) the player's car is tested against
//                  those cars; on contact its speed and spin are changed directly in the physics
//                  memory, the way Bullet's own applyImpulse would do it
//
// Every player only ever moves their own car. Both sides of a contact see it (each from their own
// screen) and each one pushes itself away, so the two cars bounce apart.
//
// The same file is loaded by the page (index.html) and by the worker (importScripts).
(() => {
  'use strict';

  // ------------------------------------------------------------------ shared: the calculation
  // The cars are tested as rectangles seen from above (collision mesh plus wheels), when they are at about the
  // same height. Forward is +z in the car's own frame. All the maths (footprints, contact, push, dead reckoning,
  // smoothing) are written in Rust and compiled to WebAssembly (crates/goofy-logic/src/collide.rs, loaded by
  // apex-logic.js); this file keeps the messages, the physics memory and the game's records. The page has no
  // exports until ApexLogic.ready is resolved: until then nothing is solid and the remote cars are left to the game.
  const logic = () => (self.ApexLogic != null ? self.ApexLogic.exports : null);
  const f64 = (ptr, len) => self.ApexLogic.f64(ptr, len);
  const buffers = new Map();         // name -> pointer of a buffer of the module, allocated on first use
  function buffer(name, len) {
    let ptr = buffers.get(name);
    if (ptr == null) { ptr = logic().alloc_f64(len); buffers.set(name, ptr); }
    return ptr;
  }

  // Direction a car points to, seen from above, from its quaternion q: written in out (a pointer to fx, fz),
  // which keeps the last known one when the car stands on its nose
  const heading = (q, out) => logic().collide_heading(q.x, q.y, q.z, q.w, out);

  const MESSAGE = 'apexObstacles', STATUS = 'apexCollideStatus';

  // ================================================================== physics worker
  if (typeof importScripts === 'function') {
    // Contact response (a stiff damped spring along the way out, at 1000 steps a second) is in Rust.
    const TELEPORT = 5;              // metres in one step: a respawn
    const OB_LEN = 16;               // f64 in an obstacle record of the module
    const PROBE_UNARMED = 2, PROBE_CONTACT = 3;   // what collide_ob_probe says besides "not touching" (0, 1)

    // Where the car's rigid body (Bullet's btRigidBody) keeps its data, found by looking at the
    // memory of PolyTrack 0.6.3's physics and checked again on every use.
    // The position the game reports is the one of the body's motion state, stored twice inside the
    // body, 64 bytes apart. (The body's own transform, 224 bytes before, is NOT always equal to it:
    // Bullet interpolates the motion state, so the two can differ in the last bits.) Offsets are
    // relative to the first of those two copies; the body is recognised by them and by its
    // angular factor (1, 1, 1) and inverse mass (three equal values) further on.
    const SECOND_COPY = 64, LINEAR_VELOCITY = 260, ANGULAR_VELOCITY = 276, INVERSE_MASS = 292, INVERSE_INERTIA_Y = 348;
    const ANGULAR_FACTOR = 492, INVERSE_MASS_VECTOR = 508;
    const RESCAN_STEPS = 250;
    // Moteur Strox : le miroir du châssis (8 flottants : vitesse linéaire, vitesse angulaire, masse inverse,
    // inertie inverse locale en y), à l'adresse donnée par M.strox.corps(id)
    const STROX_LINEAR_VELOCITY = 0, STROX_ANGULAR_VELOCITY = 12, STROX_INVERSE_MASS = 24, STROX_INVERSE_INERTIA_Y = 28;

    // The car state the physics writes after each step: car id (4 bytes), frames (3), speed (4),
    // flags (1), finish time (3, only when finished), next checkpoint (2), position, quaternion,
    // number of collision impulses (1) and the impulses, wheel contacts, ...
    const FLAGS = 11, STATE_BYTES = 227, MAX_IMPULSES = 4;
    const SOUND_STEPS = 55;          // long enough to be in one network update (every 50 steps)

    const obstacles = new Map();     // player id -> { epoch, ptr: the obstacle's record in the module }
    const body = { carId: null, address: 0, wait: 0 };
    let view = null, last = null, sound = null, ownPtr = 0, outPtr = 0;   // the player's car and a result, in the module
    // what happened lately, sent to the page once a second (shown by ApexCollide.debug())
    const status = { steps: 0, near: 0, unarmed: 0, contacts: 0, scans: 0, failedScans: 0, address: 0, cars: 0 };

    function findBody(F, x, y, z) {
      let found = 0;
      for (let i = 0, n = F.length - 150; i < n; i++) {
        if (F[i] !== x || F[i + 1] !== y || F[i + 2] !== z) continue;
        const copy = i + SECOND_COPY / 4, factor = i + ANGULAR_FACTOR / 4, mass = i + INVERSE_MASS_VECTOR / 4;
        if (F[copy] !== x || F[copy + 1] !== y || F[copy + 2] !== z) continue;
        if (F[factor] !== 1 || F[factor + 1] !== 1 || F[factor + 2] !== 1) continue;
        if (!(F[mass] > 1e-4 && F[mass] < 0.1) || F[mass + 1] !== F[mass] || F[mass + 2] !== F[mass] || F[i + INVERSE_MASS / 4] !== F[mass]) continue;
        if (found !== 0) return 0;   // two candidates (two cars on the same spot): try again later
        found = i * 4;
      }
      return found;
    }

    // Adds one collision impulse to the state, so that the game plays its crash sound (here and,
    // through the network, for the other players).
    function addImpulse(u8, ptr, finished, value) {
      const count = ptr + FLAGS + 1 + (finished ? 3 : 0) + 2 + 12 + 16;
      const n = u8[count];
      if (n >= MAX_IMPULSES) return;
      const at = count + 1 + 4 * n;
      u8.copyWithin(at + 4, at, ptr + STATE_BYTES - 4);
      view.setFloat32(at, value, true);
      u8[count] = n + 1;
    }

    globalThis.ApexCollide = {
      // Messages from the page; true when the message was one of ours.
      message(data) {
        if (data == null || data.messageType !== MESSAGE) return false;
        const X = logic();
        if (X == null) return true;                // no calculation module: nothing is solid
        const seen = new Set();
        for (const o of data.cars) {
          seen.add(o.id);
          let ob = obstacles.get(o.id);
          if (ob == null) { ob = { epoch: o.epoch, ptr: X.alloc_f64(OB_LEN) }; obstacles.set(o.id, ob); X.collide_ob_new(ob.ptr, o.vx, o.vz); }
          else if (ob.epoch !== o.epoch) { ob.epoch = o.epoch; X.collide_ob_new(ob.ptr, o.vx, o.vz); }
          // the reaction we expected from this car now shows in its real speed; where it is, and where it points
          X.collide_ob_update(ob.ptr, o.x, o.y, o.z, o.fx, o.fz, o.vx, o.vz, o.spin);
        }
        for (const [id, ob] of [...obstacles]) if (!seen.has(id)) { X.free_f64(ob.ptr, OB_LEN); obstacles.delete(id); }
        return true;
      },

      // After each physics step of a car. `car` is the worker's record, `ptr` the state just written.
      afterStep(M, car, ptr) {
        if (car.userControls == null) return;      // replays and ghosts are left alone
        if (obstacles.size === 0) { last = null; return; }
        if (++status.steps >= 1000) {
          status.cars = obstacles.size; status.address = body.address;
          postMessage({ messageType: STATUS, status: { ...status } });
          status.steps = status.near = status.unarmed = status.contacts = status.scans = status.failedScans = 0;
        }
        const u8 = M.HEAPU8, F = M.HEAPF32;
        if (view == null || view.buffer !== u8.buffer) view = new DataView(u8.buffer);
        const finished = (u8[ptr + FLAGS] & 2) !== 0;
        const at = ptr + FLAGS + 1 + (finished ? 3 : 0) + 2;
        const x = view.getFloat32(at, true), y = view.getFloat32(at + 4, true), z = view.getFloat32(at + 8, true);
        const qx = view.getFloat32(at + 12, true), qy = view.getFloat32(at + 16, true);
        const qz = view.getFloat32(at + 20, true), qw = view.getFloat32(at + 24, true);
        const X = logic();
        if (ownPtr === 0) { ownPtr = buffer('own', 5); outPtr = buffer('out', 4); f64(ownPtr, 5)[4] = 1; }   // facing +z until known

        // a respawn puts the car anywhere, maybe inside another one: nothing is solid until clear of it
        if (last == null || last.id !== car.id || X.collide_distance3(x, y, z, last.x, last.y, last.z) > TELEPORT) {
          for (const ob of obstacles.values()) X.collide_ob_disarm(ob.ptr);
          sound = null;
        }
        last = { id: car.id, x, y, z };
        if (sound != null) { addImpulse(u8, ptr, finished, sound.value); if (--sound.steps <= 0) sound = null; }
        if (finished) return;

        const own = f64(ownPtr, 5);
        own[0] = x; own[1] = y; own[2] = z;
        X.collide_heading(qx, qy, qz, qw, ownPtr + 24);   // own[3], own[4]

        let address = 0;                            // looked up only when a car is close
        let lin = LINEAR_VELOCITY, ang = ANGULAR_VELOCITY, invMass = INVERSE_MASS, invInertia = INVERSE_INERTIA_Y;
        for (const ob of obstacles.values()) {
          // the other car moves ahead, then is tested against ours: 0 far, 1 apart, 2 touching but not solid yet, 3 contact
          const probe = X.collide_ob_probe(ob.ptr, ownPtr);
          if (probe < PROBE_UNARMED) continue;
          status.near++;
          if (probe !== PROBE_CONTACT) { status.unarmed++; continue; }

          if (address === 0 && M.strox) {
            // moteur Strox (strox.js) : pas de btRigidBody à chercher, le moteur donne l'adresse d'un miroir
            // du châssis (vitesses, masse inverse, inertie), relu au pas suivant
            address = M.strox.corps(car.id);
            if (address === 0) return;
            lin = STROX_LINEAR_VELOCITY; ang = STROX_ANGULAR_VELOCITY; invMass = STROX_INVERSE_MASS; invInertia = STROX_INVERSE_INERTIA_Y;
          }
          if (address === 0) {
            address = body.carId === car.id ? body.address : 0;
            const i = address >> 2;
            const valid = address !== 0 && F[i] === x && F[i + 1] === y && F[i + 2] === z;
            if (!valid) {
              if (body.carId === car.id && body.wait > 0) { body.wait--; return; }
              address = findBody(F, x, y, z);
              status.scans++; if (address === 0) status.failedScans++;
              body.carId = car.id; body.address = address; body.wait = address === 0 ? RESCAN_STEPS : 0;
              if (address === 0) return;
            }
          }
          const lv = (address + lin) >> 2, av = (address + ang) >> 2;
          // the push of the contact, from the car's speed and spin in the physics memory
          const pushed = X.collide_ob_response(ob.ptr, ownPtr, F[lv], F[lv + 2], F[av + 1],
            F[(address + invMass) >> 2], F[(address + invInertia) >> 2], outPtr);
          const out = f64(outPtr, 4);
          if (out[3] >= 0) sound = { value: out[3], steps: SOUND_STEPS };   // a contact that has just started
          status.contacts++;
          if (pushed === 0) continue;
          F[lv] += out[0]; F[lv + 2] += out[1];     // the speed gained, and the spin the same impulse gives at the contact point
          F[av + 1] += out[2];
        }
      },
    };
    return;
  }

  // ================================================================== game page
  const JUMP = 12;                   // metres between two updates: a respawn
  const STALE_FRAMES = 1000;         // an update this much older than the last one is late, not a restart

  const tracks = new Map();          // player id -> what we know about that car
  const ids = new WeakMap();         // the game's record of a remote car -> player id
  let physics = null, listening = null;   // last status of the worker, and the worker we listen to
  let active = false, sentEmpty = true, solid = new Set();   // solid: ids of the cars handed to the physics

  function newTrack(resetCounter) {
    return { reset: resetCounter, last: null, v: { x: 0, y: 0, z: 0 }, w: { x: 0, y: 0, z: 0 }, offset: Infinity, epoch: 0, shown: null, snap: true };
  }

  window.ApexCollide = {
    debug: () => ({ active, physics, cars: [...tracks].map(([id, t]) => ({ id, epoch: t.epoch, v: t.v, shown: t.shown && t.shown.p, last: t.last && t.last.position })) }),

    // Is this remote car (the game's record of it) one that can be hit right now?
    isSolid: entry => active && solid.has(ids.get(entry)),

    // A network update of another player's car
    remote(id, resetCounter, state) {
      const X = logic();
      if (X == null) return;                        // the calculation module is not loaded yet: nothing known
      let t = tracks.get(id);
      if (t == null) { t = newTrack(resetCounter); tracks.set(id, t); }
      const now = performance.now(), prev = t.last;
      const jumped = prev != null && X.collide_distance3(state.position.x, state.position.y, state.position.z, prev.position.x, prev.position.y, prev.position.z) > JUMP;
      // Updates travel on an unordered channel: one that arrives after a newer one is dropped,
      // it is not a restart.
      if (prev != null && resetCounter === t.reset && !jumped && state.frames < prev.frames && prev.frames - state.frames < STALE_FRAMES) return;
      if (resetCounter !== t.reset || prev == null || state.frames < prev.frames || jumped) {
        t.reset = resetCounter; t.epoch++; t.snap = true; t.offset = Infinity;
        t.v = { x: 0, y: 0, z: 0 }; t.w = { x: 0, y: 0, z: 0 };
      } else if (state.frames > prev.frames) {
        const dt = (state.frames - prev.frames) / 1000;
        // velocity and spin (from the change of orientation), worked out by the module
        const ptr = buffer('velocity', 21), io = f64(ptr, 21);
        const a = prev.position, b = state.position, p = prev.quaternion, q = state.quaternion;
        io[0] = a.x; io[1] = a.y; io[2] = a.z; io[3] = p.x; io[4] = p.y; io[5] = p.z; io[6] = p.w;
        io[7] = b.x; io[8] = b.y; io[9] = b.z; io[10] = q.x; io[11] = q.y; io[12] = q.z; io[13] = q.w; io[14] = dt;
        X.collide_velocity(ptr);
        t.v = { x: io[15], y: io[16], z: io[17] };
        t.w = { x: io[18], y: io[19], z: io[20] };
      } else return;                                // same instant again: nothing new
      // The car's clock (frames) against ours: the smallest difference seen is the quickest trip.
      if (state.hasStarted && state.frames > 0) t.offset = X.collide_offset(t.offset, now, state.frames);
      else t.offset = Infinity;
      t.last = state;
    },

    // Every frame, for each remote car, just before the game draws it
    place(entry, dt) {
      if (!active) return;
      const t = tracks.get(ids.get(entry));
      if (t == null || t.last == null) return;
      const s = t.last;
      const X = logic();
      let ahead = 0;
      if (s.hasStarted && s.finishFrames == null && t.offset !== Infinity) ahead = X.collide_ahead(performance.now(), t.offset, s.frames);
      // the pose to show: the prediction at once (snap), else the one shown so far moved to it, by the module
      const snap = t.snap || t.shown == null;
      const ptr = buffer('place', 20), io = f64(ptr, 20);
      const sp = s.position, sq = s.quaternion;
      io[0] = sp.x; io[1] = sp.y; io[2] = sp.z; io[3] = sq.x; io[4] = sq.y; io[5] = sq.z; io[6] = sq.w;
      io[7] = t.v.x; io[8] = t.v.y; io[9] = t.v.z; io[10] = t.w.x; io[11] = t.w.y; io[12] = t.w.z;
      if (!snap) {
        const shown = t.shown;
        io[13] = shown.p.x; io[14] = shown.p.y; io[15] = shown.p.z;
        io[16] = shown.q.x; io[17] = shown.q.y; io[18] = shown.q.z; io[19] = shown.q.w;
      }
      X.collide_place(ptr, ahead, dt, snap ? 1 : 0);
      t.shown = { p: { x: io[13], y: io[14], z: io[15] }, q: { x: io[16], y: io[17], z: io[18], w: io[19] } };
      t.snap = false;
      entry.car.setCarState({ ...s, position: { ...t.shown.p }, quaternion: { ...t.shown.q } }, snap);
    },

    // Every frame, after the cars were placed. `session` is null when cars must not collide,
    // else { remotes: Map(player id -> the game's record), solid: id => boolean, moving: boolean }
    // (moving: only cars that have started count).
    frame(session) {
      const worker = window.ApexSimWorker;
      active = session != null && worker != null && logic() != null;
      if (worker != null && listening !== worker) {
        listening = worker;
        worker.addEventListener('message', e => { if (e.data != null && e.data.messageType === STATUS) physics = e.data.status; });
      }
      if (!active) {
        if (!sentEmpty && worker != null) worker.postMessage({ messageType: MESSAGE, cars: [] });
        sentEmpty = true;
        solid.clear();
        for (const t of tracks.values()) { t.shown = null; t.snap = true; }
        if (session == null) tracks.clear();
        return;
      }
      const cars = [], hp = buffer('heading', 2), f = f64(hp, 2);
      f[0] = 0; f[1] = 1;
      for (const [id, entry] of session.remotes) {
        ids.set(entry, id);
        const t = tracks.get(id);
        if (t == null || t.shown == null || t.last.finishFrames != null || !session.solid(id)) continue;
        if (session.moving && !t.last.hasStarted) continue;
        heading(t.shown.q, hp);
        const moving = t.last.hasStarted;
        cars.push({ id, epoch: t.epoch, x: t.shown.p.x, y: t.shown.p.y, z: t.shown.p.z, fx: f[0], fz: f[1],
          vx: moving ? t.v.x : 0, vz: moving ? t.v.z : 0, spin: moving ? t.w.y : 0 });
      }
      for (const id of [...tracks.keys()]) if (!session.remotes.has(id)) tracks.delete(id);
      solid = new Set(cars.map(c => c.id));
      if (cars.length === 0 && sentEmpty) return;
      worker.postMessage({ messageType: MESSAGE, cars });
      sentEmpty = cars.length === 0;
    },
  };
})();
