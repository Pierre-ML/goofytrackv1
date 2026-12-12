extends Control
# Le HUD de conduite (interface de test, avant l'interface V3.0) : ce que le joueur voit de la voiture.
#   - en bas à droite : le rapport engagé (N, R, 1 à 7) dans sa case, et le compte-tours de 12 voyants (7 verts,
#     3 jaunes, 2 rouges près du point de passage, comme game/mod/apex-gearbox.js) ;
#   - la surface sous la voiture (« Sable », « Herbe ») quand ce n'est pas la route ;
#   - en haut à droite, en mode Endurance : carburant (litres / réservoir) et usure des pneus (jauges de
#     game/mod/apex-endurance.js), et au centre l'état : « À sec », « Stands », « Trop vite dans les stands » ;
#   - en bas au centre : le mode (Endurance, fantôme solide) et son avertissement ;
#   - un flash rouge discret à chaque contact avec une autre voiture.
# Il n'affiche que ce qu'on lui donne (afficher) : aucune logique de jeu ici.

const NOMBRE_VOYANTS := 12
const VOYANTS_VERTS := 7   # 0 à 6 verts, 7 à 9 jaunes, 10 et 11 rouges
const VOYANTS_JAUNES := 10
const VERT := Color(0.2, 0.85, 0.35)
const JAUNE := Color(0.95, 0.8, 0.15)
const ROUGE := Color(0.95, 0.25, 0.22)
const ETEINT := Color(0.12, 0.13, 0.16, 0.85)
const FOND := Color(0.04, 0.05, 0.08, 0.62)
const DUREE_FLASH := 0.35  # secondes
const FLASH_MAX := 0.22  # opacité du flash au contact
const RESERVE := 0.2  # fraction du réservoir sous laquelle la jauge passe à l'orange

var _voyants: Array[Panel] = []
var _rapport: Label
var _surface: Label
var _bloc_endurance: PanelContainer
var _carburant_texte: Label
var _carburant_barre: ProgressBar
var _pneus_texte: Label
var _pneus_barre: ProgressBar
var _etat: Label
var _mode: Label
var _flash: ColorRect
var _force_flash := 0.0
var _styles_voyants := {}


func _ready() -> void:
	name = "HudConduite"
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_flash = ColorRect.new()
	_flash.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_flash.color = Color(1, 0.15, 0.1, 0.0)
	_flash.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_flash)
	_construire_rapport()
	_construire_endurance()
	_etat = _etiquette(34, Color(1, 0.4, 0.3))
	_etat.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
	_etat.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_etat.offset_top = 176.0
	_etat.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	add_child(_etat)
	_mode = _etiquette(18, Color(1, 0.85, 0.4))
	_mode.set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM)
	_mode.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_mode.grow_vertical = Control.GROW_DIRECTION_BEGIN
	_mode.offset_bottom = -12.0
	_mode.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	add_child(_mode)


func _etiquette(taille: int, couleur: Color) -> Label:
	var e := Label.new()
	e.add_theme_font_size_override("font_size", taille)
	e.add_theme_color_override("font_color", couleur)
	e.add_theme_constant_override("outline_size", 5)
	e.add_theme_color_override("font_outline_color", Color(0, 0, 0))
	e.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return e


func _fond(couleur: Color, rayon := 6) -> StyleBoxFlat:
	var s := StyleBoxFlat.new()
	s.bg_color = couleur
	s.set_corner_radius_all(rayon)
	s.content_margin_left = 10.0
	s.content_margin_right = 10.0
	s.content_margin_top = 4.0
	s.content_margin_bottom = 5.0
	return s


# Le rapport dans sa case, les 12 voyants dessous, la surface au-dessus.
func _construire_rapport() -> void:
	var colonne := VBoxContainer.new()
	colonne.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_RIGHT)
	colonne.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	colonne.grow_vertical = Control.GROW_DIRECTION_BEGIN
	colonne.offset_right = -16.0
	colonne.offset_bottom = -16.0
	colonne.add_theme_constant_override("separation", 6)
	colonne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(colonne)
	_surface = _etiquette(24, Color(0.96, 0.8, 0.4))
	_surface.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	colonne.add_child(_surface)
	var case := PanelContainer.new()
	case.add_theme_stylebox_override("panel", _fond(FOND, 8))
	case.size_flags_horizontal = Control.SIZE_SHRINK_END
	case.custom_minimum_size = Vector2(84, 0)
	case.mouse_filter = Control.MOUSE_FILTER_IGNORE
	colonne.add_child(case)
	_rapport = _etiquette(64, Color(1, 1, 1))
	_rapport.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	case.add_child(_rapport)
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", 3)
	ligne.alignment = BoxContainer.ALIGNMENT_END
	ligne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	colonne.add_child(ligne)
	for i in NOMBRE_VOYANTS:
		var voyant := Panel.new()
		voyant.custom_minimum_size = Vector2(18, 12)
		voyant.mouse_filter = Control.MOUSE_FILTER_IGNORE
		voyant.add_theme_stylebox_override("panel", _style_voyant(ETEINT))
		ligne.add_child(voyant)
		_voyants.append(voyant)


func _style_voyant(couleur: Color) -> StyleBoxFlat:
	if not _styles_voyants.has(couleur):
		var s := StyleBoxFlat.new()
		s.bg_color = couleur
		s.set_corner_radius_all(3)
		_styles_voyants[couleur] = s
	return _styles_voyants[couleur]


func _construire_endurance() -> void:
	_bloc_endurance = PanelContainer.new()
	_bloc_endurance.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT)
	_bloc_endurance.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	_bloc_endurance.offset_top = 12.0
	_bloc_endurance.offset_right = -16.0
	_bloc_endurance.custom_minimum_size = Vector2(250, 0)
	_bloc_endurance.add_theme_stylebox_override("panel", _fond(FOND, 8))
	_bloc_endurance.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_bloc_endurance.visible = false
	add_child(_bloc_endurance)
	var boite := VBoxContainer.new()
	boite.add_theme_constant_override("separation", 2)
	boite.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_bloc_endurance.add_child(boite)
	var titre := _etiquette(14, Color(0.7, 0.75, 0.85))
	titre.text = "ENDURANCE"
	boite.add_child(titre)
	_carburant_texte = _etiquette(18, Color(1, 1, 1))
	boite.add_child(_carburant_texte)
	_carburant_barre = _barre()
	boite.add_child(_carburant_barre)
	_pneus_texte = _etiquette(18, Color(1, 1, 1))
	boite.add_child(_pneus_texte)
	_pneus_barre = _barre()
	boite.add_child(_pneus_barre)


func _barre() -> ProgressBar:
	var b := ProgressBar.new()
	b.min_value = 0.0
	b.max_value = 1.0
	b.step = 0.0
	b.show_percentage = false
	b.custom_minimum_size = Vector2(0, 10)
	b.mouse_filter = Control.MOUSE_FILTER_IGNORE
	b.add_theme_stylebox_override("background", _fond(ETEINT, 3))
	return b


func _colorer(barre: ProgressBar, couleur: Color) -> void:
	barre.add_theme_stylebox_override("fill", _fond(couleur, 3))


# Met à jour le HUD. Données (Dictionary) :
#   rapport : 0 point mort, -1 marche arrière, 1 et plus ; voyants : 0 à 12 ; surface : « route », « sable », « herbe » ;
#   endurance : {} si le mode est coupé, sinon endurance_etat() de la simulation ;
#   mode : texte du bas (vide si rien) ; contact : vrai à chaque nouveau contact avec une autre voiture.
func afficher(d: Dictionary, delta: float) -> void:
	var rapport: int = d.get("rapport", 0)
	_rapport.text = "R" if rapport < 0 else ("N" if rapport == 0 else str(rapport))
	var allumes: int = clampi(int(d.get("voyants", 0)), 0, NOMBRE_VOYANTS)
	for i in NOMBRE_VOYANTS:
		var couleur := ETEINT
		if i < allumes:
			couleur = VERT if i < VOYANTS_VERTS else (JAUNE if i < VOYANTS_JAUNES else ROUGE)
		_voyants[i].add_theme_stylebox_override("panel", _style_voyant(couleur))
	var surface: String = d.get("surface", "route")
	_surface.text = "" if surface == "route" else surface.capitalize()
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
	_carburant_texte.text = "Carburant  %s / %s L" % [_nombre(carburant), _nombre(reservoir)]
	_carburant_barre.value = carburant / reservoir
	_colorer(_carburant_barre, ROUGE if carburant / reservoir < RESERVE else VERT)
	_pneus_texte.text = "Pneus  usure %d %%" % roundi(usure * 100.0)
	_pneus_barre.value = usure
	_colorer(_pneus_barre, ROUGE if usure > 0.75 else (JAUNE if usure > 0.5 else VERT))
	# l'état : le plus grave d'abord
	if e.get("a_sec", false):
		_etat.text = "À sec"
		_etat.add_theme_color_override("font_color", Color(1, 0.35, 0.3))
	elif e.get("trop_vite_stands", false):
		_etat.text = "Trop vite dans les stands"
		_etat.add_theme_color_override("font_color", Color(1, 0.35, 0.3))
	elif e.get("aux_stands", false):
		_etat.text = "Stands"
		_etat.add_theme_color_override("font_color", Color(0.5, 0.85, 1.0))
	else:
		_etat.text = ""


# Un nombre avec une décimale et la virgule française.
func _nombre(valeur: float) -> String:
	return ("%.1f" % valeur).replace(".", ",")
