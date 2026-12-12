class_name Couleurs
extends RefCounted
## Couleurs, rayons et tailles de l'interface V3.0 de GoofyTrack.
##
## Reprend les variables `--apx-*` de `game/mod/apex-theme.css` (le nom CSS est donné en commentaire).
## Le thème (`ui/theme.tres`, généré par `ui/outils/generer_theme.gd`) et les composants lisent ces constantes :
## pour changer une couleur, la changer ici puis régénérer le thème.

# Encre (surfaces) : --apx-ink-*
const ENCRE_950 := Color("#07080b")
const ENCRE_900 := Color("#0a0c11")
const ENCRE_850 := Color("#11141b")
const ENCRE_800 := Color("#171b24")
const ENCRE_700 := Color("#222835")
const ENCRE_600 := Color("#2f3747")

# Texte : --apx-fg, --apx-fg-muted, --apx-fg-subtle, --apx-fg-dim
const TEXTE := Color("#f3f5f8")
const TEXTE_ATTENUE := Color(0.953, 0.961, 0.973, 0.62)
const TEXTE_DISCRET := Color(0.953, 0.961, 0.973, 0.36)
const TEXTE_PALE := Color(0.953, 0.961, 0.973, 0.68)
## Texte sur fond clair (bouton « sélectionné », onglet actif) : #0a0c11 dans le CSS.
const TEXTE_SUR_CLAIR := Color("#0a0c11")

# Accent et états : --apx-accent*, --apx-good, --apx-bad, --apx-warn
const ACCENT := Color("#e00a14")
const ACCENT_SURVOL := Color("#ff3a42")
const ACCENT_APPUYE := Color("#b0070f")
const ACCENT_TEXTE := Color("#ffffff")
const ACCENT_DOUX := Color(0.878, 0.039, 0.078, 0.13)
const ACCENT_ANNEAU := Color(0.878, 0.039, 0.078, 0.55)
## Texte du bouton « Quitter » : #ff4d55 dans le CSS.
const ACCENT_CLAIR := Color("#ff4d55")
const BON := Color("#4ff0a1")
const MAUVAIS := Color("#ff3d3d")
const ALERTE := Color("#ffb020")

# Chronos et statuts : --apx-best, --apx-pb, --apx-slow, --apx-online, --apx-gold
const MEILLEUR := Color("#9b5cff")
const RECORD_PERSO := Color("#2bb673")
const LENT := Color("#f7c21a")
const EN_LIGNE := Color("#4ff0a1")
const OR := Color("#f7c21a")

# Boutons : --apx-btn-fill, --apx-btn-border
const BOUTON_FOND := Color(1, 1, 1, 0.05)
const BOUTON_BORD := Color(1, 1, 1, 0.14)
const BOUTON_FOND_SURVOL := Color(1, 1, 1, 0.10)
const BOUTON_BORD_SURVOL := Color(1, 1, 1, 0.24)
const BOUTON_FOND_APPUYE := Color(1, 1, 1, 0.16)

# Lignes, verre, profondeur : --apx-line, --apx-line-strong, --apx-fill, --apx-fill-hover, --apx-glass
const LIGNE := Color(1, 1, 1, 0.09)
const LIGNE_FORTE := Color(1, 1, 1, 0.18)
const REMPLISSAGE := Color(1, 1, 1, 0.055)
const REMPLISSAGE_SURVOL := Color(1, 1, 1, 0.11)
const VERRE := Color(0.039, 0.047, 0.067, 0.72)
const VERRE_FORT := Color(0.039, 0.047, 0.067, 0.9)
## Voile derrière une fenêtre modale : rgba(4, 5, 8, 0.62).
const VOILE := Color(0.016, 0.02, 0.031, 0.62)
## Fond de l'écran de réglages et de la barre du haut : rgba(8, 10, 14, 0.96).
const FOND_ECRAN := Color(0.031, 0.039, 0.055, 0.96)
const OMBRE := Color(0, 0, 0, 0.45)

# Rayons : --apx-r-sm, --apx-r-md, --apx-r-lg, --apx-r-xl, --apx-r-pill
const RAYON_SM := 2
const RAYON_MD := 4
const RAYON_LG := 6
const RAYON_XL := 8
const RAYON_PILULE := 999

# Tailles de texte (px) utilisées par le thème et les composants.
const TAILLE_TEXTE := 18
const TAILLE_BOUTON := 20
const TAILLE_PETIT := 15
const TAILLE_TITRE_ECRAN := 44
const TAILLE_TITRE_SECTION := 22
