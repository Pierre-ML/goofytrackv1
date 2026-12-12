extends Control
## Liste des pistes (fiche 04 de docs/GODOT-INTERFACE.md) : onglets « Pistes officielles », « Pistes personnalisées »,
## « Tournois spéciaux », recherche par piste ou auteur, et une carte par piste (vignette, nom, record personnel).
## Les pistes officielles regroupent les circuits GoofyTrack puis les pistes Été, Hiver et Désert. Un clic (ou Entrée, A)
## ouvre la page de la piste. Les deux autres onglets attendent l'éditeur (étape 8) et le serveur (étape 7).
##
## Navigation : flèches / croix pour passer d'une carte à l'autre (la liste défile avec le focus), LB / RB ou Ctrl+PgUp /
## PgDn pour les onglets, Échap / B pour revenir, le focus est retrouvé au retour de la page d'une piste.

const PAGE_PISTE := "res://ecrans/pistes/page_piste.tscn"
const COLONNES := 4
const ECART := 13

var cartes: Array[CartePiste] = []

var _onglets: Onglets
var _recherche: LineEdit
var _vues: Array[Control] = []
var _sections: Array[Dictionary] = [] # {titre: Control, grille: GridContainer, cartes: Array[CartePiste]}
var _aucun_resultat: Label
var _miniatures: MiniaturesPistes
var _premiere: CartePiste


func preparer(_donnees: Dictionary) -> void:
	pass


func _ready() -> void:
	_miniatures = MiniaturesPistes.new()
	_miniatures.prete.connect(_sur_vignette)
	add_child(_miniatures)
	_construire()
	_recherche_filtrer("")


func premier_focus() -> Control:
	return _premiere


func au_retour(_resultat: Variant) -> void:
	for carte in cartes:
		carte.actualiser_record()


func nombre_pistes() -> int:
	return cartes.size()


## Ouvre la page d'une piste (appelé par les cartes ; les tests l'appellent aussi).
func ouvrir_piste(cle: String) -> void:
	Ecrans.ouvrir(PAGE_PISTE, {"cle": cle})


func _construire() -> void:
	var fond := TextureRect.new()
	fond.texture = _degrade(Color("#252c3b"), Color("#0a0c11"))
	fond.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	fond.stretch_mode = TextureRect.STRETCH_SCALE
	fond.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	add_child(fond)

	var colonne := VBoxContainer.new()
	colonne.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	colonne.add_theme_constant_override("separation", 0)
	add_child(colonne)

	# Barre du haut : retour, onglets, recherche.
	var barre := PanelContainer.new()
	barre.theme_type_variation = &"BarreHaut"
	var style: StyleBoxFlat = (get_theme_stylebox("panel", "BarreHaut") as StyleBoxFlat).duplicate()
	style.content_margin_top = 10
	style.content_margin_bottom = 0
	style.content_margin_left = 36
	style.content_margin_right = 36
	barre.add_theme_stylebox_override("panel", style)
	colonne.add_child(barre)
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", 20)
	barre.add_child(ligne)
	var retour := BoutonGoofy.new()
	retour.cle = "RETOUR"
	retour.icone_nom = "back"
	retour.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	retour.pressed.connect(func() -> void: Ecrans.retour())
	ligne.add_child(retour)
	_onglets = preload("res://ui/composants/onglets.tscn").instantiate()
	_onglets.cles = PackedStringArray(["PISTES_ONGLET_OFFICIELLES", "PISTES_ONGLET_PERSO", "PISTES_ONGLET_TOURNOIS"])
	_onglets.onglet_change.connect(_sur_onglet)
	_onglets.add_theme_stylebox_override("panel", StyleBoxEmpty.new())
	ligne.add_child(_onglets)
	var vide := Control.new()
	vide.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	ligne.add_child(vide)
	_recherche = LineEdit.new()
	_recherche.placeholder_text = "PISTES_RECHERCHE"
	_recherche.custom_minimum_size = Vector2(300, 0)
	_recherche.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_recherche.clear_button_enabled = true
	_recherche.text_changed.connect(_recherche_filtrer)
	ligne.add_child(_recherche)

	# Corps : panneau de la piste de la semaine à gauche, la liste à droite.
	var marge := MarginContainer.new()
	marge.size_flags_vertical = Control.SIZE_EXPAND_FILL
	marge.add_theme_constant_override("margin_left", 32)
	marge.add_theme_constant_override("margin_right", 32)
	marge.add_theme_constant_override("margin_top", 24)
	marge.add_theme_constant_override("margin_bottom", 44)
	colonne.add_child(marge)
	var corps := HBoxContainer.new()
	corps.add_theme_constant_override("separation", 28)
	marge.add_child(corps)

	var semaine: Carte = preload("res://ui/composants/carte.tscn").instantiate()
	semaine.titre_cle = "PISTES_SEMAINE"
	semaine.custom_minimum_size = Vector2(300, 0)
	semaine.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	corps.add_child(semaine)
	var message := Label.new()
	message.text = "PISTES_SEMAINE_HORS_LIGNE"
	message.theme_type_variation = &"Secondaire"
	message.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	message.custom_minimum_size = Vector2(260, 0)
	semaine.ajouter(message)

	var droite := Control.new()
	droite.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	corps.add_child(droite)
	_vues = [_vue_officielles(), _vue_message("PISTES_PERSO_VIDE"), _vue_message("PISTES_TOURNOIS_HORS_LIGNE")]
	for vue in _vues:
		vue.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		droite.add_child(vue)
	_sur_onglet(0)

	var aide := preload("res://ui/composants/aide_touches.tscn").instantiate()
	aide.entrees = PackedStringArray(["ui_accept:AIDE_VALIDER", "ui_cancel:AIDE_RETOUR", "onglet_precedent/onglet_suivant:AIDE_ONGLET"])
	aide.set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM)
	aide.grow_horizontal = Control.GROW_DIRECTION_BOTH
	aide.grow_vertical = Control.GROW_DIRECTION_BEGIN
	aide.offset_bottom = -8
	add_child(aide)


func _vue_officielles() -> Control:
	var defilement := ScrollContainer.new()
	defilement.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	defilement.follow_focus = true
	var colonne := VBoxContainer.new()
	colonne.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	colonne.add_theme_constant_override("separation", 14)
	defilement.add_child(colonne)

	var par_section := {} # clé de section -> Array[Dictionary]
	var ordre: Array[String] = []
	for infos in CataloguePistes.lister():
		var section := "circuits" if not infos["officielle"] else String(infos["environnement"])
		if not par_section.has(section):
			par_section[section] = []
			ordre.append(section)
		par_section[section].append(infos)
	for section in ordre:
		var titre := Label.new()
		titre.text = "PISTES_CIRCUITS" if section == "circuits" else CataloguePistes.cle_environnement(section)
		titre.theme_type_variation = &"SurTitre"
		titre.uppercase = true
		titre.add_theme_font_size_override("font_size", 17)
		var cadre := PanelContainer.new()
		var style := StyleBoxFlat.new()
		style.bg_color = Color(0, 0, 0, 0)
		style.border_color = Couleurs.ACCENT
		style.border_width_left = 4
		style.content_margin_left = 12
		style.content_margin_bottom = 3
		style.content_margin_top = 3
		cadre.add_theme_stylebox_override("panel", style)
		cadre.add_child(titre)
		colonne.add_child(cadre)
		var grille := GridContainer.new()
		grille.columns = COLONNES
		grille.add_theme_constant_override("h_separation", ECART)
		grille.add_theme_constant_override("v_separation", ECART)
		colonne.add_child(grille)
		var de_la_section: Array[CartePiste] = []
		for infos in par_section[section]:
			var carte := CartePiste.new()
			carte.configurer(infos)
			carte.pressed.connect(ouvrir_piste.bind(infos["cle"]))
			grille.add_child(carte)
			cartes.append(carte)
			de_la_section.append(carte)
			if _premiere == null:
				_premiere = carte
			var vignette := _miniatures.texture(infos["cle"])
			if vignette != null:
				carte.definir_vignette(vignette)
		_sections.append({"titre": cadre, "grille": grille, "cartes": de_la_section})
	_aucun_resultat = Label.new()
	_aucun_resultat.text = "PISTES_AUCUN_RESULTAT"
	_aucun_resultat.theme_type_variation = &"Secondaire"
	_aucun_resultat.visible = false
	colonne.add_child(_aucun_resultat)
	return defilement


func _vue_message(cle: String) -> Control:
	var centre := CenterContainer.new()
	var message := Label.new()
	message.text = cle
	message.theme_type_variation = &"Message"
	message.add_theme_color_override("font_color", Couleurs.TEXTE_ATTENUE)
	message.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	message.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	message.custom_minimum_size = Vector2(520, 0)
	centre.add_child(message)
	return centre


func _sur_onglet(index: int) -> void:
	for i in _vues.size():
		_vues[i].visible = i == index
	_recherche.editable = index == 0
	if index == 0 and _premiere != null and not Peripherique.souris_en_dernier:
		_premiere.grab_focus.call_deferred()


func _recherche_filtrer(texte: String) -> void:
	var cherche := texte.strip_edges().to_lower()
	var visibles := 0
	for section in _sections:
		var presentes := 0
		for carte in section["cartes"]:
			var ok: bool = cherche == "" or String(carte.infos["nom"]).to_lower().contains(cherche) \
				or String(carte.infos["auteur"]).to_lower().contains(cherche)
			carte.visible = ok
			presentes += 1 if ok else 0
		section["titre"].visible = presentes > 0
		section["grille"].visible = presentes > 0
		visibles += presentes
	if _aucun_resultat != null:
		_aucun_resultat.visible = visibles == 0


func _sur_vignette(cle: String, texture: Texture2D) -> void:
	for carte in cartes:
		if carte.infos["cle"] == cle:
			carte.definir_vignette(texture)


static func _degrade(haut: Color, bas: Color) -> GradientTexture2D:
	var degrade := Gradient.new()
	degrade.set_color(0, haut)
	degrade.set_color(1, bas)
	var texture := GradientTexture2D.new()
	texture.gradient = degrade
	texture.fill_from = Vector2(0.5, 0)
	texture.fill_to = Vector2(0.5, 1)
	texture.width = 4
	texture.height = 256
	return texture
