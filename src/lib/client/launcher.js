// Logique de la page d'accueil : bouton Jouer, case « Lancer directement », Quitter, plein écran, mises à jour.
import { GAME_URL, RELEASES_URL, appVersion, openExternal, quit, safeInvoke, toggleFullscreen } from './tauri.js';
import { checkUpdate, highlightZone } from './updater.js';

const KEY = 'goofytrack:launcher-skip';
const $ = (id) => document.getElementById(id);

const forceUpdate = new URLSearchParams(location.search).get('update') === '1';
let navigating = false;

const play = () => { navigating = true; window.location.href = GAME_URL; };

const skip = $('skip');
try { skip.checked = localStorage.getItem(KEY) === '1'; } catch {}
skip.addEventListener('change', () => {
  try { localStorage.setItem(KEY, skip.checked ? '1' : '0'); } catch {}
});

const playBtn = $('play');
playBtn.addEventListener('click', play);
playBtn.focus();
window.addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && !(e.target instanceof HTMLButtonElement || e.target instanceof HTMLAnchorElement)) play();
});

$('releases').addEventListener('click', (e) => { e.preventDefault(); openExternal(RELEASES_URL); });
$('quit').addEventListener('click', quit);
$('fullscreen').addEventListener('click', toggleFullscreen);

if (forceUpdate) highlightZone();

(async () => {
  try { $('version').textContent = await appVersion(); } catch { $('version').textContent = '?'; }
  const args = await safeInvoke('app_args', undefined, []);
  const auto = !forceUpdate && (skip.checked || args.includes('--play'));
  const timeout = new Promise((r) => setTimeout(() => r('timeout'), 4000));
  const result = await Promise.race([checkUpdate(), timeout]);
  if (auto && result === false && !navigating) play();
})();
