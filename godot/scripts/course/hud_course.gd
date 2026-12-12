extends Control
# Le HUD de course (interface de test, avant l'interface V3.0) : en haut au centre, le meilleur temps, le chrono, l'écart
# en direct, et la rangée de secteurs S1, S2... (vert : plus rapide que le record, jaune : plus lent, violet : meilleur
# secteur de la session, gris : à venir). Au centre, l'écran d'arrivée avec ses boutons. Il n'affiche que ce qu'on lui
# donne : aucune logique de course ici.

signal recommencer_demande
signal revoir_demande
signal menu_demande

const Chrono := preload("res://scripts/course/chrono.gd")
const VISIBLES := 6  # secteurs montrés à la fois ; la rangée glisse avec le secteur en cours
const FOND := Color(0.04, 0.05, 0.08, 0.62)
const BLANC := Color(1, 1, 1)
const VERT := Color(0.12, 0.62, 0.25)
const JAUNE := Color(0.82, 0.68, 0.06)
const VIOLET := Color(0.56, 0.22, 0.8)
const GRIS := Color(0.22, 0.23, 0.28, 0.7)
const BLEU := Color(0.16, 0.34, 0.52, 0.85)

var _meilleur: Label
var _temps: Label
var _ecart: Label
var _titre: Label
var _rangee: HBoxContainer
var _cellules: Array[Label] = []
var _signature := ""
var _fin: PanelContainer
var _fin_titre: Label
var _fin_detail: Label
var _bouton_recommencer: Button
var _bouton_revoir: Button
var _bouton_menu: Button


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var colonne := VBoxContainer.new()
	colonne.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
	colonne.grow_horizontal = Control.GROW_DIRECTION_BOTH
	colonne.offset_top = 8.0
	colonne.add_theme_constant_override("separation", 4)
	colonne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(colonne)

	_titre = _etiquette(16, Color(0.8, 0.85, 0.95))
	_titre.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	colonne.add_child(_titre)

	var ligne := HBoxContainer.new()
	ligne.alignment = BoxContainer.ALIGNMENT_CENTER
	ligne.add_theme_constant_override("separation", 8)
	ligne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	colonne.add_child(ligne)
	_meilleur = _tuile(ligne, "Meilleur", 22, 150)
	_temps = _tuile(ligne, "", 34, 230)
	_ecart = _tuile(ligne, "Écart", 22, 130)

	_rangee = HBoxContainer.new()
	_rangee.alignment = BoxContainer.ALIGNMENT_CENTER
	_rangee.add_theme_constant_override("separation", 4)
	_rangee.mouse_filter = Control.MOUSE_FILTER_IGNORE
	colonne.add_child(_rangee)
	_construire_fin()


# Une tuile (fond sombre, petit libellé, grande valeur) ; renvoie l'étiquette de la valeur.
func _tuile(parent: Control, libelle: String, taille: int, largeur: int) -> Label:
	var panneau := PanelContainer.new()
	panneau.custom_minimum_size = Vector2(largeur, 0)
	panneau.add_theme_stylebox_override("panel", _fond(FOND))
	panneau.mouse_filter = Control.MOUSE_FILTER_IGNORE
	parent.add_child(panneau)
	var boite := VBoxContainer.new()
	boite.add_theme_constant_override("separation", -2)
	boite.mouse_filter = Control.MOUSE_FILTER_IGNORE
	panneau.add_child(boite)
	if libelle != "":
		var petit := _etiquette(13, Color(0.7, 0.75, 0.85))
		petit.text = libelle
		petit.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		boite.add_child(petit)
	var valeur := _etiquette(taille, BLANC)
	valeur.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	boite.add_child(valeur)
	return valeur


func _etiquette(taille: int, couleur: Color) -> Label:
	var e := Label.new()
	e.add_theme_font_size_override("font_size", taille)
	e.add_theme_color_override("font_color", couleur)
	e.add_theme_constant_override("outline_size", 4)
	e.add_theme_color_override("font_outline_color", Color(0, 0, 0))
	e.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return e


func _fond(couleur: Color, bordure := Color(0, 0, 0, 0)) -> StyleBoxFlat:
	var s := StyleBoxFlat.new()
	s.bg_color = couleur
	s.set_corner_radius_all(6)
	s.content_margin_left = 10.0
	s.content_margin_right = 10.0
	s.content_margin_top = 3.0
	s.content_margin_bottom = 4.0
	if bordure.a > 0.0:
		s.set_border_width_all(2)
		s.border_color = bordure
	return s


func _construire_fin() -> void:
	_fin = PanelContainer.new()
	_fin.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	_fin.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_fin.grow_vertical = Control.GROW_DIRECTION_BOTH
	var fond := _fond(Color(0.05, 0.06, 0.1, 0.88), Color(0.4, 0.5, 0.7))
	fond.content_margin_left = 28.0
	fond.content_margin_right = 28.0
	fond.content_margin_top = 18.0
	fond.content_margin_bottom = 20.0
	_fin.add_theme_stylebox_override("panel", fond)
	_fin.visible = false
	add_child(_fin)
	var boite := VBoxContainer.new()
	boite.add_theme_constant_override("separation", 10)
	_fin.add_child(boite)
	_fin_titre = _etiquette(38, BLANC)
	_fin_titre.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	boite.add_child(_fin_titre)
	_fin_detail = _etiquette(22, BLANC)
	_fin_detail.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	boite.add_child(_fin_detail)
	var boutons := HBoxContainer.new()
	boutons.alignment = BoxContainer.ALIGNMENT_CENTER
	boutons.add_theme_constant_override("separation", 12)
	boite.add_child(boutons)
	_bouton_recommencer = _bouton(boutons, "Recommencer", recommencer_demande)
	_bouton_revoir = _bouton(boutons, "Revoir le replay", revoir_demande)
	_bouton_menu = _bouton(boutons, "Menu", menu_demande)


func _bouton(parent: Control, texte: String, signal_: Signal) -> Button:
	var b := Button.new()
	b.text = texte
	b.custom_minimum_size = Vector2(190, 42)
	b.pressed.connect(func() -> void: signal_.emit())
	parent.add_child(b)
	return b


# L'écran d'arrivée (ou de fin de replay) : titre, détail (couleur), et les boutons utiles.
func montrer_fin(titre: String, detail: String, couleur: Color, avec_revoir: bool, texte_recommencer := "Recommencer") -> void:
	_fin_titre.text = titre
	_fin_detail.text = detail
	_fin_detail.add_theme_color_override("font_color", couleur)
	_bouton_recommencer.text = texte_recommencer
	_bouton_revoir.visible = avec_revoir
	_fin.visible = true
	_bouton_recommencer.grab_focus()


func cacher_fin() -> void:
	_fin.visible = false


func fin_visible() -> bool:
	return _fin.visible


# Met à jour le HUD. Données (Dictionary) :
#   titre : texte au-dessus ; temps : pas affiché ; record : pas d'arrivée du record (-1 si aucun) ;
#   ecart : texte de l'écart en direct ("" si aucun), ecart_signe : -1 plus rapide, 1 plus lent ;
#   total : nombre de points de passage ; passages : temps cumulés des points franchis ; arrivee : pas d'arrivée (-1) ;
#   ref_passages, ref_arrivee : le record, pour comparer chaque secteur ; course : vrai en course (le violet n'existe
#   qu'en course) ; cle : clé de piste (meilleurs secteurs de la session).
func afficher(donnees: Dictionary) -> void:
	_titre.text = donnees["titre"]
	_meilleur.text = Chrono.formater(donnees["record"]) if donnees["record"] >= 0 else "-"
	_temps.text = Chrono.formater(donnees["temps"])
	_ecart.text = donnees["ecart"] if donnees["ecart"] != "" else "-"
	var signe: int = donnees["ecart_signe"]
	_ecart.add_theme_color_override("font_color", VERT.lightened(0.35) if signe < 0 else (JAUNE.lightened(0.2) if signe > 0 else BLANC))
	_secteurs(donnees)


func _secteurs(donnees: Dictionary) -> void:
	var total: int = int(donnees["total"]) + 1  # un secteur par point de passage + le dernier jusqu'à l'arrivée
	var cumul := Chrono.cumuls(donnees["passages"], donnees["arrivee"])
	var ref := Chrono.cumuls(donnees["ref_passages"], donnees["ref_arrivee"]) if donnees["ref_arrivee"] >= 0 else PackedInt32Array()
	var signature := "%d|%s|%s|%s" % [total, cumul, ref, donnees["course"]]
	if signature == _signature:
		return
	_signature = signature
	if _cellules.size() != total:
		for c in _cellules:
			c.queue_free()
		_cellules.clear()
		for i in total:
			var c := Label.new()
			c.custom_minimum_size = Vector2(104, 26)
			c.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
			c.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
			c.add_theme_font_size_override("font_size", 15)
			c.add_theme_constant_override("outline_size", 3)
			c.add_theme_color_override("font_outline_color", Color(0, 0, 0))
			c.mouse_filter = Control.MOUSE_FILTER_IGNORE
			_rangee.add_child(c)
			_cellules.append(c)
	var fini: bool = donnees["arrivee"] >= 0
	var en_cours := cumul.size() if not fini else -1
	for i in total:
		var c := _cellules[i]
		var texte := "S%d" % (i + 1)
		var fond := GRIS
		var bordure := Color(0, 0, 0, 0)
		if i < cumul.size():
			var d := Chrono.duree(cumul, i)
			if i < ref.size():
				var diff := d - Chrono.duree(ref, i)
				var meilleur := Chrono.meilleur_secteur(donnees["cle"], i)
				if donnees["course"] and diff <= 0 and meilleur >= 0 and d <= meilleur:
					fond = VIOLET
				else:
					fond = VERT if diff <= 0 else JAUNE
				texte += " " + Chrono.ecart(diff)
			else:
				fond = BLEU
				texte += " " + Chrono.formater(d).trim_prefix("0:")
		elif i == en_cours:
			bordure = Color(1, 1, 1, 0.9)
		c.text = texte
		c.add_theme_stylebox_override("normal", _fond(fond, bordure))
		c.add_theme_color_override("font_color", Color(0.05, 0.05, 0.05) if fond == JAUNE else BLANC)
		c.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0) if fond == JAUNE else Color(0, 0, 0))
	# beaucoup de secteurs : la rangée glisse pour garder le secteur en cours dans la fenêtre
	var au := total - 1 if en_cours < 0 else en_cours
	var premier := 0
	if total > VISIBLES:
		@warning_ignore("integer_division")
		premier = clampi(au - VISIBLES / 2, 0, total - VISIBLES)
	for i in total:
		_cellules[i].visible = total <= VISIBLES or (i >= premier and i < premier + VISIBLES)
