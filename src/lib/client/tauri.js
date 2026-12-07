// Accès à Tauri depuis le launcher : détection et appels sûrs (le launcher marche aussi dans un navigateur).
import { invoke } from '@tauri-apps/api/core';

export const GAME_URL = '/game/index.html';
export const RELEASES_URL = 'https://github.com/galmichedany7-jpg/goofytrackv1/releases/latest';

export const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

/** Appelle une commande Rust ; hors de Tauri, renvoie `fallback` (undefined par défaut). */
export async function safeInvoke(cmd, args, fallback) {
  if (!inTauri) return fallback;
  try {
    return await invoke(cmd, args);
  } catch {
    return fallback;
  }
}

export async function openExternal(url) {
  if (inTauri) {
    try { await invoke('open_external', { url }); return; } catch {}
  }
  window.open(url, '_blank', 'noopener');
}

export async function quit() {
  if (inTauri) await invoke('quit'); else window.close();
}

export async function toggleFullscreen() {
  if (inTauri) {
    const on = await invoke('is_fullscreen');
    await invoke('set_fullscreen', { on: !on });
  } else if (document.fullscreenElement) await document.exitFullscreen();
  else await document.documentElement.requestFullscreen();
}

export async function appVersion() {
  if (!inTauri) return 'navigateur';
  const { getVersion } = await import('@tauri-apps/api/app');
  return getVersion();
}
