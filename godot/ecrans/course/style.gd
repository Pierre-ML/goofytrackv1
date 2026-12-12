extends RefCounted
# Petits outils de style du HUD de course V3.0 (d'après game/mod/apex-theme.css, sections 2.30, 33 à 37).
# Les tailles du CSS sont données pour une fenêtre de 1600 x 900 ; le projet est en 1280 x 720 : `px()` applique 0,8.

const ECHELLE := 0.8
const FOND := Color(0.039, 0.047, 0.067, 0.88)  # rgba(10, 12, 17, 0.88)
const FOND_FORT := Color(0.039, 0.047, 0.067, 0.92)
const FOND_BARRE := Color(0.149, 0.161, 0.188, 0.86)  # rgba(38, 41, 48, 0.86) : barres d'outils segmentées
const VERT := Color("#2bb673")  # secteur plus rapide, écart « devant »
const VIOLET := Color("#9b5cff")  # meilleur secteur de la session
const JAUNE := Color("#f7c21a")  # secteur plus lent
const ROUGE := Color("#e5484d")  # écart « derrière »
const GRIS := Color(1, 1, 1, 0.08)
const GRIS_FINI := Color(1, 1, 1, 0.16)

static var _polices := {}


static func px(valeur: float) -> int:
	return maxi(1, roundi(valeur * ECHELLE))


# Barlow Condensed (600 ou 700) ou Barlow (400 à 700), avec espacement des lettres (en pixels) et chiffres tabulaires.
static func police(condense := true, poids := 700, espacement := 0.0) -> FontVariation:
	var cle := "%s%d%.1f" % [condense, poids, espacement]
	if not _polices.has(cle):
		var fichier := "res://ui/polices/%s-%d.woff2" % ["BarlowCondensed" if condense else "Barlow", poids]
		var variation := FontVariation.new()
		variation.base_font = load(fichier)
		variation.spacing_glyph = roundi(espacement)
		variation.opentype_features = {"tnum": 1}
		_polices[cle] = variation
	return _polices[cle]


static func etiquette(texte: String, taille: float, couleur := Color("#f3f5f8"), condense := true, poids := 700, espacement := 0.0) -> Label:
	var e := Label.new()
	e.text = texte
	e.add_theme_font_override("font", police(condense, poids, espacement))
	e.add_theme_font_size_override("font_size", px(taille))
	e.add_theme_color_override("font_color", couleur)
	e.mouse_filter = Control.MOUSE_FILTER_IGNORE
	e.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	return e


static func fond(couleur: Color, rayon := 4, marges := Vector4(0, 0, 0, 0)) -> StyleBoxFlat:
	var s := StyleBoxFlat.new()
	s.bg_color = couleur
	s.set_corner_radius_all(rayon)
	s.content_margin_left = marges.x
	s.content_margin_top = marges.y
	s.content_margin_right = marges.z
	s.content_margin_bottom = marges.w
	return s


static func ombre(s: StyleBoxFlat, taille := 12) -> StyleBoxFlat:
	s.shadow_color = Color(0, 0, 0, 0.35)
	s.shadow_size = taille
	s.shadow_offset = Vector2(0, 4)
	return s


# m:ss.mmm
static func temps(pas: int) -> String:
	@warning_ignore("integer_division")
	return "%d:%02d.%03d" % [pas / 60000, (pas / 1000) % 60, pas % 1000]


# ±0.000 (secondes), avec le vrai signe moins comme le mod.
static func ecart(pas: int) -> String:
	@warning_ignore("integer_division")
	return "%s%d.%03d" % ["−" if pas < 0 else "+", absi(pas) / 1000, absi(pas) % 1000]
