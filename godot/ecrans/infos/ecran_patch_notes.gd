extends Control
## Patch notes (fiche 23) : la liste des versions à gauche (numéro, date, titre), les notes de la version choisie à
## droite (pastille de version, grand titre, date, listes, gras). Texte : `Notes` (copie de docs/PATCHNOTES.md).
## Ouvert par : Ecrans.ouvrir("res://ecrans/infos/patch_notes.tscn"). Défilement : molette, ↑ ↓ (volet actif),
## PgUp / PgDn, stick droit.

const SceneAide := preload("res://ui/composants/aide_touches.tscn")
const VITESSE_STICK := 900.0

var _versions: Array[Dictionary] = []
var _rangees: Array[Button] = []
var _volet: ScrollContainer
var _contenu: VBoxContainer
var _fermer: BoutonGoofy
var _choisie := 0


func _ready() -> void:
	if AideCapture.relancer_par_ecrans(self):
		return
	_versions = Notes.charger()
	_construire()
	Langue.langue_changee.connect(func(_c: String) -> void: _afficher(_choisie))
	_afficher(0)
	Notes.marquer_lu()
	AideCapture.appliquer(self)


func premier_focus() -> Control:
	return _rangees[0] if not _rangees.is_empty() else _fermer


func _construire() -> void:
	var fond := ColorRect.new()
	fond.color = Couleurs.ENCRE_950
	fond.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(fond)
	var marge := MarginContainer.new()
	marge.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	for cote in ["left", "right", "top", "bottom"]:
		marge.add_theme_constant_override("margin_" + cote, 48)
	add_child(marge)
	var panneau := PanelContainer.new()
	panneau.theme_type_variation = &"Modale"
	marge.add_child(panneau)
	var corps := HBoxContainer.new()
	corps.add_theme_constant_override("separation", 0)
	panneau.add_child(corps)

	var gauche := VBoxContainer.new()
	gauche.custom_minimum_size.x = 340
	gauche.add_theme_constant_override("separation", 0)
	corps.add_child(gauche)
	var titre := Label.new()
	titre.text = "NOTES_TITRE"
	titre.theme_type_variation = &"TitreEcran"
	titre.uppercase = true
	titre.custom_minimum_size.y = 96
	titre.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	var marge_titre := MarginContainer.new()
	marge_titre.add_theme_constant_override("margin_left", 28)
	marge_titre.add_child(titre)
	gauche.add_child(marge_titre)
	var liste_defilement := ScrollContainer.new()
	liste_defilement.size_flags_vertical = Control.SIZE_EXPAND_FILL
	liste_defilement.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	liste_defilement.follow_focus = true
	gauche.add_child(liste_defilement)
	var liste := VBoxContainer.new()
	liste.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	liste.add_theme_constant_override("separation", 0)
	liste_defilement.add_child(liste)
	for i in _versions.size():
		var v := _versions[i]
		var r := _rangee(v)
		r.pressed.connect(_afficher.bind(i))
		r.focus_entered.connect(func() -> void:
			if not Peripherique.souris_en_dernier:
				_afficher(i))
		liste.add_child(r)
		_rangees.append(r)

	var separation := ColorRect.new()
	separation.color = Couleurs.LIGNE
	separation.custom_minimum_size.x = 1
	corps.add_child(separation)

	var droite := Control.new()
	droite.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	corps.add_child(droite)
	_volet = ScrollContainer.new()
	_volet.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_volet.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_volet.focus_mode = Control.FOCUS_ALL
	_volet.gui_input.connect(_sur_volet)
	droite.add_child(_volet)
	var marge_volet := MarginContainer.new()
	marge_volet.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	marge_volet.add_theme_constant_override("margin_left", 56)
	marge_volet.add_theme_constant_override("margin_right", 56)
	marge_volet.add_theme_constant_override("margin_top", 48)
	marge_volet.add_theme_constant_override("margin_bottom", 48)
	_volet.add_child(marge_volet)
	_contenu = VBoxContainer.new()
	_contenu.add_theme_constant_override("separation", 10)
	marge_volet.add_child(_contenu)

	_fermer = BoutonGoofy.new()
	_fermer.variante = BoutonGoofy.Variante.ICONE
	_fermer.icone_nom = "close"
	_fermer.info_cle = "FERMER"
	_fermer.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT)
	_fermer.offset_left = -76
	_fermer.offset_right = -28
	_fermer.offset_top = 24
	_fermer.offset_bottom = 72
	_fermer.pressed.connect(func() -> void: Ecrans.retour())
	droite.add_child(_fermer)

	var aide: AideTouches = SceneAide.instantiate()
	aide.entrees = PackedStringArray(["ui_accept:AIDE_VALIDER", "ui_cancel:AIDE_RETOUR"])
	aide.set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM)
	aide.grow_horizontal = Control.GROW_DIRECTION_BOTH
	aide.grow_vertical = Control.GROW_DIRECTION_BEGIN
	aide.offset_bottom = -8
	add_child(aide)


func _afficher(i: int) -> void:
	if _versions.is_empty():
		_contenu.add_child(_label("NOTES_AUCUNE", &"Secondaire"))
		return
	_choisie = clampi(i, 0, _versions.size() - 1)
	for k in _rangees.size():
		_rangees[k].set_pressed_no_signal(k == _choisie)
	for enfant in _contenu.get_children():
		_contenu.remove_child(enfant)
		enfant.queue_free()
	_volet.scroll_vertical = 0
	var v := _versions[_choisie]

	var pastille := PanelContainer.new()
	pastille.theme_type_variation = &"Touche"
	var sb := StyleBoxFlat.new()
	sb.bg_color = Couleurs.ACCENT
	sb.set_corner_radius_all(Couleurs.RAYON_PILULE)
	sb.content_margin_left = 14
	sb.content_margin_right = 14
	sb.content_margin_top = 2
	sb.content_margin_bottom = 2
	pastille.add_theme_stylebox_override("panel", sb)
	pastille.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	var texte_pastille := _label("V" + String(v["version"]), &"Valeur")
	texte_pastille.add_theme_font_size_override("font_size", 15)
	pastille.add_child(texte_pastille)
	_contenu.add_child(pastille)

	var grand := _label(_majuscule(String(v["titre"])), &"")
	grand.add_theme_font_override("font", get_theme_font("font", "TitreEcran"))
	grand.add_theme_font_size_override("font_size", 52)
	grand.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_contenu.add_child(grand)
	if String(v["date"]) != "":
		var date := _label(String(v["date"]), &"Secondaire")
		date.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		date.add_theme_font_size_override("font_size", 14)
		_contenu.add_child(date)
	_corps(v["lignes"])


func _majuscule(t: String) -> String:
	return t.substr(0, 1).to_upper() + t.substr(1)


func _label(texte: String, variante: StringName) -> Label:
	var l := Label.new()
	l.text = texte
	l.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	if variante != &"":
		l.theme_type_variation = variante
	return l


## Convertit le texte de la version en titres, paragraphes et listes (les sections « Outils », « Comment c'est fait »
## et le paragraphe « Mise à jour » ne sont pas affichés, comme dans le jeu actuel).
func _corps(lignes: PackedStringArray) -> void:
	var cache := false
	var titre_section := RegEx.create_from_string("^\\*\\*([^*]+)\\*\\*(.*)$")
	var puce := RegEx.create_from_string("^(\\s*)[-*] (.*)$")
	var numero := RegEx.create_from_string("^(\\s*)\\d+\\. (.*)$")
	for brut in lignes:
		var ligne := brut.strip_edges(false, true)
		if ligne.strip_edges() == "":
			continue
		var s := titre_section.search(ligne)
		if s != null:
			var nom := s.get_string(1)
			if nom.begins_with("Mise à jour"):
				cache = true
				continue
			cache = Notes.SECTIONS_CACHEES.has(nom)
			if cache:
				continue
			var reste := s.get_string(2).strip_edges()
			if reste == "" or reste.begins_with("("):
				var h := _label(nom, &"SurTitre")
				h.uppercase = true
				_contenu.add_child(_espace(14))
				_contenu.add_child(h)
				continue
		if cache:
			continue
		var m := puce.search(ligne)
		if m == null:
			m = numero.search(ligne)
		if m != null:
			_contenu.add_child(_puce(m.get_string(2), m.get_string(1).length() >= 2))
		else:
			_contenu.add_child(_riche(ligne))


func _espace(h: int) -> Control:
	var c := Control.new()
	c.custom_minimum_size.y = h
	return c


func _puce(texte: String, sous_niveau: bool) -> Control:
	var rangee := HBoxContainer.new()
	rangee.add_theme_constant_override("separation", 12)
	if sous_niveau:
		var marge := Control.new()
		marge.custom_minimum_size.x = 28
		rangee.add_child(marge)
	var point := Label.new()
	point.text = "•" if sous_niveau else "●"
	point.add_theme_color_override("font_color", Couleurs.ACCENT)
	point.add_theme_font_size_override("font_size", 12 if not sous_niveau else 16)
	point.vertical_alignment = VERTICAL_ALIGNMENT_TOP
	point.custom_minimum_size = Vector2(14, 0)
	point.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	point.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	rangee.add_child(point)
	rangee.add_child(_riche(texte))
	return rangee


func _riche(texte: String) -> RichTextLabel:
	var r := RichTextLabel.new()
	r.bbcode_enabled = true
	r.fit_content = true
	r.scroll_active = false
	r.selection_enabled = false
	r.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	r.mouse_filter = Control.MOUSE_FILTER_PASS
	r.add_theme_font_size_override("normal_font_size", 17)
	r.add_theme_font_size_override("bold_font_size", 17)
	r.add_theme_font_size_override("mono_font_size", 15)
	r.add_theme_color_override("default_color", Couleurs.TEXTE_PALE)
	r.text = _bbcode(texte)
	return r


## **gras**, `code` et [liens](...) (affichés comme leur texte) en BBCode ; les crochets du texte sont protégés.
static func _bbcode(texte: String) -> String:
	var re := RegEx.create_from_string("\\*\\*(.+?)\\*\\*|`([^`]+)`|\\[([^\\]]+)\\]\\([^)]*\\)")
	var sortie := ""
	var dernier := 0
	for m in re.search_all(texte):
		sortie += _echapper(texte.substr(dernier, m.get_start() - dernier))
		if m.get_string(1) != "":
			sortie += "[b][color=#f3f5f8]" + _bbcode(m.get_string(1)) + "[/color][/b]"
		elif m.get_string(2) != "":
			sortie += "[code]" + _echapper(m.get_string(2)) + "[/code]"
		else:
			sortie += _bbcode(m.get_string(3))
		dernier = m.get_end()
	sortie += _echapper(texte.substr(dernier))
	return sortie


static func _echapper(t: String) -> String:
	return t.replace("[", "[lb]")


# --- Défilement -----------------------------------------------------------------------------------------------------

func _sur_volet(e: InputEvent) -> void:
	if e.is_action_pressed("ui_down", true):
		_volet.scroll_vertical += 80
		_volet.accept_event()
	elif e.is_action_pressed("ui_up", true):
		_volet.scroll_vertical -= 80
		_volet.accept_event()
	elif e.is_action_pressed("ui_left") and not _rangees.is_empty():
		_rangees[_choisie].grab_focus()
		_volet.accept_event()


func _unhandled_input(e: InputEvent) -> void:
	if not is_visible_in_tree():
		return
	if e.is_action_pressed("ui_page_down", true):
		_volet.scroll_vertical += int(_volet.size.y * 0.8)
		get_viewport().set_input_as_handled()
	elif e.is_action_pressed("ui_page_up", true):
		_volet.scroll_vertical -= int(_volet.size.y * 0.8)
		get_viewport().set_input_as_handled()
	elif e is InputEventKey and e.pressed and e.keycode == KEY_HOME:
		_volet.scroll_vertical = 0
	elif e is InputEventKey and e.pressed and e.keycode == KEY_END:
		_volet.scroll_vertical = 1000000


func _process(dt: float) -> void:
	for id in Input.get_connected_joypads():
		var y := Input.get_joy_axis(id, JOY_AXIS_RIGHT_Y)
		if absf(y) > 0.25:
			_volet.scroll_vertical += int(y * VITESSE_STICK * dt)


## Une version dans la liste de gauche : numéro (condensé) et date sur une ligne, titre dessous.
func _rangee(v: Dictionary) -> Button:
	var b := Button.new()
	b.theme_type_variation = &"BoutonRangee"
	b.toggle_mode = true
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	var marge := MarginContainer.new()
	marge.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	marge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	marge.add_theme_constant_override("margin_left", 28)
	marge.add_theme_constant_override("margin_right", 20)
	marge.add_theme_constant_override("margin_top", 12)
	marge.add_theme_constant_override("margin_bottom", 12)
	b.add_child(marge)
	var colonne := VBoxContainer.new()
	colonne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	colonne.add_theme_constant_override("separation", 3)
	marge.add_child(colonne)
	var haut := HBoxContainer.new()
	haut.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var num := _label("V" + String(v["version"]), &"Valeur")
	num.add_theme_font_size_override("font_size", 22)
	num.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	num.mouse_filter = Control.MOUSE_FILTER_IGNORE
	haut.add_child(num)
	var date := _label(Notes.date_courte(String(v["date"])), &"Discret")
	date.add_theme_font_size_override("font_size", 13)
	date.mouse_filter = Control.MOUSE_FILTER_IGNORE
	haut.add_child(date)
	colonne.add_child(haut)
	var sous := _label(String(v["titre"]), &"Secondaire")
	sous.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	sous.add_theme_font_size_override("font_size", 15)
	sous.mouse_filter = Control.MOUSE_FILTER_IGNORE
	colonne.add_child(sous)
	b.custom_minimum_size.y = 68
	colonne.minimum_size_changed.connect(func() -> void: b.custom_minimum_size.y = maxf(68.0, marge.get_combined_minimum_size().y))
	return b
