extends Control
# Écran d'essai de l'interface (socle de l'étape 6) : montre chaque composant et chaque variante du thème.
# Navigable au clavier (flèches, Entrée, Échap) et à la manette (croix, A, B). Bascule FR / EN en haut à droite.
# « Ouvrir un écran » empile une autre instance de cette scène (Échap ou B revient, le focus est retrouvé).
#
#   godot --path godot res://scenes/essai_ui.tscn
#
# Variables pour les captures (Movie Maker) : GOOFY_CAPTURE_UI=1 déclenche des notifications et prend le focus ;
# GOOFY_LANGUE=fr|en choisit la langue (sans la mémoriser) ; GOOFY_PAD=1 simule le mode manette ;
# GOOFY_MODALE=1 ouvre la fenêtre de confirmation ; GOOFY_ECHELLE=0.667 réduit l'interface pour tout voir sur une image.

const SceneCarte := preload("res://ui/composants/carte.tscn")
const SceneBarre := preload("res://ui/composants/barre_haut.tscn")
const SceneRangee := preload("res://ui/composants/rangee_liste.tscn")
const SceneOnglets := preload("res://ui/composants/onglets.tscn")
const SceneChargement := preload("res://ui/composants/chargement.tscn")
const SceneAide := preload("res://ui/composants/aide_touches.tscn")

var niveau := 1
var _bouton_ouvrir: BoutonGoofy
var _resultat: Label
var _langues: Onglets


## Appelé par `Ecrans.ouvrir` avec les données de l'ouverture.
func preparer(donnees: Dictionary) -> void:
	niveau = donnees.get("niveau", 1)


func _ready() -> void:
	# Lancé directement (pas par `Ecrans`) : on se fait ouvrir par `Ecrans` pour avoir la pile, Échap, le focus...
	if get_parent() == get_tree().root:
		Ecrans.ouvrir.call_deferred(scene_file_path)
		queue_free()
		return
	_construire()
	if OS.get_environment("GOOFY_CAPTURE_UI") != "":
		_capture.call_deferred()


## Le choix de langue suit la langue courante (elle peut changer ailleurs).
func _sur_langue(code: String) -> void:
	_langues.index = Langue.LANGUES.find(code)


func premier_focus() -> Control:
	return _bouton_ouvrir


func au_retour(resultat: Variant) -> void:
	if resultat != null:
		_resultat.text = str(resultat)


func _construire() -> void:
	var fond := ColorRect.new()
	fond.color = Couleurs.ENCRE_950
	fond.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(fond)

	var colonne := VBoxContainer.new()
	colonne.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	colonne.add_theme_constant_override("separation", 0)
	add_child(colonne)

	var barre: BarreHaut = SceneBarre.instantiate()
	barre.titre_cle = "ESSAI_TITRE" if niveau == 1 else "ESSAI_ECRAN_SUIVANT"
	barre.retour_visible = niveau > 1
	barre.solde_visible = true
	barre.solde = 12450
	colonne.add_child(barre)
	var langues: Onglets = SceneOnglets.instantiate()
	langues.style = Onglets.Style.SEGMENT
	langues.cles = PackedStringArray(["LANGUE_FR", "LANGUE_EN"])
	langues.index = Langue.LANGUES.find(Langue.courante())
	langues.onglet_change.connect(func(i: int) -> void: Langue.changer(Langue.LANGUES[i]))
	_langues = langues
	Langue.langue_changee.connect(_sur_langue)
	barre.actions().add_child(langues)

	var defilement := ScrollContainer.new()
	defilement.size_flags_vertical = Control.SIZE_EXPAND_FILL
	defilement.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	defilement.follow_focus = true
	colonne.add_child(defilement)
	var marge := MarginContainer.new()
	marge.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for cote in ["left", "right"]:
		marge.add_theme_constant_override("margin_" + cote, 48)
	marge.add_theme_constant_override("margin_top", 28)
	marge.add_theme_constant_override("margin_bottom", 90)
	defilement.add_child(marge)
	var grille := GridContainer.new()
	grille.columns = 3
	grille.add_theme_constant_override("h_separation", 24)
	grille.add_theme_constant_override("v_separation", 24)
	marge.add_child(grille)

	_section_boutons(_carte(grille, "ESSAI_SECTION_BOUTONS"))
	_section_onglets(_carte(grille, "ESSAI_SECTION_ONGLETS"))
	_section_listes(_carte(grille, "ESSAI_SECTION_CARTES", Carte.Style.VERRE))
	_section_champs(_carte(grille, "ESSAI_SECTION_CHAMPS"))
	_section_retours(_carte(grille, "ESSAI_SECTION_RETOURS"))
	_section_textes(_carte(grille, "ESSAI_SECTION_TEXTES"))

	var aide: AideTouches = SceneAide.instantiate()
	aide.entrees = PackedStringArray(["ui_accept:AIDE_VALIDER", "ui_cancel:AIDE_RETOUR", "onglet_precedent/onglet_suivant:AIDE_ONGLET"])
	aide.set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM)
	aide.grow_horizontal = Control.GROW_DIRECTION_BOTH
	aide.grow_vertical = Control.GROW_DIRECTION_BEGIN
	aide.offset_bottom = -28
	add_child(aide)


func _carte(parent: Node, titre_cle: String, style: Carte.Style = Carte.Style.CARTE) -> Carte:
	var carte: Carte = SceneCarte.instantiate()
	carte.titre_cle = titre_cle
	carte.style = style
	carte.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	carte.size_flags_vertical = Control.SIZE_FILL
	parent.add_child(carte)
	return carte


func _bouton(cle: String, variante: BoutonGoofy.Variante = BoutonGoofy.Variante.SECONDAIRE, icone := "") -> BoutonGoofy:
	var bouton := BoutonGoofy.new()
	bouton.cle = cle
	bouton.variante = variante
	bouton.icone_nom = icone
	return bouton


func _flux(carte: Carte) -> HFlowContainer:
	var flux := HFlowContainer.new()
	flux.add_theme_constant_override("h_separation", 10)
	flux.add_theme_constant_override("v_separation", 10)
	carte.ajouter(flux)
	return flux


func _section_boutons(carte: Carte) -> void:
	var flux := _flux(carte)
	flux.add_child(_bouton("ESSAI_BOUTON_SECONDAIRE"))
	flux.add_child(_bouton("ESSAI_BOUTON_PRINCIPAL", BoutonGoofy.Variante.PRINCIPAL))
	flux.add_child(_bouton("ESSAI_BOUTON_DANGER", BoutonGoofy.Variante.DANGER))
	flux.add_child(_bouton("ESSAI_BOUTON_TEXTE", BoutonGoofy.Variante.TEXTE))
	var desactive := _bouton("ESSAI_BOUTON_DESACTIVE")
	desactive.disabled = true
	flux.add_child(desactive)
	var choisi := _bouton("ESSAI_BOUTON_SELECTIONNE", BoutonGoofy.Variante.BASCULE)
	choisi.button_pressed = true
	flux.add_child(choisi)
	flux.add_child(_bouton("ESSAI_BOUTON_ICONE", BoutonGoofy.Variante.SECONDAIRE, "play"))
	flux.add_child(_bouton("JOUER", BoutonGoofy.Variante.PRINCIPAL, "play"))
	for icone in ["back", "gear", "trophy", "close", "users"]:
		flux.add_child(_bouton("", BoutonGoofy.Variante.ICONE, icone))


func _section_onglets(carte: Carte) -> void:
	var barre: Onglets = SceneOnglets.instantiate()
	barre.cles = PackedStringArray(["ESSAI_ONGLET_1", "ESSAI_ONGLET_2", "ESSAI_ONGLET_3"])
	carte.ajouter(barre)
	var segments: Onglets = SceneOnglets.instantiate()
	segments.style = Onglets.Style.SEGMENT
	segments.cles = PackedStringArray(["ESSAI_SEGMENT_1", "ESSAI_SEGMENT_2", "ESSAI_SEGMENT_3"])
	segments.index = 1
	carte.ajouter(segments)
	var navigation := VBoxContainer.new()
	navigation.add_theme_constant_override("separation", 4)
	for i in 3:
		var bouton := _bouton("ESSAI_ONGLET_%d" % (i + 1), BoutonGoofy.Variante.NAVIGATION)
		bouton.toggle_mode = true
		bouton.button_pressed = i == 0
		navigation.add_child(bouton)
	carte.ajouter(navigation)


func _section_listes(carte: Carte) -> void:
	var rangees := VBoxContainer.new()
	rangees.add_theme_constant_override("separation", 0)
	carte.ajouter(rangees)
	var donnees := [["ESSAI_RANGEE_1", "ESSAI_RANGEE_1_SOUS", "trophy", "1:12.345"], ["ESSAI_RANGEE_2", "ESSAI_RANGEE_2_SOUS", "gear", ""], ["ESSAI_RANGEE_3", "ESSAI_RANGEE_3_SOUS", "users", ""]]
	for ligne in donnees:
		var rangee: RangeeListe = SceneRangee.instantiate()
		rangee.titre_cle = ligne[0]
		rangee.sous_titre_cle = ligne[1]
		rangee.icone = load("res://ui/icones/%s.svg" % ligne[2])
		rangee.valeur = ligne[3]
		rangees.add_child(rangee)
	var encart := _carte(carte.contenu(), "", Carte.Style.ENCART)
	var texte := Label.new()
	texte.text = "ESSAI_CARTE_TEXTE"
	texte.theme_type_variation = &"Secondaire"
	texte.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	encart.ajouter(texte)


func _section_champs(carte: Carte) -> void:
	var champ := LineEdit.new()
	champ.placeholder_text = "ESSAI_CHAMP_NOM"
	carte.ajouter(champ)
	var interrupteur := CheckButton.new()
	interrupteur.text = "ESSAI_INTERRUPTEUR"
	interrupteur.button_pressed = true
	carte.ajouter(interrupteur)
	var case := CheckBox.new()
	case.text = "ESSAI_CASE"
	carte.ajouter(case)
	var etiquette := Label.new()
	etiquette.text = "ESSAI_CURSEUR"
	etiquette.theme_type_variation = &"SurTitre"
	etiquette.uppercase = true
	carte.ajouter(etiquette)
	var curseur := HSlider.new()
	curseur.value = 65
	curseur.custom_minimum_size.y = 32
	carte.ajouter(curseur)
	var barre := ProgressBar.new()
	barre.value = 40
	barre.show_percentage = false
	carte.ajouter(barre)
	carte.ajouter(HSeparator.new())
	var info := Label.new()
	info.text = "ESSAI_INFOBULLE"
	info.theme_type_variation = &"Secondaire"
	info.mouse_filter = Control.MOUSE_FILTER_STOP
	info.tooltip_text = "ESSAI_INFOBULLE_TEXTE"
	carte.ajouter(info)


func _section_retours(carte: Carte) -> void:
	var flux := _flux(carte)
	_bouton_ouvrir = _bouton("ESSAI_OUVRIR_ECRAN", BoutonGoofy.Variante.PRINCIPAL, "arrow")
	_bouton_ouvrir.pressed.connect(func() -> void: Ecrans.ouvrir(scene_file_path, {"niveau": niveau + 1}))
	flux.add_child(_bouton_ouvrir)
	var confirmer := _bouton("ESSAI_CONFIRMER")
	confirmer.pressed.connect(_confirmer)
	flux.add_child(confirmer)
	var types := [["ESSAI_NOTIF_INFO", Toast.Type.INFO], ["ESSAI_NOTIF_BON", Toast.Type.BON], ["ESSAI_NOTIF_ALERTE", Toast.Type.ALERTE], ["ESSAI_NOTIF_MAUVAIS", Toast.Type.MAUVAIS]]
	for t in types:
		var bouton := _bouton(t[0], BoutonGoofy.Variante.TEXTE)
		bouton.pressed.connect(func() -> void: Ecrans.notifier(t[0], t[1]))
		flux.add_child(bouton)
	_resultat = Label.new()
	_resultat.theme_type_variation = &"Secondaire"
	carte.ajouter(_resultat)
	var chargement: Chargement = SceneChargement.instantiate()
	chargement.texte_cle = "ESSAI_CHARGEMENT"
	chargement.progression = 0.62
	chargement.custom_minimum_size = Vector2(0, 150)
	chargement.set_anchors_preset(Control.PRESET_TOP_LEFT)
	var zone := CenterContainer.new()
	zone.custom_minimum_size = Vector2(0, 150)
	carte.ajouter(zone)
	zone.add_child(chargement)
	chargement.custom_minimum_size = Vector2(420, 120)


func _confirmer() -> void:
	var oui: bool = await Ecrans.confirmer("ESSAI_CONFIRMER_QUESTION", "OUI", "NON", true)
	_resultat.text = tr("ESSAI_CONFIRMER_RESULTAT_OUI") if oui else tr("ESSAI_CONFIRMER_RESULTAT_NON")


func _section_textes(carte: Carte) -> void:
	var sous_titre := Label.new()
	sous_titre.text = "ESSAI_SOUS_TITRE"
	sous_titre.theme_type_variation = &"SurTitre"
	sous_titre.uppercase = true
	carte.ajouter(sous_titre)
	var courant := Label.new()
	courant.text = "ESSAI_TEXTE_COURANT"
	courant.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	carte.ajouter(courant)
	var chronos := [["ESSAI_TEMPS_MEILLEUR", "1:12.345", &"Meilleur"], ["ESSAI_TEMPS_PERSO", "1:12.880", &"RecordPerso"], ["ESSAI_TEMPS_LENT", "1:14.002", &"Lent"], ["ESSAI_SOLDE", "12 450", &"Or"]]
	for c in chronos:
		var ligne := HBoxContainer.new()
		var nom := Label.new()
		nom.text = c[0]
		nom.theme_type_variation = &"Secondaire"
		nom.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		ligne.add_child(nom)
		var valeur := Label.new()
		valeur.text = c[1]
		valeur.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		valeur.theme_type_variation = c[2]
		ligne.add_child(valeur)
		carte.ajouter(ligne)


# --- Captures -------------------------------------------------------------------------------------------------------

func _capture() -> void:
	if OS.get_environment("GOOFY_ECHELLE") != "":
		get_window().content_scale_factor = float(OS.get_environment("GOOFY_ECHELLE"))
	var langue := OS.get_environment("GOOFY_LANGUE")
	if langue != "":
		Langue.changer(langue, false)
	if OS.get_environment("GOOFY_PAD") != "":
		Peripherique.mode = Peripherique.Mode.MANETTE
		Peripherique.souris_en_dernier = false
	for t in [["ESSAI_NOTIF_INFO", Toast.Type.INFO], ["ESSAI_NOTIF_BON", Toast.Type.BON], ["ESSAI_NOTIF_ALERTE", Toast.Type.ALERTE], ["ESSAI_NOTIF_MAUVAIS", Toast.Type.MAUVAIS]]:
		Ecrans.notifier(t[0], t[1], 60.0)
	if OS.get_environment("GOOFY_MODALE") != "":
		_confirmer()
	elif Peripherique.souris_en_dernier:
		_bouton_ouvrir.grab_focus()
