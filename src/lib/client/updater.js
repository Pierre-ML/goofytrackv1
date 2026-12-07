// Mises à jour : zone « Mises à jour » du launcher (vérification, téléchargement, installation, redémarrage).
import { check } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';
import { inTauri } from './tauri.js';

const $ = (id) => document.getElementById(id);

export function setStatus(text, cls = 'text-fg-muted') {
  const el = $('update-status');
  el.textContent = text;
  el.className = `${cls} text-sm sm:text-base`;
}

/** Met la zone en évidence quand on arrive par `?update=1`. */
export function highlightZone() {
  $('update-zone').classList.replace('border-line', 'border-accent');
  $('update-zone').classList.add('ring-2', 'ring-accent');
  $('update-zone').scrollIntoView({ block: 'center' });
}

function unavailable() {
  setStatus('Mises à jour indisponibles', 'text-warn');
  $('releases').classList.remove('hidden');
}

/** Renvoie true si une mise à jour est disponible (le jeu ne doit pas démarrer alors). */
export async function checkUpdate() {
  if (!inTauri) { unavailable(); return false; }
  try {
    const update = await check();
    if (!update) { setStatus('À jour', 'text-good'); return false; }
    setStatus(`Version ${update.version} disponible`, 'text-fg');
    const btn = $('update-btn');
    btn.classList.remove('hidden');
    btn.addEventListener('click', async () => {
      btn.disabled = true;
      btn.classList.add('opacity-50');
      $('progress').classList.remove('hidden');
      let total = 0, done = 0;
      try {
        await update.downloadAndInstall((ev) => {
          if (ev.event === 'Started') { total = ev.data.contentLength ?? 0; setStatus('Téléchargement…'); }
          else if (ev.event === 'Progress') {
            done += ev.data.chunkLength;
            if (total) $('progress-bar').style.width = `${Math.min(100, (done / total) * 100)}%`;
          } else if (ev.event === 'Finished') {
            $('progress-bar').style.width = '100%';
            setStatus('Installation…');
          }
        });
        setStatus('Redémarrage…', 'text-good');
        await relaunch();
      } catch {
        setStatus('Échec de la mise à jour', 'text-bad');
        $('releases').classList.remove('hidden');
        btn.disabled = false;
        btn.classList.remove('opacity-50');
      }
    });
    return true;
  } catch {
    unavailable();
    return false;
  }
}
