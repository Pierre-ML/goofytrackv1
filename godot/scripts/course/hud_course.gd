extends Control
# Le HUD de course V3.0 (game/mod/apex-timer.js et apex-theme.css, sections 33 et 35). Il n'affiche que ce qu'on lui
# donne (`afficher`) : aucune logique de course ici.
#
#   en bas au centre : le chrono télé = tuile « Meilleur » | bloc central (titre, temps, rangée de secteurs) | tuile « Écart » ;
#   en bas à gauche : le compteur de points de passage (filet rouge) ; en haut : l'indice du premier point de passage.
# Secteurs : vert plus rapide que le record, violet meilleur de la session, jaune plus lent, gris à venir, filet blanc
# pour le secteur en cours. Au-delà de 6 secteurs, la rangée glisse pour garder le secteur en cours visible. En replay,
# les secteurs sont des chapitres cliquables (signal `secteur_clique`) et le bloc monte de 58 px (la barre de lecture).

signal secteur_clique(index: int)

const Style := preload("res://ecrans/course/style.gd")
const Chrono := preload("res://scripts/course/chrono.gd")
const VISIBLES := 6  # secteurs montrés à la fois
const LARGEUR_BLOC := 360.0
const ECART_CELLULES := 4.0

var _bas: HBoxContainer
var _meilleur: Label
var _temps: Label
var _titre: Label
var _tuile_ecart: PanelContainer
var _etiquette_ecart: Label
var _ecart: Label
var _etiquette_meilleur: Label
var _fenetre: Control  # découpe la rangée de secteurs
var _rangee: Control
var _cellules: Array[Label] = []
var _signature := ""
var _decalage := -1
var _tween: Tween
var _compteur: PanelContainer
var _points: Label
var _indice: PanelContainer
var _indice_titre: Label
var _indice_texte: Label
var _en_replay := false


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_construire_chrono()
	_construire_compteur()
	_construire_indice()


func _notification(quoi: int) -> void:
	if quoi == NOTIFICATION_TRANSLATION_CHANGED and _meilleur != null:
		_etiquette_meilleur.text = tr("CHRONO_MEILLEUR").to_upper()
		_etiquette_ecart.text = tr("CHRONO_ECART").to_upper()
		_indice_titre.text = tr("COURSE_INDICE_TITRE")
		_indice_texte.text = tr("COURSE_INDICE_TEXTE")
		_signature = ""


func _tuile(libelle: String) -> Array:
	var panneau := PanelContainer.new()
	panneau.custom_minimum_size = Vector2(Style.px(170), Style.px(74))
	panneau.add_theme_stylebox_override("panel", Style.ombre(Style.fond(Style.FOND)))
	panneau.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var colonne := VBoxContainer.new()
	colonne.alignment = BoxContainer.ALIGNMENT_CENTER
	colonne.add_theme_constant_override("separation", Style.px(6))
	colonne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	panneau.add_child(colonne)
	var etiquette := Style.etiquette(libelle.to_upper(), 14, Couleurs.TEXTE_ATTENUE, true, 600, 2.0)
	colonne.add_child(etiquette)
	var valeur := Style.etiquette("—", 28)
	colonne.add_child(valeur)
	return [panneau, etiquette, valeur]


func _construire_chrono() -> void:
	_bas = HBoxContainer.new()
	_bas.alignment = BoxContainer.ALIGNMENT_CENTER
	_bas.add_theme_constant_override("separation", Style.px(12))
	_bas.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_bas.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE)
	_bas.grow_vertical = Control.GROW_DIRECTION_BEGIN
	add_child(_bas)
	var gauche := _tuile(tr("CHRONO_MEILLEUR"))
	_bas.add_child(gauche[0])
	_etiquette_meilleur = gauche[1]
	_meilleur = gauche[2]
	_etiquette_meilleur.text = tr("CHRONO_MEILLEUR").to_upper()
	# le bloc central
	var bloc := PanelContainer.new()
	bloc.custom_minimum_size = Vector2(Style.px(LARGEUR_BLOC), 0)
	bloc.size_flags_vertical = Control.SIZE_SHRINK_END
	bloc.add_theme_stylebox_override("panel", Style.ombre(Style.fond(Style.FOND_FORT, 4, Vector4(0, Style.px(12), 0, Style.px(4))), 14))
	bloc.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_bas.add_child(bloc)
	var colonne := VBoxContainer.new()
	colonne.add_theme_constant_override("separation", 0)
	colonne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bloc.add_child(colonne)
	_titre = Style.etiquette("", 15, Couleurs.TEXTE_ATTENUE, true, 600, 2.0)
	_titre.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	colonne.add_child(_titre)
	_temps = Style.etiquette("0:00.000", 64)
	colonne.add_child(_temps)
	_fenetre = Control.new()
	_fenetre.clip_contents = true
	_fenetre.custom_minimum_size = Vector2(0, Style.px(34))
	_fenetre.mouse_filter = Control.MOUSE_FILTER_IGNORE
	colonne.add_child(_fenetre)
	_rangee = Control.new()
	_rangee.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_fenetre.add_child(_rangee)
	# la tuile de droite : devient verte (devant) ou rouge (derrière)
	var droite := _tuile(tr("CHRONO_ECART"))
	_tuile_ecart = droite[0]
	_etiquette_ecart = droite[1]
	_ecart = droite[2]
	_etiquette_ecart.text = tr("CHRONO_ECART").to_upper()
	_bas.add_child(_tuile_ecart)
	for tuile in [gauche[0], droite[0]]:
		tuile.size_flags_vertical = Control.SIZE_SHRINK_END


func _construire_compteur() -> void:
	_compteur = PanelContainer.new()
	var s := Style.ombre(Style.fond(Style.FOND, 4, Vector4(Style.px(20), Style.px(8), Style.px(20), Style.px(10))))
	s.border_width_top = Style.px(4)
	s.border_color = Couleurs.ACCENT
	_compteur.add_theme_stylebox_override("panel", s)
	_compteur.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_compteur.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_LEFT)
	_compteur.grow_vertical = Control.GROW_DIRECTION_BEGIN
	_compteur.offset_left = Style.px(16)
	_compteur.offset_bottom = -Style.px(16)
	add_child(_compteur)
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", Style.px(12))
	ligne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_compteur.add_child(ligne)
	var drapeau := TextureRect.new()
	drapeau.texture = load("res://ui/icones/flag.svg")
	drapeau.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	drapeau.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	drapeau.custom_minimum_size = Vector2(Style.px(20), Style.px(20))
	drapeau.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	drapeau.mouse_filter = Control.MOUSE_FILTER_IGNORE
	ligne.add_child(drapeau)
	_points = Style.etiquette("0/0", 46)
	ligne.add_child(_points)


func _construire_indice() -> void:
	_indice = PanelContainer.new()
	_indice.add_theme_stylebox_override("panel", Style.fond(Style.FOND_FORT, 2, Vector4(Style.px(22), Style.px(12), Style.px(22), Style.px(12))))
	_indice.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_indice.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
	_indice.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_indice.offset_top = Style.px(150)
	_indice.custom_minimum_size = Vector2(Style.px(950), 0)
	_indice.visible = false
	add_child(_indice)
	var colonne := VBoxContainer.new()
	colonne.add_theme_constant_override("separation", Style.px(6))
	colonne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_indice.add_child(colonne)
	_indice_titre = Style.etiquette(tr("COURSE_INDICE_TITRE"), 20)
	colonne.add_child(_indice_titre)
	_indice_texte = Style.etiquette(tr("COURSE_INDICE_TEXTE"), 14, Couleurs.TEXTE_ATTENUE, false, 500)
	colonne.add_child(_indice_texte)


# Met à jour le HUD. Données (Dictionary) :
#   titre : texte du bloc (« Chrono · en cours ») ; temps : pas affiché ; record : pas d'arrivée du record (-1 si aucun) ;
#   ecart : texte de l'écart en direct ("" si aucun), ecart_signe : -1 devant, 1 derrière ;
#   total : nombre de points de passage ; points : points franchis ; passages : temps cumulés des points franchis ;
#   arrivee : pas d'arrivée (-1) ; ref_passages, ref_arrivee : le record ; course : vrai en course (le violet n'existe
#   qu'en course) ; cle : clé de piste ; replay : vrai en replay (chapitres cliquables, bloc remonté) ;
#   indice : vrai tant que l'indice du premier point doit se voir.
func afficher(d: Dictionary) -> void:
	_titre.text = String(d["titre"]).to_upper()
	_meilleur.text = Style.temps(d["record"]) if d["record"] >= 0 else "—"
	_temps.text = Style.temps(d["temps"])
	var ecart: String = d["ecart"]
	_ecart.text = ecart.replace("-", "−") if ecart != "" else "—"
	var signe: int = d["ecart_signe"]
	var fond := Style.FOND
	var texte := Color("#f3f5f8")
	if signe < 0:
		fond = Style.VERT
		texte = Color("#0a0c11")
	elif signe > 0:
		fond = Style.ROUGE
		texte = Color.WHITE
	_tuile_ecart.add_theme_stylebox_override("panel", Style.ombre(Style.fond(fond)))
	_ecart.add_theme_color_override("font_color", texte)
	_etiquette_ecart.add_theme_color_override("font_color", texte if signe != 0 else Couleurs.TEXTE_ATTENUE)
	var replay: bool = d.get("replay", false)
	if replay != _en_replay:
		_en_replay = replay
		_bas.offset_bottom = -Style.px(58 if replay else 20)
		_signature = ""
	if _bas.offset_bottom == 0.0:
		_bas.offset_bottom = -Style.px(20)
	_compteur.visible = not replay
	_points.text = "%d/%d" % [mini(d["points"], d["total"]), d["total"]]
	_indice.visible = d.get("indice", false) and not replay
	_secteurs(d)


func _secteurs(d: Dictionary) -> void:
	var total: int = int(d["total"]) + 1  # un secteur par point de passage + le dernier jusqu'à l'arrivée
	_fenetre.visible = total > 1
	var cumul := Chrono.cumuls(d["passages"], d["arrivee"])
	var ref := Chrono.cumuls(d["ref_passages"], d["ref_arrivee"]) if d["ref_arrivee"] >= 0 else PackedInt32Array()
	var signature := "%d|%s|%s|%s|%s" % [total, cumul, ref, d["course"], d.get("replay", false)]
	if signature == _signature:
		return
	_signature = signature
	var visibles := mini(total, VISIBLES)
	var largeur_fenetre := Style.px(LARGEUR_BLOC - 8.0)
	var ecart := float(Style.px(ECART_CELLULES))
	var largeur := (largeur_fenetre - (visibles - 1) * ecart) / visibles
	if _cellules.size() != total:
		for c in _cellules:
			c.queue_free()
		_cellules.clear()
		for i in total:
			var c := Style.etiquette("", 14, Couleurs.TEXTE_ATTENUE, true, 700, 1.0)
			c.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
			c.clip_text = true
			c.gui_input.connect(_clic_secteur.bind(i))
			_rangee.add_child(c)
			_cellules.append(c)
	var fini: bool = d["arrivee"] >= 0
	var en_cours := cumul.size() if not fini else -1
	var chapitres: bool = d.get("replay", false)
	for i in total:
		var c := _cellules[i]
		c.position = Vector2(i * (largeur + ecart), 0)
		c.size = Vector2(largeur, Style.px(30))
		c.mouse_filter = Control.MOUSE_FILTER_STOP if chapitres else Control.MOUSE_FILTER_IGNORE
		c.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND if chapitres else Control.CURSOR_ARROW
		var texte := "S%d" % (i + 1)
		var fond := Style.GRIS
		var encre := Couleurs.TEXTE_ATTENUE
		var bord := false
		if i < cumul.size():
			var duree := Chrono.duree(cumul, i)
			if i < ref.size():
				var diff := duree - Chrono.duree(ref, i)
				var meilleur := Chrono.meilleur_secteur(d["cle"], i)
				if d["course"] and diff <= 0 and meilleur >= 0 and duree <= meilleur:
					fond = Style.VIOLET
					encre = Color.WHITE
				elif diff <= 0:
					fond = Style.VERT
					encre = Color("#0a0c11")
				else:
					fond = Style.JAUNE
					encre = Color("#0a0c11")
				texte += " " + Style.ecart(diff)
			else:
				fond = Style.GRIS_FINI
				encre = Couleurs.TEXTE
				texte += " " + Style.temps(duree).trim_prefix("0:")
		elif i == en_cours:
			bord = true
			encre = Couleurs.TEXTE
		c.text = texte
		var style := Style.fond(fond, 2)
		if bord:
			style.set_border_width_all(1)
			style.border_color = Color(1, 1, 1, 0.35)
		c.add_theme_stylebox_override("normal", style)
		c.add_theme_color_override("font_color", encre)
	_rangee.size = Vector2(total * (largeur + ecart), Style.px(30))
	# beaucoup de secteurs : la rangée glisse pour garder le secteur en cours dans la fenêtre
	var au := total - 1 if en_cours < 0 else en_cours
	var premier := 0
	if total > VISIBLES:
		@warning_ignore("integer_division")
		premier = clampi(au - VISIBLES / 2, 0, total - VISIBLES)
	var cible := Vector2(-premier * (largeur + ecart) + Style.px(4), Style.px(0))
	if _decalage < 0:
		_rangee.position = cible
	else:
		if _tween != null:
			_tween.kill()
		_tween = create_tween().set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
		_tween.tween_property(_rangee, "position", cible, 0.4)
	_decalage = premier


func _clic_secteur(evenement: InputEvent, index: int) -> void:
	if _en_replay and evenement is InputEventMouseButton and evenement.pressed and evenement.button_index == MOUSE_BUTTON_LEFT:
		secteur_clique.emit(index)
