extends Control
# L'habillage du replay / spectateur V3.0 (docs/interface/08-replay-spectateur.png, apex-spectate.js, apex-theme.css
# sections 31 à 37) : en haut à gauche la barre d'outils (Retour, Statistiques, Paramètres), en haut au centre le bandeau
# « Replay / Tu regardes ... », en bas à gauche le choix de la caméra, et en bas la barre de lecture (reculer, avancer,
# lecture / pause, ligne de temps rouge avec un filet blanc par chapitre, vitesses). Il n'affiche que ce qu'on lui donne
# (`afficher`) ; les signaux disent ce que le joueur demande, circuit.gd agit.

signal retour_demande
signal statistiques_demande
signal parametres_demande
signal lecture_demandee
signal vitesse_demandee(vitesse: float)
signal saut_demande(pas: int)  # un temps visé, en pas de 1 ms
signal camera_demandee(vue: int)

const Style := preload("res://ecrans/course/style.gd")
const CHEMIN_PARAMETRES := "res://ecrans/parametres/parametres.tscn"
const VITESSES := [0.5, 1.0, 2.0]
const SAUT := 5000  # reculer / avancer : 5 s
const VUES := ["CAMERA_POURSUITE", "CAMERA_LARGE", "CAMERA_EMBARQUEE", "CAMERA_TV"]

var _ligne: Control
var _lecture: BoutonGoofy
var _vitesses: Array[BoutonGoofy] = []
var _vues: Array[BoutonGoofy] = []
var _nom: Label
var _temps: Label
var _lu: Label
var _titre_camera: Label
var _courant := 0
var _duree := 1
var _bouton_parametres: BoutonGoofy
var _verrou := false


# La ligne de temps : fond sombre, remplissage rouge, filets blancs aux chapitres ; un clic saute à cet instant.
class LigneTemps extends Control:
	signal saut(fraction: float)
	var fraction := 0.0
	var chapitres: Array[float] = []

	func _init() -> void:
		mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		custom_minimum_size = Vector2(0, 26)

	func _draw() -> void:
		draw_rect(Rect2(Vector2.ZERO, size), Color(0, 0, 0, 0.55))
		draw_rect(Rect2(0, 0, size.x * fraction, size.y), Color(0.78, 0.06, 0.08, 0.85))
		for c in chapitres:
			draw_rect(Rect2(roundf(size.x * c) - 1.0, 0, 3, size.y), Color("#f3f5f8"))

	func _gui_input(evenement: InputEvent) -> void:
		var cliquer: bool = evenement is InputEventMouseButton and evenement.pressed and evenement.button_index == MOUSE_BUTTON_LEFT
		var glisser: bool = evenement is InputEventMouseMotion and (evenement.button_mask & MOUSE_BUTTON_MASK_LEFT) != 0
		if cliquer or glisser:
			saut.emit(clampf(evenement.position.x / maxf(size.x, 1.0), 0.0, 1.0))


func _ready() -> void:
	name = "BarreReplay"
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_barre_outils()
	_bandeau()
	_cameras()
	_barre_lecture()
	visible = false


func _notification(quoi: int) -> void:
	if quoi == NOTIFICATION_TRANSLATION_CHANGED and _titre_camera != null:
		_titre_camera.text = tr("CAMERA_TITRE").to_upper()


func _bouton(parent: Control, cle: String, icone: String, variante := BoutonGoofy.Variante.TEXTE) -> BoutonGoofy:
	var b := BoutonGoofy.new()
	b.variante = variante
	b.cle = cle
	b.icone_nom = icone
	b.add_theme_font_size_override("font_size", Style.px(17))
	b.custom_minimum_size = Vector2(0, Style.px(38))
	parent.add_child(b)
	return b


func _barre_outils() -> void:
	var barre := PanelContainer.new()
	barre.add_theme_stylebox_override("panel", Style.fond(Style.FOND_BARRE, 4, Vector4(Style.px(4), Style.px(4), Style.px(4), Style.px(4))))
	barre.position = Vector2(Style.px(16), Style.px(16))
	add_child(barre)
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", Style.px(4))
	barre.add_child(ligne)
	_bouton(ligne, "REPLAY_RETOUR", "back").pressed.connect(func() -> void: retour_demande.emit())
	_bouton(ligne, "REPLAY_STATISTIQUES", "").pressed.connect(func() -> void: statistiques_demande.emit())
	_bouton_parametres = _bouton(ligne, "REPLAY_PARAMETRES", "gear")
	_bouton_parametres.pressed.connect(func() -> void: parametres_demande.emit())
	_bouton_parametres.disabled = not ResourceLoader.exists(CHEMIN_PARAMETRES)


func _bandeau() -> void:
	var rangee := HBoxContainer.new()
	rangee.add_theme_constant_override("separation", 0)
	rangee.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
	rangee.grow_horizontal = Control.GROW_DIRECTION_BOTH
	rangee.offset_top = Style.px(16)
	rangee.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(rangee)
	var badge := PanelContainer.new()
	badge.add_theme_stylebox_override("panel", Style.fond(Couleurs.TEXTE, 0, Vector4(Style.px(20), Style.px(14), Style.px(20), Style.px(14))))
	rangee.add_child(badge)
	var dans_badge := HBoxContainer.new()
	dans_badge.add_theme_constant_override("separation", Style.px(10))
	badge.add_child(dans_badge)
	var oeil := TextureRect.new()
	oeil.texture = load("res://ui/icones/eye.svg")
	oeil.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	oeil.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	oeil.custom_minimum_size = Vector2(Style.px(20), Style.px(20))
	oeil.modulate = Color("#0a0c11")
	dans_badge.add_child(oeil)
	var spectateur := Style.etiquette(tr("REPLAY_BADGE").to_upper(), 20, Color("#0a0c11"), true, 700, 1.0)
	spectateur.name = "Badge"
	dans_badge.add_child(spectateur)
	var qui := PanelContainer.new()
	qui.add_theme_stylebox_override("panel", Style.fond(Color(0.039, 0.047, 0.067, 0.88), 0, Vector4(Style.px(22), Style.px(10), Style.px(22), Style.px(10))))
	rangee.add_child(qui)
	var contenu := HBoxContainer.new()
	contenu.add_theme_constant_override("separation", Style.px(14))
	qui.add_child(contenu)
	_lu = Style.etiquette(tr("REPLAY_TU_REGARDES"), 16, Couleurs.TEXTE_ATTENUE, false, 500)
	_lu.name = "Lu"
	contenu.add_child(_lu)
	var barre_nom := ColorRect.new()
	barre_nom.color = Color("#4a90ff")
	barre_nom.custom_minimum_size = Vector2(Style.px(4), 0)
	contenu.add_child(barre_nom)
	_nom = Style.etiquette("", 30, Couleurs.TEXTE, true, 700, 1.0)
	contenu.add_child(_nom)
	_temps = Style.etiquette("", 20, Couleurs.TEXTE_ATTENUE, true, 700, 1.0)
	contenu.add_child(_temps)


func _cameras() -> void:
	var colonne := VBoxContainer.new()
	colonne.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_LEFT)
	colonne.grow_vertical = Control.GROW_DIRECTION_BEGIN
	colonne.offset_left = Style.px(24)
	colonne.offset_bottom = -Style.px(60)
	colonne.add_theme_constant_override("separation", Style.px(10))
	colonne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(colonne)
	var touches := PanelContainer.new()
	touches.add_theme_stylebox_override("panel", Style.ombre(Style.fond(Style.FOND, 4, Vector4(Style.px(16), Style.px(10), Style.px(16), Style.px(10)))))
	touches.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	touches.mouse_filter = Control.MOUSE_FILTER_IGNORE
	colonne.add_child(touches)
	var ligne_touches := HBoxContainer.new()
	ligne_touches.add_theme_constant_override("separation", Style.px(6))
	touches.add_child(ligne_touches)
	ligne_touches.add_child(_touche("C"))
	var vue := Style.etiquette(tr("CAMERA_VUE"), 14, Couleurs.TEXTE, false, 500)
	vue.name = "Vue"
	ligne_touches.add_child(vue)
	ligne_touches.add_child(_touche("P"))
	var pause := Style.etiquette(tr("REPLAY_PAUSE_TOUCHE"), 14, Couleurs.TEXTE, false, 500)
	pause.name = "PauseTouche"
	ligne_touches.add_child(pause)
	_titre_camera = Style.etiquette(tr("CAMERA_TITRE").to_upper(), 14, Couleurs.TEXTE, true, 700, 3.0)
	_titre_camera.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	colonne.add_child(_titre_camera)
	var segment := PanelContainer.new()
	segment.add_theme_stylebox_override("panel", Style.fond(Style.FOND_BARRE, 4, Vector4(Style.px(4), Style.px(4), Style.px(4), Style.px(4))))
	segment.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	colonne.add_child(segment)
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", Style.px(4))
	segment.add_child(ligne)
	for i in VUES.size():
		var b := _bouton(ligne, VUES[i], "", BoutonGoofy.Variante.SEGMENT)
		b.majuscules = false
		b.toggle_mode = true
		b.pressed.connect(func() -> void: camera_demandee.emit(i))
		_vues.append(b)


func _touche(lettre: String) -> Label:
	var t := Style.etiquette(lettre, 13, Couleurs.TEXTE, true, 700, 1.0)
	t.custom_minimum_size = Vector2(Style.px(20), 0)
	var s := Style.fond(Color(0, 0, 0, 0), 2, Vector4(Style.px(7), Style.px(3), Style.px(7), Style.px(3)))
	s.set_border_width_all(1)
	s.border_color = Couleurs.TEXTE_ATTENUE
	t.add_theme_stylebox_override("normal", s)
	return t


func _barre_lecture() -> void:
	var fond := PanelContainer.new()
	fond.add_theme_stylebox_override("panel", Style.fond(Color(0.039, 0.047, 0.067, 0.95), 0, Vector4(Style.px(4), Style.px(3), Style.px(8), Style.px(3))))
	fond.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE)
	fond.grow_vertical = Control.GROW_DIRECTION_BEGIN
	add_child(fond)
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", Style.px(6))
	fond.add_child(ligne)
	var recul := _bouton(ligne, "", "")
	recul.text = "−5 s"
	recul.pressed.connect(func() -> void: saut_demande.emit(maxi(_courant - SAUT, 0)))
	var avance := _bouton(ligne, "", "")
	avance.text = "+5 s"
	avance.pressed.connect(func() -> void: saut_demande.emit(mini(_courant + SAUT, _duree)))
	_lecture = _bouton(ligne, "", "")
	_lecture.text = "II"
	_lecture.pressed.connect(func() -> void: lecture_demandee.emit())
	var cadre := PanelContainer.new()
	cadre.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cadre.add_theme_stylebox_override("panel", Style.fond(Color(0, 0, 0, 0), 4))
	cadre.clip_contents = true
	ligne.add_child(cadre)
	_ligne = LigneTemps.new()
	_ligne.custom_minimum_size = Vector2(0, Style.px(26))
	_ligne.saut.connect(func(f: float) -> void: saut_demande.emit(roundi(f * _duree)))
	cadre.add_child(_ligne)
	for v in VITESSES:
		var b := _bouton(ligne, "", "", BoutonGoofy.Variante.SEGMENT)
		b.text = "×" + str(v).replace(".", ",")
		b.toggle_mode = true
		b.pressed.connect(func() -> void: vitesse_demandee.emit(v))
		_vitesses.append(b)


# Met à jour la barre. Données : temps (pas courant), duree (pas d'arrivée), chapitres (pas du début de chaque secteur
# après le premier), en_pause, vitesse, vue (index de caméra), nom (texte du bandeau), temps_total (texte).
func afficher(d: Dictionary) -> void:
	_courant = d["temps"]
	_duree = maxi(d["duree"], 1)
	(_ligne as LigneTemps).fraction = clampf(float(_courant) / _duree, 0.0, 1.0)
	var chapitres: Array[float] = []
	for pas in d["chapitres"]:
		chapitres.append(float(pas) / _duree)
	(_ligne as LigneTemps).chapitres = chapitres
	_ligne.queue_redraw()
	if d["en_pause"]:
		_lecture.text = ""
		_lecture.icon = load("res://ui/icones/play.svg")
	else:
		_lecture.icon = null
		_lecture.text = "II"
	_nom.text = String(d["nom"]).to_upper()
	_temps.text = d["temps_total"]
	for i in _vitesses.size():
		_vitesses[i].set_pressed_no_signal(is_equal_approx(VITESSES[i], d["vitesse"]))
	for i in _vues.size():
		_vues[i].set_pressed_no_signal(i == d["vue"])


func ouvrir() -> void:
	visible = true


func fermer() -> void:
	visible = false
