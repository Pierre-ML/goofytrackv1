// FPS probe: measures what makes the game stutter while the FPS counter stays high.
// Run it in the game's page from the developer console (Tauri dev build: right click > Inspect), while driving:
//
//   paste the content of this file into the console, then: await FpsProbe.run(10)
//
// It records for that many seconds, then prints in French:
//   - the rendered frames: rate, frame time percentiles, hitches (a frame much longer than the usual one);
//   - the car being driven: how far its physics went in each rendered frame. The game shows the last state the
//     physics worker sent, without interpolation: a frame where it did not move, then one where it moved twice as
//     much, is a stutter at any FPS;
//   - the physics worker: how often it sends the car states (its own requestAnimationFrame, see the worker bundle);
//   - long tasks of the page (over 50 ms): what froze the main thread.
(() => {
  const UPDATE_RESULT = 10;   // messageType of the worker's car states (PolyTrack 0.6.3)

  const percentile = (sorted, p) => (sorted.length === 0 ? NaN : sorted[Math.min(sorted.length - 1, Math.floor(p / 100 * sorted.length))]);
  const round = (x, d = 2) => (Number.isFinite(x) ? Math.round(x * 10 ** d) / 10 ** d : x);

  async function run(seconds = 10) {
    const hud = window.ApexHud;
    const worker = window.ApexSimWorker;
    if (hud == null || hud.debug() == null) console.warn('FpsProbe : pas de voiture en course, seuls les FPS seront mesurés.');

    const frames = [];      // { at, physics } per rendered frame
    const messages = [];    // arrival time of the worker's car states
    const longTasks = [];
    const onMessage = e => { if (e.data != null && e.data.messageType === UPDATE_RESULT) messages.push(performance.now()); };
    if (worker != null) worker.addEventListener('message', onMessage);
    let observer = null;
    try {
      observer = new PerformanceObserver(list => { for (const t of list.getEntries()) longTasks.push({ at: t.startTime, ms: t.duration }); });
      observer.observe({ type: 'longtask', buffered: false });
    } catch (e) { /* not supported */ }

    const end = performance.now() + seconds * 1000;
    await new Promise(resolve => {
      const tick = () => {
        const now = performance.now();
        const d = hud && hud.debug();
        frames.push({ at: now, physics: d != null ? d.frames : null });
        if (now < end) requestAnimationFrame(tick); else resolve();
      };
      requestAnimationFrame(tick);
    });
    if (worker != null) worker.removeEventListener('message', onMessage);
    if (observer != null) observer.disconnect();

    // rendered frames
    const gaps = [];
    for (let i = 1; i < frames.length; i++) gaps.push(frames[i].at - frames[i - 1].at);
    const sortedGaps = [...gaps].sort((a, b) => a - b);
    const median = percentile(sortedGaps, 50);
    const hitches = gaps.filter(g => g > median * 1.8);
    const total = frames.length > 1 ? frames[frames.length - 1].at - frames[0].at : NaN;

    // car being driven: physics ms advanced per rendered frame, against the real time of that frame
    let still = 0, moving = 0, error = 0;
    const steps = [];
    for (let i = 1; i < frames.length; i++) {
      const a = frames[i - 1].physics, b = frames[i].physics;
      if (a == null || b == null || b < a || b - a > 500) continue;   // no car, restart or pause
      moving++;
      steps.push(b - a);
      if (b === a) still++;
      error += Math.abs((b - a) - gaps[i - 1]);
    }
    const sortedSteps = [...steps].sort((a, b) => a - b);

    // worker messages
    const msgGaps = [];
    for (let i = 1; i < messages.length; i++) msgGaps.push(messages[i] - messages[i - 1]);
    const sortedMsg = [...msgGaps].sort((a, b) => a - b);

    console.log('%cFpsProbe : ' + seconds + ' s mesurées', 'font-weight:bold');
    console.table({
      'Images affichées': {
        'FPS moyens': round(gaps.length * 1000 / total, 1),
        'médiane (ms)': round(median), 'p95 (ms)': round(percentile(sortedGaps, 95)), 'p99 (ms)': round(percentile(sortedGaps, 99)), 'max (ms)': round(sortedGaps[sortedGaps.length - 1]),
        'à-coups (> 1,8 × médiane)': hitches.length,
      },
    });
    if (moving > 0) console.table({
      'Voiture (physique par image)': {
        'images mesurées': moving,
        'images où la voiture est figée': still + ' (' + round(100 * still / moving, 1) + ' %)',
        'avance médiane (ms)': percentile(sortedSteps, 50), 'avance p95 (ms)': percentile(sortedSteps, 95), 'avance max (ms)': sortedSteps[sortedSteps.length - 1],
        'écart moyen avec le temps réel (ms)': round(error / moving),
      },
    });
    if (messages.length > 1) console.table({
      'Worker physique (envois des états)': {
        'envois par seconde': round(messages.length * 1000 / (messages[messages.length - 1] - messages[0]), 1),
        'intervalle médian (ms)': round(percentile(sortedMsg, 50)), 'p95 (ms)': round(percentile(sortedMsg, 95)), 'max (ms)': round(sortedMsg[sortedMsg.length - 1]),
      },
    });
    console.table({
      'Tâches longues de la page (> 50 ms)': {
        nombre: longTasks.length,
        'plus longue (ms)': longTasks.length ? round(Math.max(...longTasks.map(t => t.ms)), 1) : 0,
        'total (ms)': round(longTasks.reduce((s, t) => s + t.ms, 0), 1),
      },
    });
    if (moving > 0 && still / moving > 0.1)
      console.log('→ La voiture reste figée sur ' + round(100 * still / moving, 1) + ' % des images : le rendu et le worker physique ne tournent pas au même rythme (saccades à FPS élevés).');
    return { frames, messages, longTasks };
  }

  window.FpsProbe = { run };
  console.log('FpsProbe prêt. En roulant, tapez seulement : await FpsProbe.run(10)');
})();
