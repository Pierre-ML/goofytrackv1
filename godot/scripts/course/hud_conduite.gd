extends Control
# Le HUD de conduite V3.0 (apex-theme.css, section 2.30 ; game/mod/apex-gearbox.js et apex-endurance.js) :
#   - en bas à droite : la vitesse en gros (« KM/H »), le rapport engagé (N, R, 1 à 7) dans sa case, et dessous le
#     compte-tours de 12 voyants (7 verts, 3 jaunes, 2 rouges près du point de passage) ;
#   - en mode Endurance, au-dessus : la jauge d'essence et de pneus (barres, valeurs) et l'état (« À sec », « Stands »...) ;
#   - la surface sous la voiture (« Sable », « Herbe ») quand ce n'est pas la route ;
#   - en bas au centre, au-dessus du chrono : le mode (Endurance, fantôme solide) et son avertissement ;
#   - un flash rouge discret à chaque contact avec une autre voiture.
# Il n'affiche que ce qu'on lui donne (afficher) : aucune logique de jeu ici.

const Style := preload("res://ecrans/course/style.gd")
const NOMBRE_VOYANTS := 12
const VOYANTS_VERTS := 7   # 0 à 6 verts, 7 à 9 jaunes, 10 et 11 rouges
const VOYANTS_JAUNES := 10
const VERT := Color("#2bb673")
const JAUNE := Color("#f7c21a")
const ROUGE := Color("#ff3b45")
const ETEINT := Color(1, 1, 1, 0.12)
const DUREE_FLASH := 0.35  # secondes
const FLASH_MAX := 0.22  # opacité du flash au contact
const RESERVE := 0.2  # fraction du réservoir sous laquelle la jauge passe au rouge

var _voyants: Array[Panel] = []
var _styles_voyants := {}
var _colonne: VBoxContainer
var _vitesse: Label
var _rapport: Label
var _surface: Label
var _bloc_endurance: PanelContainer
var _carburant_valeur: Label
var _carburant_barre: ProgressBar
var _pneus_valeur: Label
var _pneus_barre: ProgressBar
var _etat: Label
var _mode: Label
var _flash: ColorRect
var _force_flash := 0.0
var _replay := false


func _ready() -> void:
	name = "HudConduite"
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_flash = ColorRect.new()
	_flash.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_flash.color = Color(1, 0.15, 0.1, 0.0)
	_flash.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_flash)
	_construire_colonne()
	_etat = Style.etiquette("", 34, Color("#ff6b73"), true, 700, 2.0)
	_etat.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
	_etat.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_etat.offset_top = Style.px(176)
	add_child(_etat)
	_mode = Style.etiquette("", 16, Couleurs.ALERTE, false, 600)
	_mode.set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM)
	_mode.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_mode.grow_vertical = Control.GROW_DIRECTION_BEGIN
	_mode.offset_bottom = -Style.px(130)
	_mode.add_theme_constant_override("outline_size", 5)
	_mode.add_theme_color_override("font_outline_color", Color.BLACK)
	add_child(_mode)


func _construire_colonne() -> void:
	_colonne = VBoxContainer.new()
	_colonne.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_RIGHT)
	_colonne.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	_colonne.grow_vertical = Control.GROW_DIRECTION_BEGIN
	_colonne.offset_right = -Style.px(16)
	_colonne.offset_bottom = -Style.px(16)
	_colonne.add_theme_constant_override("separation", 0)
	_colonne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_colonne)
	_construire_endurance()
	_surface = Style.etiquette("", 22, Couleurs.OR, true, 700, 1.0)
	_surface.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_surface.add_theme_constant_override("outline_size", 5)
	_surface.add_theme_color_override("font_outline_color", Color.BLACK)
	_colonne.add_child(_surface)
	# la vitesse et le rapport
	var boite := PanelContainer.new()
	boite.custom_minimum_size = Vector2(Style.px(264), 0)
	var haut := Style.fond(Style.FOND, 4, Vector4(Style.px(18), Style.px(10), Style.px(18), Style.px(8)))
	haut.corner_radius_bottom_left = 0
	haut.corner_radius_bottom_right = 0
	boite.add_theme_stylebox_override("panel", haut)
	boite.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_colonne.add_child(boite)
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", Style.px(8))
	ligne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	boite.add_child(ligne)
	_vitesse = Style.etiquette("0", 64)
	_vitesse.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	ligne.add_child(_vitesse)
	var unite := Style.etiquette("KM/H", 15, Couleurs.TEXTE_ATTENUE, true, 700, 2.0)
	unite.size_flags_vertical = Control.SIZE_SHRINK_END
	unite.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	unite.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	unite.add_theme_constant_override("line_spacing", 0)
	var marge_unite := MarginContainer.new()
	marge_unite.add_theme_constant_override("margin_bottom", Style.px(10))
	marge_unite.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	marge_unite.mouse_filter = Control.MOUSE_FILTER_IGNORE
	marge_unite.add_child(unite)
	ligne.add_child(marge_unite)
	var case := PanelContainer.new()
	var contour := Style.fond(Color(0, 0, 0, 0), 4, Vector4(Style.px(8), Style.px(6), Style.px(8), Style.px(6)))
	contour.set_border_width_all(2)
	contour.border_color = Color(0.953, 0.961, 0.973, 0.85)
	case.add_theme_stylebox_override("panel", contour)
	case.custom_minimum_size = Vector2(Style.px(44), 0)
	case.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	case.mouse_filter = Control.MOUSE_FILTER_IGNORE
	ligne.add_child(case)
	_rapport = Style.etiquette("N", 34)
	case.add_child(_rapport)
	# les 12 voyants
	var bas := PanelContainer.new()
	var fond_bas := Style.fond(Style.FOND, 4, Vector4(Style.px(18), 0, Style.px(18), Style.px(12)))
	fond_bas.corner_radius_top_left = 0
	fond_bas.corner_radius_top_right = 0
	bas.add_theme_stylebox_override("panel", Style.ombre(fond_bas))
	bas.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_colonne.add_child(bas)
	var voyants := HBoxContainer.new()
	voyants.add_theme_constant_override("separation", Style.px(3))
	voyants.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bas.add_child(voyants)
	for i in NOMBRE_VOYANTS:
		var voyant := Panel.new()
		voyant.custom_minimum_size = Vector2(0, Style.px(9))
		voyant.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		voyant.mouse_filter = Control.MOUSE_FILTER_IGNORE
		voyant.add_theme_stylebox_override("panel", _style_voyant(ETEINT))
		voyants.add_child(voyant)
		_voyants.append(voyant)


func _style_voyant(couleur: Color) -> StyleBoxFlat:
	if not _styles_voyants.has(couleur):
		_styles_voyants[couleur] = Style.fond(couleur, 1)
	return _styles_voyants[couleur]


# La jauge d'endurance (apex-endurance.js) : au-dessus du compteur de vitesse.
func _construire_endurance() -> void:
	_bloc_endurance = PanelContainer.new()
	_bloc_endurance.add_theme_stylebox_override("panel", Style.fond(Style.FOND, 4, Vector4(Style.px(14), Style.px(12), Style.px(14), Style.px(12))))
	_bloc_endurance.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_bloc_endurance.visible = false
	_bloc_endurance.custom_minimum_size = Vector2(Style.px(264), 0)
	_colonne.add_child(_bloc_endurance)
	var boite := VBoxContainer.new()
	boite.add_theme_constant_override("separation", Style.px(6))
	boite.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_bloc_endurance.add_child(boite)
	var titre := Style.etiquette(tr("ENDURANCE_TITRE").to_upper(), 12, Couleurs.ACCENT, false, 700, 2.0)
	titre.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	titre.name = "Titre"
	boite.add_child(titre)
	var essence := _jauge(boite, "ENDURANCE_ESSENCE")
	_carburant_barre = essence[0]
	_carburant_valeur = essence[1]
	var pneus := _jauge(boite, "ENDURANCE_PNEUS")
	_pneus_barre = pneus[0]
	_pneus_valeur = pneus[1]


func _jauge(parent: Control, cle: String) -> Array:
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", Style.px(8))
	ligne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	parent.add_child(ligne)
	var nom := Style.etiquette(tr(cle), 13, Couleurs.TEXTE_ATTENUE, false, 400)
	nom.custom_minimum_size = Vector2(Style.px(62), 0)
	nom.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	nom.set_meta("cle", cle)
	ligne.add_child(nom)
	var barre := ProgressBar.new()
	barre.min_value = 0.0
	barre.max_value = 1.0
	barre.step = 0.0
	barre.show_percentage = false
	barre.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	barre.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	barre.custom_minimum_size = Vector2(0, Style.px(8))
	barre.mouse_filter = Control.MOUSE_FILTER_IGNORE
	barre.add_theme_stylebox_override("background", Style.fond(Couleurs.REMPLISSAGE_SURVOL, 4))
	ligne.add_child(barre)
	var valeur := Style.etiquette("", 13, Couleurs.TEXTE, false, 500)
	valeur.custom_minimum_size = Vector2(Style.px(52), 0)
	valeur.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	ligne.add_child(valeur)
	return [barre, valeur]


func _notification(quoi: int) -> void:
	if quoi == NOTIFICATION_TRANSLATION_CHANGED and _bloc_endurance != null:
		_bloc_endurance.find_child("Titre", true, false).text = tr("ENDURANCE_TITRE").to_upper()
		for noeud in _bloc_endurance.find_children("*", "Label", true, false):
			if noeud.has_meta("cle"):
				noeud.text = tr(noeud.get_meta("cle"))


func _colorer(barre: ProgressBar, couleur: Color) -> void:
	barre.add_theme_stylebox_override("fill", Style.fond(couleur, 4))


# Met à jour le HUD. Données (Dictionary) :
#   vitesse : km/h ; rapport : 0 point mort, -1 marche arrière, 1 et plus ; voyants : 0 à 12 ; surface : « route », « sable »,
#   « herbe » ; endurance : {} si le mode est coupé, sinon endurance_etat() de la simulation ; mode : texte au-dessus du
#   chrono (vide si rien) ; contact : vrai à chaque nouveau contact avec une autre voiture ; replay : la barre de lecture
#   occupe le bas de l'écran (le compteur monte).
func afficher(d: Dictionary, delta: float) -> void:
	var replay: bool = d.get("replay", false)
	if replay != _replay or _colonne.offset_bottom == 0.0:
		_replay = replay
		_colonne.offset_bottom = -Style.px(60 if replay else 16)
		_mode.offset_bottom = -Style.px(190 if replay else 130)
	_vitesse.text = str(int(d.get("vitesse", 0)))
	var rapport: int = d.get("rapport", 0)
	_rapport.text = "R" if rapport < 0 else ("N" if rapport == 0 else str(rapport))
	var allumes: int = clampi(int(d.get("voyants", 0)), 0, NOMBRE_VOYANTS)
	for i in NOMBRE_VOYANTS:
		var couleur := ETEINT
		if i < allumes:
			couleur = VERT if i < VOYANTS_VERTS else (JAUNE if i < VOYANTS_JAUNES else ROUGE)
		_voyants[i].add_theme_stylebox_override("panel", _style_voyant(couleur))
	var surface: String = d.get("surface", "route")
	_surface.text = "" if surface == "route" else tr("SURFACE_" + surface.to_upper())
	_endurance(d.get("endurance", {}))
	_mode.text = d.get("mode", "")
	if d.get("contact", false):
		_force_flash = 1.0
	_force_flash = maxf(_force_flash - delta / DUREE_FLASH, 0.0)
	_flash.color.a = FLASH_MAX * _force_flash


func _endurance(e: Dictionary) -> void:
	_bloc_endurance.visible = e.get("active", false)
	if not _bloc_endurance.visible:
		_etat.text = ""
		return
	var carburant: float = e.get("carburant", 0.0)
	var reservoir: float = maxf(e.get("reservoir", 1.0), 0.001)
	var usure: float = e.get("usure", 0.0)
	_carburant_valeur.text = "%d L" % roundi(carburant)
	_carburant_barre.value = carburant / reservoir
	_colorer(_carburant_barre, Couleurs.MAUVAIS if carburant / reservoir < RESERVE else Couleurs.BON)
	var grip := 1.0 - usure
	_pneus_valeur.text = "%d %%" % roundi(grip * 100.0)
	_pneus_barre.value = grip
	_colorer(_pneus_barre, Couleurs.MAUVAIS if grip < 0.35 else Couleurs.BON)
	# l'état : le plus grave d'abord
	if e.get("a_sec", false):
		_etat.text = tr("ENDURANCE_A_SEC").to_upper()
		_etat.add_theme_color_override("font_color", Color("#ff6b73"))
	elif e.get("trop_vite_stands", false):
		_etat.text = tr("ENDURANCE_TROP_VITE").to_upper()
		_etat.add_theme_color_override("font_color", Color("#ff6b73"))
	elif e.get("aux_stands", false):
		_etat.text = tr("ENDURANCE_STANDS").to_upper()
		_etat.add_theme_color_override("font_color", Couleurs.ALERTE)
	else:
		_etat.text = ""
