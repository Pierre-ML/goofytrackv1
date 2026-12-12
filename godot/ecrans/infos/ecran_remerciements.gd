extends Control
## Remerciements (fiche 24) : la fenêtre des personnes remerciées (Julio, Shyn, Teknah, Wakuri), le mot sur PolyTrack et
## Kodub, puis les licences (polices Barlow, SIL Open Font License 1.1 : godot/ui/polices/OFL.txt).
## Ouvert par : Ecrans.ouvrir("res://ecrans/infos/remerciements.tscn"). Échap / B / la croix ferment.

const PERSONNES := [
	["Julio", "REMERC_ROLE_DEV", "casque"],
	["Shyn", "REMERC_ROLE_DEV", "casque"],
	["Teknah", "REMERC_ROLE_COMPO", "musique"],
	["Wakuri", "REMERC_ROLE_UX", "pinceau"],
]

var _fermer: BoutonGoofy


func _ready() -> void:
	if AideCapture.relancer_par_ecrans(self):
		return
	_construire()
	AideCapture.appliquer(self)


func premier_focus() -> Control:
	return _fermer


func _construire() -> void:
	var fond := ColorRect.new()
	fond.color = Couleurs.ENCRE_950
	fond.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(fond)
	var centre := CenterContainer.new()
	centre.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(centre)
	var fenetre := PanelContainer.new()
	fenetre.theme_type_variation = &"Modale"
	fenetre.custom_minimum_size.x = 780
	centre.add_child(fenetre)
	var colonne := VBoxContainer.new()
	colonne.add_theme_constant_override("separation", 0)
	fenetre.add_child(colonne)

	var haut := HBoxContainer.new()
	haut.custom_minimum_size.y = 68
	var titre := Label.new()
	titre.text = "REMERC_TITRE"
	titre.uppercase = true
	titre.theme_type_variation = &"TitreSection"
	titre.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	titre.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	haut.add_child(titre)
	_fermer = BoutonGoofy.new()
	_fermer.variante = BoutonGoofy.Variante.ICONE
	_fermer.icone_nom = "close"
	_fermer.info_cle = "FERMER"
	_fermer.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_fermer.pressed.connect(func() -> void: Ecrans.retour())
	haut.add_child(_fermer)
	colonne.add_child(haut)
	colonne.add_child(HSeparator.new())

	var marge := MarginContainer.new()
	for cote in ["left", "right", "top", "bottom"]:
		marge.add_theme_constant_override("margin_" + cote, 16)
	colonne.add_child(marge)
	var contenu := VBoxContainer.new()
	contenu.add_theme_constant_override("separation", 14)
	marge.add_child(contenu)
	var grille := GridContainer.new()
	grille.columns = 2
	grille.add_theme_constant_override("h_separation", 12)
	grille.add_theme_constant_override("v_separation", 12)
	contenu.add_child(grille)
	for p in PERSONNES:
		grille.add_child(_carte(p[0], p[1], p[2]))
	var merci := Label.new()
	merci.text = "REMERC_MERCI"
	merci.theme_type_variation = &"Secondaire"
	merci.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	contenu.add_child(merci)
	var polices := Label.new()
	polices.text = "REMERC_POLICES"
	polices.theme_type_variation = &"Discret"
	polices.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	contenu.add_child(polices)


func _carte(nom: String, role_cle: String, icone: String) -> Control:
	var carte := PanelContainer.new()
	carte.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var sb := StyleBoxFlat.new()
	sb.bg_color = Couleurs.REMPLISSAGE
	sb.border_color = Couleurs.ACCENT
	sb.border_width_left = 4
	sb.set_corner_radius_all(Couleurs.RAYON_MD)
	sb.content_margin_left = 20
	sb.content_margin_right = 20
	sb.content_margin_top = 18
	sb.content_margin_bottom = 18
	carte.add_theme_stylebox_override("panel", sb)
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", 16)
	carte.add_child(ligne)
	var image := TextureRect.new()
	image.texture = load("res://ecrans/infos/icones/%s.svg" % icone)
	image.custom_minimum_size = Vector2(40, 40)
	image.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	image.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	image.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	ligne.add_child(image)
	var texte := VBoxContainer.new()
	texte.add_theme_constant_override("separation", 0)
	ligne.add_child(texte)
	var n := Label.new()
	n.text = nom
	n.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	n.theme_type_variation = &"Valeur"
	n.add_theme_font_size_override("font_size", 26)
	texte.add_child(n)
	var r := Label.new()
	r.text = role_cle
	r.theme_type_variation = &"Secondaire"
	texte.add_child(r)
	return carte
