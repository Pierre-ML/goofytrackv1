extends SceneTree
## Génère `res://ui/theme.tres` d'après `game/mod/apex-theme.css` (couleurs de `ui/couleurs.gd`).
##
## Lancer depuis la racine du dépôt (après un premier import du projet, pour que les polices et les icônes existent) :
##   godot --headless --path godot --script res://ui/outils/generer_theme.gd
## Le fichier `theme.tres` est ensuite lu tel quel par le jeu (`gui/theme/custom` de project.godot) : ne pas le
## modifier à la main, changer ce script (ou `couleurs.gd`) et le relancer.
##
## Types du thème :
##   Button et variantes BoutonPrincipal, BoutonDanger, BoutonIcone, BoutonTexte, BoutonBascule (« Light » quand il
##   est enfoncé), BoutonOnglet, BoutonSegment, BoutonNavigation, BoutonRangee
##   PanelContainer et variantes Carte, CarteVerre, Modale, PanneauColonne, BarreHaut, BarreOnglets, CadreSegment,
##   Toast (+ ToastBon, ToastAlerte, ToastMauvais), AideTouches, Touche, Encart
##   Label et variantes TitreEcran, TitreSection, SurTitre, Valeur, ChiffreGrand, Message, Secondaire, Discret,
##   Bon, Mauvais, Alerte, Or, Accent
##   LineEdit, CheckButton (interrupteur), CheckBox, HSlider, ScrollBar, ProgressBar, HSeparator, TooltipPanel,
##   PopupMenu, OptionButton, TabBar, TabContainer

const C := preload("res://ui/couleurs.gd")
const DOSSIER_POLICES := "res://ui/polices/"
const DOSSIER_ICONES := "res://ui/icones/"
const CHEMIN_SORTIE := "res://ui/theme.tres"

var theme := Theme.new()

# Polices (FontVariation : espacement des lettres en pixels, chiffres tabulaires, comme le CSS).
var police_texte: Font          # Barlow 500, texte courant
var police_texte_semi: Font     # Barlow 600
var police_texte_gras: Font     # Barlow 700
var police_bouton: Font         # Barlow Condensed 700, lettres espacées de 0,08 em
var police_titre: Font          # Barlow Condensed 700, 0,04 em
var police_section: Font        # Barlow Condensed 700, 0,12 em
var police_surtitre: Font       # Barlow Condensed 700, 0,22 em
var police_chiffres: Font       # Barlow Condensed 700, sans espacement
var police_onglet: Font         # Barlow Condensed 600
var police_segment: Font        # Barlow Condensed 700, 0,04 em


func _init() -> void:
	_polices()
	theme.default_font = police_texte
	theme.default_font_size = C.TAILLE_TEXTE
	_boutons()
	_panneaux()
	_etiquettes()
	_champs()
	_cases_et_curseurs()
	_barres()
	_divers()
	var erreur := ResourceSaver.save(theme, CHEMIN_SORTIE)
	if erreur != OK:
		push_error("Impossible d'écrire %s (erreur %d)" % [CHEMIN_SORTIE, erreur])
	else:
		print("Thème écrit : ", CHEMIN_SORTIE)
	quit(0 if erreur == OK else 1)


# --- Outils ---------------------------------------------------------------------------------------------------------

func _police(fichier: String, espacement := 0.0, tabulaire := true) -> Font:
	var variation := FontVariation.new()
	variation.base_font = load(DOSSIER_POLICES + fichier) as Font
	variation.spacing_glyph = int(round(espacement))
	if tabulaire:
		variation.opentype_features = {"tnum": 1}
	return variation


func _polices() -> void:
	police_texte = _police("Barlow-500.woff2")
	police_texte_semi = _police("Barlow-600.woff2")
	police_texte_gras = _police("Barlow-700.woff2")
	police_bouton = _police("BarlowCondensed-700.woff2", 2)
	police_titre = _police("BarlowCondensed-700.woff2", 2)
	police_section = _police("BarlowCondensed-700.woff2", 3)
	police_surtitre = _police("BarlowCondensed-700.woff2", 3)
	police_chiffres = _police("BarlowCondensed-700.woff2", 0)
	police_onglet = _police("BarlowCondensed-600.woff2", 1)
	police_segment = _police("BarlowCondensed-700.woff2", 1)


## Fabrique un StyleBoxFlat. Options : fond, bord, bords (largeur commune ou Vector4 gauche/haut/droite/bas), rayon,
## marges (Vector4 gauche/haut/droite/bas), ombre (taille), ombre_decalage, ombre_couleur, expansion (px autour).
func _boite(o: Dictionary) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = o.get("fond", Color.TRANSPARENT)
	sb.draw_center = o.get("fond", Color.TRANSPARENT).a > 0.0 if not o.has("centre") else o["centre"]
	var bords = o.get("bords", 0)
	var largeurs: Vector4 = bords if bords is Vector4 else Vector4(bords, bords, bords, bords)
	sb.border_width_left = int(largeurs.x)
	sb.border_width_top = int(largeurs.y)
	sb.border_width_right = int(largeurs.z)
	sb.border_width_bottom = int(largeurs.w)
	sb.border_color = o.get("bord", Color.TRANSPARENT)
	var rayon: int = o.get("rayon", 0)
	sb.set_corner_radius_all(rayon)
	sb.corner_detail = 8 if rayon < 100 else 12
	sb.anti_aliasing = true
	var marges: Vector4 = o.get("marges", Vector4(0, 0, 0, 0))
	sb.content_margin_left = marges.x
	sb.content_margin_top = marges.y
	sb.content_margin_right = marges.z
	sb.content_margin_bottom = marges.w
	var expansion: int = o.get("expansion", 0)
	sb.expand_margin_left = expansion
	sb.expand_margin_top = expansion
	sb.expand_margin_right = expansion
	sb.expand_margin_bottom = expansion
	if o.has("ombre"):
		sb.shadow_size = o["ombre"]
		sb.shadow_color = o.get("ombre_couleur", C.OMBRE)
		sb.shadow_offset = o.get("ombre_decalage", Vector2.ZERO)
	return sb


func _marges(x: float, y: float) -> Vector4:
	return Vector4(x, y, x, y)


## Anneau de focus : trait rouge de 2 px à 2 px autour de l'élément (`.apx-pad-focus` du mod).
func _focus(rayon: int, expansion := 3) -> StyleBoxFlat:
	return _boite({"centre": false, "bords": 2, "bord": C.ACCENT, "rayon": rayon, "expansion": expansion})


func _couleurs_bouton(type: String, normal: Color, survol: Color, appuye: Color, desactive: Color, icone_appuye := Color.WHITE) -> void:
	theme.set_color("font_color", type, normal)
	theme.set_color("font_hover_color", type, survol)
	theme.set_color("font_focus_color", type, normal)
	theme.set_color("font_pressed_color", type, appuye)
	theme.set_color("font_hover_pressed_color", type, appuye)
	theme.set_color("font_disabled_color", type, desactive)
	theme.set_color("font_outline_color", type, Color.TRANSPARENT)
	theme.set_color("icon_normal_color", type, normal)
	theme.set_color("icon_hover_color", type, survol)
	theme.set_color("icon_focus_color", type, normal)
	theme.set_color("icon_pressed_color", type, icone_appuye)
	theme.set_color("icon_hover_pressed_color", type, icone_appuye)
	theme.set_color("icon_disabled_color", type, desactive)


func _styles_bouton(type: String, normal: StyleBox, survol: StyleBox, appuye: StyleBox, desactive: StyleBox, focus: StyleBox) -> void:
	theme.set_stylebox("normal", type, normal)
	theme.set_stylebox("hover", type, survol)
	theme.set_stylebox("pressed", type, appuye)
	theme.set_stylebox("hover_pressed", type, appuye)
	theme.set_stylebox("disabled", type, desactive)
	theme.set_stylebox("focus", type, focus)


func _variation(nom: String, base: String) -> void:
	theme.set_type_variation(nom, base)


# --- Boutons --------------------------------------------------------------------------------------------------------

func _boutons() -> void:
	var marges := Vector4(20, 10, 20, 10)
	var rayon := C.RAYON_MD
	var desactive_texte := Color(C.TEXTE_PALE.r, C.TEXTE_PALE.g, C.TEXTE_PALE.b, C.TEXTE_PALE.a * 0.7)
	var desactive := _boite({"fond": C.BOUTON_FOND, "rayon": rayon, "marges": marges})

	# Secondaire (le bouton par défaut) : fond sombre, bord clair.
	_styles_bouton("Button",
		_boite({"fond": C.BOUTON_FOND, "bord": C.BOUTON_BORD, "bords": 1, "rayon": rayon, "marges": marges}),
		_boite({"fond": C.BOUTON_FOND_SURVOL, "bord": C.BOUTON_BORD_SURVOL, "bords": 1, "rayon": rayon, "marges": marges}),
		_boite({"fond": C.BOUTON_FOND_APPUYE, "bord": Color(1, 1, 1, 0.3), "bords": 1, "rayon": rayon, "marges": marges}),
		desactive, _focus(rayon + 2))
	_couleurs_bouton("Button", C.TEXTE, C.TEXTE, C.TEXTE, desactive_texte)
	theme.set_font("font", "Button", police_bouton)
	theme.set_font_size("font_size", "Button", C.TAILLE_BOUTON)
	theme.set_constant("h_separation", "Button", 8)
	theme.set_constant("icon_max_width", "Button", 0)
	theme.set_constant("outline_size", "Button", 0)

	# Principal : l'action principale, rouge.
	_variation("BoutonPrincipal", "Button")
	_styles_bouton("BoutonPrincipal",
		_boite({"fond": C.ACCENT, "rayon": rayon, "marges": marges}),
		_boite({"fond": C.ACCENT_SURVOL, "rayon": rayon, "marges": marges}),
		_boite({"fond": C.ACCENT_APPUYE, "rayon": rayon, "marges": marges}),
		desactive, _focus(rayon + 2))
	_couleurs_bouton("BoutonPrincipal", C.ACCENT_TEXTE, C.ACCENT_TEXTE, C.ACCENT_TEXTE, desactive_texte)

	# Danger : comme « Quitter » de l'accueil, un peu plus rouge que les autres.
	_variation("BoutonDanger", "Button")
	_styles_bouton("BoutonDanger",
		_boite({"fond": Color(0.878, 0.039, 0.078, 0.08), "bord": C.BOUTON_BORD, "bords": 1, "rayon": rayon, "marges": marges}),
		_boite({"fond": Color(0.878, 0.039, 0.078, 0.18), "bord": C.ACCENT_ANNEAU, "bords": 1, "rayon": rayon, "marges": marges}),
		_boite({"fond": Color(0.878, 0.039, 0.078, 0.30), "bord": C.ACCENT_ANNEAU, "bords": 1, "rayon": rayon, "marges": marges}),
		desactive, _focus(rayon + 2))
	_couleurs_bouton("BoutonDanger", C.ACCENT_CLAIR, C.ACCENT_CLAIR, C.ACCENT_CLAIR, desactive_texte)

	# Icône : carré de 48 px, l'icône seule au milieu (marges de 12 px autour de l'icône de 24 px).
	_variation("BoutonIcone", "Button")
	var m_icone := _marges(12, 12)
	_styles_bouton("BoutonIcone",
		_boite({"fond": C.BOUTON_FOND, "bord": C.BOUTON_BORD, "bords": 1, "rayon": rayon, "marges": m_icone}),
		_boite({"fond": C.BOUTON_FOND_SURVOL, "bord": C.BOUTON_BORD_SURVOL, "bords": 1, "rayon": rayon, "marges": m_icone}),
		_boite({"fond": C.BOUTON_FOND_APPUYE, "bord": Color(1, 1, 1, 0.3), "bords": 1, "rayon": rayon, "marges": m_icone}),
		_boite({"fond": C.BOUTON_FOND, "rayon": rayon, "marges": m_icone}), _focus(rayon + 2))
	theme.set_constant("h_separation", "BoutonIcone", 0)

	# Texte : en pilule, sans bord (les barres de l'accueil), Barlow SemiBold.
	_variation("BoutonTexte", "Button")
	var m_texte := Vector4(16, 8, 16, 8)
	_styles_bouton("BoutonTexte",
		_boite({"fond": Color(1, 1, 1, 0.0), "rayon": C.RAYON_PILULE, "marges": m_texte}),
		_boite({"fond": C.REMPLISSAGE_SURVOL, "rayon": C.RAYON_PILULE, "marges": m_texte}),
		_boite({"fond": C.BOUTON_FOND_APPUYE, "rayon": C.RAYON_PILULE, "marges": m_texte}),
		_boite({"fond": Color(1, 1, 1, 0.0), "rayon": C.RAYON_PILULE, "marges": m_texte}), _focus(C.RAYON_PILULE))
	_couleurs_bouton("BoutonTexte", C.TEXTE_PALE, C.TEXTE, C.TEXTE, desactive_texte)
	theme.set_font("font", "BoutonTexte", police_texte_semi)
	theme.set_font_size("font_size", "BoutonTexte", 17)

	# Bascule : comme le secondaire, mais « Light » (fond blanc, texte sombre) quand il est enfoncé.
	_variation("BoutonBascule", "Button")
	var clair := _boite({"fond": C.TEXTE, "rayon": rayon, "marges": marges})
	theme.set_stylebox("pressed", "BoutonBascule", clair)
	theme.set_stylebox("hover_pressed", "BoutonBascule", clair)
	theme.set_color("font_pressed_color", "BoutonBascule", C.TEXTE_SUR_CLAIR)
	theme.set_color("font_hover_pressed_color", "BoutonBascule", C.TEXTE_SUR_CLAIR)
	theme.set_color("icon_pressed_color", "BoutonBascule", C.TEXTE_SUR_CLAIR)
	theme.set_color("icon_hover_pressed_color", "BoutonBascule", C.TEXTE_SUR_CLAIR)

	# Onglet : texte sur fond sombre, l'onglet choisi est souligné en rouge (barre de l'atelier : 4 px).
	_variation("BoutonOnglet", "Button")
	var m_onglet := Vector4(22, 18, 22, 15)
	var bas := Vector4(0, 0, 0, 4)
	_styles_bouton("BoutonOnglet",
		_boite({"fond": Color(1, 1, 1, 0.0), "bords": bas, "bord": Color(1, 1, 1, 0.0), "marges": m_onglet, "centre": false}),
		_boite({"fond": Color(1, 1, 1, 0.04), "bords": bas, "bord": Color(1, 1, 1, 0.0), "marges": m_onglet}),
		_boite({"fond": Color(1, 1, 1, 0.07), "bords": bas, "bord": C.ACCENT, "marges": m_onglet}),
		_boite({"fond": Color(1, 1, 1, 0.0), "bords": bas, "bord": Color(1, 1, 1, 0.0), "marges": m_onglet, "centre": false}),
		_focus(0, 0))
	_couleurs_bouton("BoutonOnglet", C.TEXTE_ATTENUE, C.TEXTE, C.TEXTE, C.TEXTE_DISCRET)
	theme.set_font("font", "BoutonOnglet", police_onglet)
	theme.set_font_size("font_size", "BoutonOnglet", 20)

	# Segment : une option d'un contrôle segmenté (dans un CadreSegment) ; l'option choisie est blanche.
	_variation("BoutonSegment", "Button")
	var m_segment := Vector4(16, 7, 16, 7)
	_styles_bouton("BoutonSegment",
		_boite({"fond": Color(1, 1, 1, 0.0), "rayon": C.RAYON_SM, "marges": m_segment, "centre": false}),
		_boite({"fond": Color(1, 1, 1, 0.08), "rayon": C.RAYON_SM, "marges": m_segment}),
		_boite({"fond": C.TEXTE, "rayon": C.RAYON_SM, "marges": m_segment}),
		_boite({"fond": Color(1, 1, 1, 0.0), "rayon": C.RAYON_SM, "marges": m_segment, "centre": false}),
		_focus(C.RAYON_SM + 2, 2))
	_couleurs_bouton("BoutonSegment", C.TEXTE_PALE, C.TEXTE, C.TEXTE_SUR_CLAIR, C.TEXTE_DISCRET, C.TEXTE_SUR_CLAIR)
	theme.set_color("font_hover_pressed_color", "BoutonSegment", C.TEXTE_SUR_CLAIR)
	theme.set_font("font", "BoutonSegment", police_segment)
	theme.set_font_size("font_size", "BoutonSegment", 18)

	# Navigation : une catégorie de la liste de gauche des réglages ; la choisie a un filet rouge à gauche.
	_variation("BoutonNavigation", "Button")
	var m_nav := Vector4(20, 17, 20, 17)
	var gauche := Vector4(4, 0, 0, 0)
	_styles_bouton("BoutonNavigation",
		_boite({"fond": Color(1, 1, 1, 0.0), "rayon": C.RAYON_SM, "marges": m_nav, "centre": false}),
		_boite({"fond": Color(1, 1, 1, 0.04), "rayon": C.RAYON_SM, "marges": m_nav}),
		_boite({"fond": Color(1, 1, 1, 0.07), "rayon": C.RAYON_SM, "bords": gauche, "bord": C.ACCENT, "marges": Vector4(20, 17, 20, 17)}),
		_boite({"fond": Color(1, 1, 1, 0.0), "rayon": C.RAYON_SM, "marges": m_nav, "centre": false}),
		_focus(C.RAYON_SM + 2, 2))
	_couleurs_bouton("BoutonNavigation", C.TEXTE_ATTENUE, C.TEXTE, C.TEXTE, C.TEXTE_DISCRET)
	theme.set_font("font", "BoutonNavigation", police_texte_semi)
	theme.set_font_size("font_size", "BoutonNavigation", 19)

	# Rangée de liste : un bouton large (le contenu est un HBox dans le bouton), filet en bas, survol clair.
	_variation("BoutonRangee", "Button")
	var m_rangee := Vector4(16, 12, 16, 12)
	var filet := Vector4(0, 0, 0, 1)
	_styles_bouton("BoutonRangee",
		_boite({"fond": Color(1, 1, 1, 0.0), "bords": filet, "bord": C.LIGNE, "marges": m_rangee, "centre": false}),
		_boite({"fond": Color(1, 1, 1, 0.04), "bords": filet, "bord": C.LIGNE, "marges": m_rangee}),
		_boite({"fond": Color(1, 1, 1, 0.07), "bords": Vector4(4, 0, 0, 1), "bord": C.ACCENT, "marges": m_rangee}),
		_boite({"fond": Color(1, 1, 1, 0.0), "bords": filet, "bord": C.LIGNE, "marges": m_rangee, "centre": false}),
		_focus(0, 0))
	_couleurs_bouton("BoutonRangee", C.TEXTE, C.TEXTE, C.TEXTE, C.TEXTE_DISCRET)


# --- Panneaux -------------------------------------------------------------------------------------------------------

func _panneaux() -> void:
	var carte := _boite({"fond": C.ENCRE_850, "bord": C.LIGNE, "bords": 1, "rayon": C.RAYON_XL, "marges": _marges(18, 18),
		"ombre": 24, "ombre_decalage": Vector2(0, 10)})
	theme.set_stylebox("panel", "PanelContainer", carte)
	theme.set_stylebox("panel", "Panel", carte)

	_variation("Carte", "PanelContainer")
	theme.set_stylebox("panel", "Carte", carte)

	_variation("CarteVerre", "PanelContainer")
	theme.set_stylebox("panel", "CarteVerre", _boite({"fond": Color(0.039, 0.047, 0.067, 0.92), "bord": C.LIGNE, "bords": 1,
		"rayon": C.RAYON_MD, "marges": Vector4(28, 20, 28, 20)}))

	_variation("Modale", "PanelContainer")
	theme.set_stylebox("panel", "Modale", _boite({"fond": C.ENCRE_850, "bord": C.LIGNE, "bords": 1, "rayon": C.RAYON_XL,
		"marges": _marges(18, 18), "ombre": 40, "ombre_decalage": Vector2(0, 18)}))

	_variation("PanneauColonne", "PanelContainer")
	theme.set_stylebox("panel", "PanneauColonne", _boite({"fond": C.VERRE_FORT, "bord": C.LIGNE, "bords": Vector4(1, 0, 1, 0),
		"marges": _marges(16, 16)}))

	_variation("BarreHaut", "PanelContainer")
	theme.set_stylebox("panel", "BarreHaut", _boite({"fond": C.FOND_ECRAN, "bord": C.LIGNE, "bords": Vector4(0, 0, 0, 1),
		"marges": Vector4(48, 20, 48, 20)}))

	_variation("BarreOnglets", "PanelContainer")
	theme.set_stylebox("panel", "BarreOnglets", _boite({"fond": C.ENCRE_900, "bord": C.LIGNE, "bords": Vector4(0, 0, 0, 1)}))

	_variation("CadreSegment", "PanelContainer")
	theme.set_stylebox("panel", "CadreSegment", _boite({"fond": Color(1, 1, 1, 0.05), "bord": Color(1, 1, 1, 0.08), "bords": 1,
		"rayon": C.RAYON_MD, "marges": _marges(3, 3)}))

	_variation("Encart", "PanelContainer")
	theme.set_stylebox("panel", "Encart", _boite({"fond": C.REMPLISSAGE, "bord": C.LIGNE, "bords": 1, "rayon": C.RAYON_LG,
		"marges": _marges(16, 12)}))

	# Notification : verre sombre et filet de couleur à gauche selon le type.
	var types := {"Toast": C.ACCENT, "ToastBon": C.BON, "ToastAlerte": C.ALERTE, "ToastMauvais": C.MAUVAIS}
	for nom in types:
		_variation(nom, "PanelContainer")
		theme.set_stylebox("panel", nom, _boite({"fond": C.VERRE_FORT, "bord": types[nom], "bords": Vector4(3, 0, 0, 0),
			"rayon": C.RAYON_MD, "marges": Vector4(18, 12, 18, 12), "ombre": 20, "ombre_decalage": Vector2(0, 8)}))

	# Aide de touches : bandeau de verre avec filet rouge, et la « touche » en petite pastille.
	_variation("AideTouches", "PanelContainer")
	theme.set_stylebox("panel", "AideTouches", _boite({"fond": C.VERRE_FORT, "bord": C.ACCENT, "bords": Vector4(3, 0, 0, 0),
		"rayon": C.RAYON_MD, "marges": Vector4(16, 8, 16, 8)}))
	_variation("Touche", "PanelContainer")
	theme.set_stylebox("panel", "Touche", _boite({"fond": Color(1, 1, 1, 0.10), "bord": C.LIGNE_FORTE, "bords": 1,
		"rayon": C.RAYON_SM + 1, "marges": Vector4(8, 2, 8, 2)}))


# --- Textes ---------------------------------------------------------------------------------------------------------

func _etiquette(nom: String, police: Font, taille: int, couleur: Color) -> void:
	_variation(nom, "Label")
	theme.set_font("font", nom, police)
	theme.set_font_size("font_size", nom, taille)
	theme.set_color("font_color", nom, couleur)


func _etiquettes() -> void:
	theme.set_font("font", "Label", police_texte)
	theme.set_font_size("font_size", "Label", C.TAILLE_TEXTE)
	theme.set_color("font_color", "Label", C.TEXTE)
	theme.set_color("font_shadow_color", "Label", Color.TRANSPARENT)
	theme.set_constant("line_spacing", "Label", 2)

	# Titres, chiffres : Barlow Condensed Bold. Les majuscules viennent de la propriété `uppercase` du Label.
	_etiquette("TitreEcran", police_titre, C.TAILLE_TITRE_ECRAN, C.TEXTE)
	_etiquette("TitreSection", police_section, C.TAILLE_TITRE_SECTION, C.TEXTE)
	theme.set_stylebox("normal", "TitreSection", _boite({"fond": Color(1, 1, 1, 0.0), "bord": C.ACCENT, "bords": Vector4(4, 0, 0, 0),
		"marges": Vector4(14, 0, 0, 0), "centre": false}))
	_etiquette("SurTitre", police_surtitre, 15, C.TEXTE_ATTENUE)
	_etiquette("Valeur", police_chiffres, 26, C.TEXTE)
	_etiquette("ChiffreGrand", police_chiffres, 40, C.TEXTE)
	_etiquette("Message", police_texte, 22, C.TEXTE)
	_etiquette("Secondaire", police_texte, C.TAILLE_PETIT, C.TEXTE_ATTENUE)
	_etiquette("Discret", police_texte, C.TAILLE_PETIT, C.TEXTE_DISCRET)
	_etiquette("Accent", police_chiffres, 26, C.ACCENT)
	_etiquette("Bon", police_chiffres, 26, C.BON)
	_etiquette("Mauvais", police_chiffres, 26, C.MAUVAIS)
	_etiquette("Alerte", police_chiffres, 26, C.ALERTE)
	_etiquette("Or", police_chiffres, 26, C.OR)
	_etiquette("Meilleur", police_chiffres, 26, C.MEILLEUR)
	_etiquette("RecordPerso", police_chiffres, 26, C.RECORD_PERSO)
	_etiquette("Lent", police_chiffres, 26, C.LENT)


# --- Champs de saisie -----------------------------------------------------------------------------------------------

func _champs() -> void:
	var m := Vector4(14, 10, 14, 10)
	var rayon := C.RAYON_MD
	for type in ["LineEdit", "TextEdit"]:
		theme.set_stylebox("normal", type, _boite({"fond": C.ENCRE_950, "bord": C.LIGNE, "bords": 1, "rayon": rayon, "marges": m}))
		# Focus : bord rouge et halo doux (`box-shadow: 0 0 0 3px accent-soft`).
		theme.set_stylebox("focus", type, _boite({"fond": C.ENCRE_950, "bord": C.ACCENT_ANNEAU, "bords": 1, "rayon": rayon,
			"marges": m, "ombre": 3, "ombre_couleur": C.ACCENT_DOUX}))
		theme.set_stylebox("read_only", type, _boite({"fond": C.ENCRE_900, "bord": C.LIGNE, "bords": 1, "rayon": rayon, "marges": m}))
		theme.set_color("font_color", type, C.TEXTE)
		theme.set_color("font_selected_color", type, C.ACCENT_TEXTE)
		theme.set_color("font_uneditable_color", type, C.TEXTE_ATTENUE)
		theme.set_color("font_placeholder_color", type, C.TEXTE_DISCRET)
		theme.set_color("caret_color", type, C.TEXTE)
		theme.set_color("selection_color", type, C.ACCENT)
		theme.set_color("clear_button_color", type, C.TEXTE_ATTENUE)
		theme.set_color("clear_button_color_pressed", type, C.TEXTE)
		theme.set_font("font", type, police_texte)
		theme.set_font_size("font_size", type, C.TAILLE_TEXTE)
		theme.set_constant("caret_width", type, 2)
		theme.set_constant("minimum_character_width", type, 4)


# --- Cases, interrupteurs, curseurs ---------------------------------------------------------------------------------

func _icone(nom: String) -> Texture2D:
	return load(DOSSIER_ICONES + nom + ".svg") as Texture2D


func _cases_et_curseurs() -> void:
	# CheckButton = interrupteur (44 x 22) ; CheckBox = case à cocher.
	var vide := StyleBoxEmpty.new()
	for type in ["CheckButton", "CheckBox"]:
		for etat in ["normal", "hover", "pressed", "hover_pressed", "disabled"]:
			theme.set_stylebox(etat, type, vide)
		theme.set_stylebox("focus", type, _focus(C.RAYON_MD, 3))
		theme.set_color("font_color", type, C.TEXTE)
		theme.set_color("font_hover_color", type, C.TEXTE)
		theme.set_color("font_focus_color", type, C.TEXTE)
		theme.set_color("font_pressed_color", type, C.TEXTE)
		theme.set_color("font_hover_pressed_color", type, C.TEXTE)
		theme.set_color("font_disabled_color", type, C.TEXTE_DISCRET)
		theme.set_font("font", type, police_texte_gras)
		theme.set_font_size("font_size", type, 17)
		theme.set_constant("h_separation", type, 14)
		theme.set_constant("check_v_offset", type, 0)
	theme.set_icon("checked", "CheckButton", _icone("interrupteur_on"))
	theme.set_icon("unchecked", "CheckButton", _icone("interrupteur_off"))
	theme.set_icon("checked_disabled", "CheckButton", _icone("interrupteur_on_inactif"))
	theme.set_icon("unchecked_disabled", "CheckButton", _icone("interrupteur_off_inactif"))
	theme.set_icon("checked_mirrored", "CheckButton", _icone("interrupteur_on"))
	theme.set_icon("unchecked_mirrored", "CheckButton", _icone("interrupteur_off"))
	theme.set_icon("checked_disabled_mirrored", "CheckButton", _icone("interrupteur_on_inactif"))
	theme.set_icon("unchecked_disabled_mirrored", "CheckButton", _icone("interrupteur_off_inactif"))
	theme.set_icon("checked", "CheckBox", _icone("case_on"))
	theme.set_icon("unchecked", "CheckBox", _icone("case_off"))
	theme.set_icon("checked_disabled", "CheckBox", _icone("case_on"))
	theme.set_icon("unchecked_disabled", "CheckBox", _icone("case_off"))

	# Curseurs : rail de 6 px, poignée ronde rouge de 22 px avec son halo.
	for type in ["HSlider", "VSlider"]:
		var rail := _boite({"fond": C.ENCRE_600, "rayon": C.RAYON_PILULE, "marges": _marges(3, 3)})
		theme.set_stylebox("slider", type, rail)
		theme.set_stylebox("grabber_area", type, rail)
		theme.set_stylebox("grabber_area_highlight", type, rail)
		theme.set_icon("grabber", type, _icone("curseur"))
		theme.set_icon("grabber_highlight", type, _icone("curseur_survol"))
		theme.set_icon("grabber_disabled", type, _icone("curseur"))
		theme.set_constant("center_grabber", type, 0)


# --- Barres : défilement, progression, séparateur ------------------------------------------------------------------

func _barres() -> void:
	for type in ["VScrollBar", "HScrollBar"]:
		var vertical: bool = type == "VScrollBar"
		var piste := StyleBoxEmpty.new()
		piste.content_margin_left = 4 if vertical else 0
		piste.content_margin_right = 4 if vertical else 0
		piste.content_margin_top = 0 if vertical else 4
		piste.content_margin_bottom = 0 if vertical else 4
		theme.set_stylebox("scroll", type, piste)
		theme.set_stylebox("scroll_focus", type, piste)
		theme.set_stylebox("grabber", type, _boite({"fond": Color(1, 1, 1, 0.22), "rayon": C.RAYON_PILULE}))
		theme.set_stylebox("grabber_highlight", type, _boite({"fond": Color(1, 1, 1, 0.4), "rayon": C.RAYON_PILULE}))
		theme.set_stylebox("grabber_pressed", type, _boite({"fond": Color(1, 1, 1, 0.5), "rayon": C.RAYON_PILULE}))
	theme.set_constant("scrollbar_h_separation", "ScrollContainer", 6)
	theme.set_constant("scrollbar_v_separation", "ScrollContainer", 6)

	# Barre de progression : fine, rouge, avec une lueur.
	theme.set_stylebox("background", "ProgressBar", _boite({"fond": C.ENCRE_700, "rayon": C.RAYON_PILULE, "marges": _marges(0, 3)}))
	theme.set_stylebox("fill", "ProgressBar", _boite({"fond": C.ACCENT, "rayon": C.RAYON_PILULE, "marges": _marges(0, 3),
		"ombre": 7, "ombre_couleur": Color(0.878, 0.039, 0.078, 0.6)}))
	theme.set_font("font", "ProgressBar", police_chiffres)
	theme.set_font_size("font_size", "ProgressBar", 16)
	theme.set_color("font_color", "ProgressBar", C.TEXTE)

	var filet := StyleBoxLine.new()
	filet.color = C.LIGNE
	filet.thickness = 1
	theme.set_stylebox("separator", "HSeparator", filet)
	theme.set_constant("separation", "HSeparator", 14)
	var filet_v := StyleBoxLine.new()
	filet_v.color = C.LIGNE
	filet_v.thickness = 1
	filet_v.vertical = true
	theme.set_stylebox("separator", "VSeparator", filet_v)
	theme.set_constant("separation", "VSeparator", 14)


# --- Infobulles, menus déroulants, onglets natifs --------------------------------------------------------------------

func _divers() -> void:
	theme.set_stylebox("panel", "TooltipPanel", _boite({"fond": C.VERRE_FORT, "bord": C.LIGNE_FORTE, "bords": 1, "rayon": C.RAYON_MD,
		"marges": Vector4(12, 8, 12, 8), "ombre": 16, "ombre_decalage": Vector2(0, 6)}))
	theme.set_font("font", "TooltipLabel", police_texte)
	theme.set_font_size("font_size", "TooltipLabel", C.TAILLE_PETIT)
	theme.set_color("font_color", "TooltipLabel", C.TEXTE)

	# Menu déroulant (OptionButton, PopupMenu) : une carte, survol clair.
	theme.set_stylebox("panel", "PopupMenu", _boite({"fond": C.ENCRE_850, "bord": C.LIGNE_FORTE, "bords": 1, "rayon": C.RAYON_LG,
		"marges": _marges(6, 6), "ombre": 24, "ombre_decalage": Vector2(0, 10)}))
	theme.set_stylebox("hover", "PopupMenu", _boite({"fond": C.REMPLISSAGE_SURVOL, "rayon": C.RAYON_SM}))
	theme.set_stylebox("separator", "PopupMenu", theme.get_stylebox("separator", "HSeparator"))
	theme.set_color("font_color", "PopupMenu", C.TEXTE_PALE)
	theme.set_color("font_hover_color", "PopupMenu", C.TEXTE)
	theme.set_color("font_separator_color", "PopupMenu", C.TEXTE_ATTENUE)
	theme.set_font("font", "PopupMenu", police_texte_semi)
	theme.set_font_size("font_size", "PopupMenu", C.TAILLE_TEXTE)
	theme.set_constant("v_separation", "PopupMenu", 8)
	theme.set_constant("item_start_padding", "PopupMenu", 8)
	theme.set_constant("item_end_padding", "PopupMenu", 8)

	for etat in ["normal", "hover", "pressed", "disabled", "focus"]:
		theme.set_stylebox(etat, "OptionButton", theme.get_stylebox(etat, "Button"))
	theme.set_stylebox("hover_pressed", "OptionButton", theme.get_stylebox("hover_pressed", "Button"))
	for couleur in ["font_color", "font_hover_color", "font_focus_color", "font_pressed_color", "font_hover_pressed_color", "font_disabled_color"]:
		theme.set_color(couleur, "OptionButton", theme.get_color(couleur, "Button"))
	theme.set_font("font", "OptionButton", police_bouton)
	theme.set_font_size("font_size", "OptionButton", C.TAILLE_BOUTON)
	theme.set_icon("arrow", "OptionButton", _icone("menu_deroulant"))
	theme.set_color("icon_normal_color", "OptionButton", C.TEXTE)
	theme.set_constant("arrow_margin", "OptionButton", 12)
	theme.set_constant("h_separation", "OptionButton", 8)

	# Onglets natifs (TabBar, TabContainer) : même style que BoutonOnglet.
	var m_onglet := Vector4(22, 18, 22, 15)
	var bas := Vector4(0, 0, 0, 4)
	for type in ["TabBar", "TabContainer"]:
		theme.set_stylebox("tab_unselected", type, _boite({"fond": Color(1, 1, 1, 0.0), "bords": bas, "bord": Color(1, 1, 1, 0.0), "marges": m_onglet, "centre": false}))
		theme.set_stylebox("tab_hovered", type, _boite({"fond": Color(1, 1, 1, 0.04), "bords": bas, "bord": Color(1, 1, 1, 0.0), "marges": m_onglet}))
		theme.set_stylebox("tab_selected", type, _boite({"fond": Color(1, 1, 1, 0.07), "bords": bas, "bord": C.ACCENT, "marges": m_onglet}))
		theme.set_stylebox("tab_disabled", type, _boite({"fond": Color(1, 1, 1, 0.0), "bords": bas, "bord": Color(1, 1, 1, 0.0), "marges": m_onglet, "centre": false}))
		theme.set_stylebox("tab_focus", type, _focus(0, 0))
		theme.set_color("font_unselected_color", type, C.TEXTE_ATTENUE)
		theme.set_color("font_hovered_color", type, C.TEXTE)
		theme.set_color("font_selected_color", type, C.TEXTE)
		theme.set_color("font_disabled_color", type, C.TEXTE_DISCRET)
		theme.set_font("font", type, police_onglet)
		theme.set_font_size("font_size", type, 20)
	theme.set_stylebox("panel", "TabContainer", theme.get_stylebox("panel", "Carte"))
	theme.set_stylebox("tabbar_background", "TabContainer", _boite({"fond": C.ENCRE_900, "bord": C.LIGNE, "bords": Vector4(0, 0, 0, 1)}))
