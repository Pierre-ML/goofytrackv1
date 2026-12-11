// Choix du moteur physique de la voiture, en développement seulement (page servie par http://localhost, `npm run desktop:dev`).
//
// Un petit bouton en haut à gauche : « Origine » (le wasm Bullet de PolyTrack) ou « Strox » (le moteur Rust, dossier strox/).
// Le choix est dans localStorage, clé `goofytrack.moteurPhysique`, valeurs `"origine"` (défaut, clé absente = origine) ou
// `"strox"` : le worker physique la lit à sa création, d'où le rechargement de la page après le choix.
// Avec Strox, les temps ne partent pas au serveur (classements, records, tournois) : ils ne sont pas comparables.
// Hors localhost, ce script ne fait rien (la page de production ne change pas).
(() => {
  'use strict';
  if (location.hostname !== 'localhost') return;

  const CLE = 'goofytrack.moteurPhysique';
  const MOTEURS = { origine: 'Origine', strox: 'Strox' };

  const lire = () => {
    try { return localStorage.getItem(CLE) === 'strox' ? 'strox' : 'origine'; } catch (e) { return 'origine'; }
  };
  const actif = lire();

  // ---------------------------------------------------------------- garde-fou : pas de temps Strox en ligne
  // Les envois d'un temps au serveur sont bloqués (réponse vide, sans réseau) : le temps d'un record du jeu
  // (`leaderboard`), le signalement d'un fantôme (`invalidRecord`) et le temps d'un tournoi (`tournaments/time`).
  if (actif === 'strox') {
    const envoisBloques = /\/(leaderboard|invalidRecord|tournaments\/time)$/;
    const fetchOrigine = window.fetch.bind(window);
    window.fetch = (entree, options) => {
      try {
        const url = String(typeof entree === 'string' ? entree : (entree && entree.url) || '');
        const methode = String((options && options.method) || (entree && entree.method) || 'GET').toUpperCase();
        if (methode === 'POST' && envoisBloques.test(url.split('?')[0])) {
          console.info('GoofyTrack moteur : Strox, temps non envoyé au serveur (' + url + ')');
          return Promise.resolve(new Response('{}', { status: 200, headers: { 'Content-Type': 'application/json' } }));
        }
      } catch (e) { /* on laisse passer */ }
      return fetchOrigine(entree, options);
    };
  }

  // ---------------------------------------------------------------- l'interface
  const style = document.createElement('style');
  style.textContent = `
#apex-moteur { position: fixed; top: 8px; left: 8px; z-index: 2147483000; display: flex; flex-direction: column; align-items: flex-start; gap: 4px;
  font-family: var(--apx-font, "Barlow", system-ui, sans-serif); font-size: 12px; font-weight: 600; letter-spacing: 0.04em; user-select: none; }
#apex-moteur button { all: unset; box-sizing: border-box; cursor: pointer; padding: 4px 10px; color: var(--apx-fg, #f3f5f8);
  background: var(--apx-glass, rgba(10, 12, 17, 0.72)); border: 1px solid var(--apx-line-strong, rgba(255, 255, 255, 0.18));
  border-radius: var(--apx-r-md, 4px); backdrop-filter: var(--apx-blur, blur(12px)); opacity: 0.75; transition: opacity 0.15s, background 0.15s; }
#apex-moteur button:hover, #apex-moteur button:focus-visible { opacity: 1; background: var(--apx-fill-hover, rgba(255, 255, 255, 0.11)); }
#apex-moteur button.actif { border-color: var(--apx-accent-ring, rgba(224, 10, 20, 0.55)); }
#apex-moteur button.confirme { background: var(--apx-accent, #e00a14); color: var(--apx-accent-ink, #fff); opacity: 1; }
#apex-moteur .menu { display: flex; flex-direction: column; gap: 3px; }
#apex-moteur .mention { color: var(--apx-warn, #ffb020); text-shadow: 0 1px 3px rgba(0, 0, 0, 0.8); padding-left: 2px; }
`;
  document.head.appendChild(style);

  const racine = document.createElement('div');
  racine.id = 'apex-moteur';
  const principal = document.createElement('button');
  principal.type = 'button';
  principal.title = 'Choisir le moteur physique (F8)';
  const menu = document.createElement('div');
  menu.className = 'menu';
  menu.hidden = true;
  racine.append(principal, menu);
  if (actif === 'strox') {
    const mention = document.createElement('div');
    mention.className = 'mention';
    mention.textContent = 'Strox : temps non enregistrés';
    racine.appendChild(mention);
  }

  let choix = null;   // le moteur choisi dans le menu, en attente de confirmation
  function dessiner() {
    principal.textContent = 'Moteur : ' + MOTEURS[actif];
    menu.replaceChildren();
    menu.hidden = !menuOuvert;
    if (!menuOuvert) return;
    for (const cle of Object.keys(MOTEURS)) {
      const b = document.createElement('button');
      b.type = 'button';
      if (cle === actif) b.classList.add('actif');
      if (cle === choix) b.classList.add('confirme');
      b.textContent = cle === choix ? 'Recharger pour appliquer ?' : MOTEURS[cle] + (cle === actif ? ' (actif)' : '');
      b.addEventListener('click', () => {
        if (cle === actif) { fermer(); return; }
        if (choix !== cle) { choix = cle; dessiner(); return; }       // premier clic : demande de confirmation
        try { localStorage.setItem(CLE, cle); } catch (e) { console.warn('GoofyTrack moteur', e); }
        location.reload();                                              // second clic : le worker relit la clé
      });
      menu.appendChild(b);
    }
  }
  let menuOuvert = false;
  function fermer() { menuOuvert = false; choix = null; dessiner(); }
  function basculer() { menuOuvert = !menuOuvert; choix = null; dessiner(); }

  principal.addEventListener('click', basculer);
  // F8 ouvre ou ferme le menu ; Échap le ferme (sans bloquer les touches du jeu quand il est fermé)
  window.addEventListener('keydown', event => {
    if (event.code === 'F8') { event.preventDefault(); basculer(); }
    else if (event.code === 'Escape' && menuOuvert) fermer();
  }, true);

  dessiner();
  document.body.appendChild(racine);
})();
