// 2.30, the track editor laid out as in the Figma design (apex-theme.css, section 22, does the rest):
// - a header: back, the track's name (the pencil opens the game's track settings: name, author, environment), the
//   tools in the middle as icons, each with its name in a bubble on hover, Test on the right;
// - the pieces in a panel on the left: their categories as filters (patch_bundle.js tags each with its
//   category), the pieces of the one picked in a grid of their previews, their colours under them;
// - the edit tools (cut, copy, paste, undo, redo) and the placing tools (overlap, grid, axis, rotate) on the right,
//   each with its name in a bubble too.
(() => {
  'use strict';
  const french = () => String(window.apexLanguage || navigator.language || '').toLowerCase().startsWith('fr');
  const tr = (fr, en) => (french() ? fr : en);

  // the categories of PolyTrack's pieces (TrackPartCategory), as filters
  const CATEGORIES = {
    0: () => tr('Départ · arrivée', 'Start · finish'),
    1: () => tr('Routes', 'Roads'),
    2: () => tr('Virages', 'Turns'),
    3: () => tr('Routes larges', 'Wide roads'),
    4: () => tr('Plaques', 'Plates'),
    5: () => tr('Blocs', 'Blocks'),
    6: () => tr('Murs', 'Walls'),
    7: () => tr('Piliers', 'Pillars'),
    8: () => tr('Panneaux', 'Signs'),
  };
  // each tool's name, from its icon
  const TIPS = {
    'test.svg': () => tr('Tester la piste', 'Test the track'),
    'random.svg': () => tr('Générer une piste au hasard', 'Generate a random track'),
    'load.svg': () => tr('Charger une piste', 'Load a track'),
    'save.svg': () => tr('Enregistrer', 'Save'),
    'export.svg': () => tr('Exporter (code de la piste)', 'Export (track code)'),
    'help.svg': () => tr('Aide et raccourcis', 'Help and shortcuts'),
    'settings.svg': () => tr('Réglages de la piste', 'Track settings'),
    'cut.svg': () => tr('Couper', 'Cut'),
    'copy.svg': () => tr('Copier', 'Copy'),
    'paste.svg': () => tr('Coller', 'Paste'),
    'undo.svg': () => tr('Annuler', 'Undo'),
    'redo.svg': () => tr('Rétablir', 'Redo'),
    'overlapping_disabled.svg': () => tr('Superposition des pièces : non', 'Overlapping pieces: off'),
    'overlapping_enabled.svg': () => tr('Superposition des pièces : oui', 'Overlapping pieces: on'),
    'grid_large.svg': () => tr('Taille de la grille', 'Grid size'),
    'grid_small.svg': () => tr('Taille de la grille', 'Grid size'),
    'rotate.svg': () => tr('Tourner la pièce (R)', 'Rotate the piece (R)'),
    'erase.svg': () => tr('Gomme : effacer des pièces', 'Eraser: delete pieces'),
  };
  const tipOf = img => {
    const src = img?.getAttribute('src') || '';
    if (src.includes('rotation_axis')) return tr('Axe de rotation', 'Rotation axis');
    const f = TIPS[src.split('/').pop()];
    return f ? f() : null;
  };

  function tips(ui) {
    ui.querySelectorAll('button').forEach(b => {
      if (b.closest('.part-panel, .color-panel')) return;
      const tip = tipOf(b.querySelector('img'));
      if (tip && b.dataset.apexTip !== tip) b.dataset.apexTip = tip;
    });
  }

  function header(ui) {
    const bar = ui.querySelector(':scope > .top > .button-bar');
    const settings = ui.querySelector(':scope > .top > .track-settings-container > .button');
    if (!bar || !settings) return;
    let title = bar.querySelector(':scope > .apex-ed-title');
    if (!title) {
      title = document.createElement('div');
      title.className = 'apex-ed-title';
      const text = title.appendChild(document.createElement('div'));
      text.className = 'text';
      text.appendChild(document.createElement('b'));
      text.appendChild(document.createElement('small'));
      const edit = title.appendChild(document.createElement('button'));
      edit.type = 'button';
      edit.className = 'edit';
      edit.innerHTML = '<img src="images/ui/pencil.svg" alt="">';
      edit.addEventListener('click', () => settings.click());
      text.addEventListener('click', () => settings.click());
      bar.insertBefore(title, bar.children[1] || null);
    }
    const name = settings.textContent.trim();
    if (title.querySelector('b').textContent !== name) title.querySelector('b').textContent = name;
    const sub = tr('Éditeur de piste · cliquez pour renommer', 'Track editor · click to rename');
    if (title.querySelector('small').textContent !== sub) title.querySelector('small').textContent = sub;
    title.querySelector('.edit').dataset.apexTip = tr('Nom, auteur et environnement', 'Name, author and environment');
  }

  // the eraser among the tools on the right, above the placing tools
  function eraser(ui) {
    const tools = ui.querySelector(':scope > .editor-side-toolbar-ui');
    const erase = ui.querySelector('.side-panel > .category-panel > button:has(> img[src$="erase.svg"])');
    if (!tools || !erase) return;
    tools.prepend(erase);
  }

  // the pieces' panel folds to the left (a tab "Pièces" brings it back); remembered
  const FOLD_KEY = 'apexEditorFolded';
  function fold(ui) {
    const side = ui.querySelector(':scope > .side');
    if (!side) return;
    let b = side.querySelector(':scope > .apex-ed-fold');
    if (!b) {
      b = document.createElement('button');
      b.type = 'button';
      b.className = 'apex-ed-fold';
      b.innerHTML = '<img src="images/ui/arrow.svg" alt=""><span></span>';
      b.addEventListener('click', () => {
        const folded = side.dataset.apexFolded == null;
        if (folded) side.dataset.apexFolded = ''; else delete side.dataset.apexFolded;
        try { localStorage.setItem(FOLD_KEY, folded ? '1' : ''); } catch (e) { /* no storage */ }
        fold(ui);
      });
      side.appendChild(b);
      try { if (localStorage.getItem(FOLD_KEY) === '1') side.dataset.apexFolded = ''; } catch (e) { /* no storage */ }
    }
    const folded = side.dataset.apexFolded != null;
    const label = folded ? tr('Pièces', 'Pieces') : '';
    if (b.querySelector('span').textContent !== label) b.querySelector('span').textContent = label;
    const tip = folded ? tr('Afficher les pièces', 'Show the pieces') : tr('Replier le panneau', 'Fold the panel');
    if (b.dataset.apexTip !== tip) b.dataset.apexTip = tip;
  }

  function pieces(ui) {
    const cats = ui.querySelector('.side-panel > .category-panel');
    if (!cats) return;
    const hint = tr('Gomme active : cliquez sur une pièce de la piste pour l’effacer. Choisissez une catégorie pour poser des pièces.',
      'Eraser on: click a piece of the track to delete it. Pick a category to place pieces.');
    if (cats.parentElement.dataset.apexHint !== hint) cats.parentElement.dataset.apexHint = hint;
    cats.querySelectorAll(':scope > button').forEach(b => {
      const c = b.dataset.apexCategory;
      const label = c != null ? CATEGORIES[c]?.() : null;
      if (label && b.dataset.apexLabel !== label) b.dataset.apexLabel = label;
    });
    // no category open yet: the roads, so the panel is never empty
    if (!ui.querySelector('.side-panel > .part-panel:not(.hidden)') && !cats.dataset.apexOpened) {
      const road = cats.querySelector(':scope > button[data-apex-category="1"]');
      if (road) { cats.dataset.apexOpened = '1'; road.click(); }
    }
  }

  function setUp() {
    const ui = document.querySelector('#ui > .editor-ui');
    if (!ui) return;
    header(ui);
    pieces(ui);
    eraser(ui);
    fold(ui);
    tips(ui);
  }

  let queued = false;
  new MutationObserver(() => {
    if (queued) return;
    queued = true;
    requestAnimationFrame(() => { queued = false; setUp(); });
  }).observe(document.documentElement, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ['src', 'class'] });
})();
