class_name PagePiste
extends Control
## Page d'une piste (fiche 05 de docs/GODOT-INTERFACE.md) : nom, environnement, vignette, longueur / record personnel /
## meilleur temps, auteur, boutons Jouer, Endurance, Regarder mon chrono, et le classement (Mondial : lu sur le serveur en
## lecture seule ; Amis : demande un compte, étape 7 ; Moi : le record local).
##
## Ouverture : `Ecrans.ouvrir("res://ecrans/pistes/page_piste.tscn", {"cle": "spa"})`.
## Course : `Ecrans.ouvrir(chemin_course, {"cle": String, "endurance": bool, "revoir": String})`, « revoir » valant « » (course),
## « record » ou « derniere » (replays de `user://replays/<clé>/`).

## La scène de course (un autre lot l'écrit) ; les tests la remplacent par un faux écran.
static var chemin_course := "res://scenes/circuit.tscn"

var cle := "spa"
var infos: Dictionary
var bouton_jouer: BoutonGoofy
var bouton_endurance: BoutonGoofy
var bouton_record: BoutonGoofy
var bouton_derniere: BoutonGoofy

var _onglets: Onglets
var _liste: VBoxContainer
var _statut: Label
var _compte: Label
var _meilleur: Label
var _vignette: TextureRect
var _classement: ClassementServeur
var _miniatures: MiniaturesPistes
var _dernier_resultat := {}
var _record_pas := 0


func preparer(donnees: Dictionary) -> void:
	cle = String(donnees.get("cle", "spa"))
	infos = CataloguePistes.entete(cle)


func _ready() -> void:
	if infos.is_empty():
		infos = CataloguePistes.entete(cle)
	_record_pas = CataloguePistes.record_local(cle)
	_miniatures = MiniaturesPistes.new()
	_miniatures.prete.connect(func(c: String, t: Texture2D) -> void:
		if c == cle:
			_vignette.texture = t)
	add_child(_miniatures)
	_classement = ClassementServeur.new()
	_classement.termine.connect(_sur_classement)
	add_child(_classement)
	_construire()
	_vignette.texture = _miniatures.texture(cle)
	_sur_onglet(0)


func premier_focus() -> Control:
	return bouton_jouer


## Après une course : le record peut avoir changé.
func au_retour(_resultat: Variant) -> void:
	_record_pas = CataloguePistes.record_local(cle)
	_actualiser_boutons()
	_sur_onglet(_onglets.index)


func _construire() -> void:
	var fond := TextureRect.new()
	var degrade := Gradient.new()
	degrade.set_color(0, Color("#252c3b"))
	degrade.set_color(1, Color("#0a0c11"))
	var texture := GradientTexture2D.new()
	texture.gradient = degrade
	texture.fill_from = Vector2(0.5, 0)
	texture.fill_to = Vector2(0.5, 1)
	texture.width = 4
	texture.height = 256
	fond.texture = texture
	fond.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	fond.stretch_mode = TextureRect.STRETCH_SCALE
	fond.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(fond)

	var colonne := VBoxContainer.new()
	colonne.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	colonne.add_theme_constant_override("separation", 0)
	add_child(colonne)

	# Barre du haut : retour, repère rouge, nom de la piste.
	var barre: BarreHaut = preload("res://ui/composants/barre_haut.tscn").instantiate()
	barre.retour_visible = true
	var style: StyleBoxFlat = (barre.get_theme_stylebox("panel", "BarreHaut") as StyleBoxFlat).duplicate()
	style.bg_color = Color(0, 0, 0, 0)
	style.border_width_bottom = 0
	style.content_margin_top = 18
	style.content_margin_bottom = 4
	style.content_margin_left = 36
	barre.add_theme_stylebox_override("panel", style)
	colonne.add_child(barre)
	barre.titre_cle = String(infos["nom"])

	var marge := MarginContainer.new()
	marge.size_flags_vertical = Control.SIZE_EXPAND_FILL
	for cote in ["left", "right"]:
		marge.add_theme_constant_override("margin_" + cote, 32)
	marge.add_theme_constant_override("margin_top", 12)
	marge.add_theme_constant_override("margin_bottom", 52)
	colonne.add_child(marge)
	var corps := HBoxContainer.new()
	corps.add_theme_constant_override("separation", 24)
	marge.add_child(corps)

	var gauche := _carte_gauche(corps)
	gauche.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	gauche.size_flags_stretch_ratio = 1.65
	gauche.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	var droite := _carte_classement(corps)
	droite.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	droite.size_flags_stretch_ratio = 1.0

	var aide := preload("res://ui/composants/aide_touches.tscn").instantiate()
	aide.entrees = PackedStringArray(["ui_accept:AIDE_VALIDER", "ui_cancel:AIDE_RETOUR", "onglet_precedent/onglet_suivant:AIDE_ONGLET"])
	aide.set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM)
	aide.grow_horizontal = Control.GROW_DIRECTION_BOTH
	aide.grow_vertical = Control.GROW_DIRECTION_BEGIN
	aide.offset_bottom = -8
	add_child(aide)


# --- Carte de gauche : la piste ---------------------------------------------------------------------------------------

func _carte_gauche(parent: Control) -> PanelContainer:
	var carte: Carte = preload("res://ui/composants/carte.tscn").instantiate()
	parent.add_child(carte)
	var haut := HBoxContainer.new()
	haut.add_theme_constant_override("separation", 20)
	carte.ajouter(haut)

	var texte := VBoxContainer.new()
	texte.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	texte.add_theme_constant_override("separation", 6)
	haut.add_child(texte)
	var titre := Label.new()
	titre.text = String(infos["nom"])
	titre.uppercase = true
	titre.theme_type_variation = &"TitreEcran"
	titre.add_theme_font_size_override("font_size", 46)
	titre.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	titre.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	var cadre_titre := PanelContainer.new()
	var s := StyleBoxFlat.new()
	s.bg_color = Color(0, 0, 0, 0)
	s.border_color = Couleurs.ACCENT
	s.border_width_left = 4
	s.content_margin_left = 14
	cadre_titre.add_theme_stylebox_override("panel", s)
	cadre_titre.add_child(titre)
	texte.add_child(cadre_titre)
	var sous := Label.new()
	sous.text = CataloguePistes.cle_environnement(infos["environnement"]) if infos["officielle"] else "PAGE_CIRCUIT_GOOFYTRACK"
	sous.uppercase = true
	sous.theme_type_variation = &"SurTitre"
	sous.add_theme_font_size_override("font_size", 17)
	texte.add_child(sous)

	var tuiles := HBoxContainer.new()
	tuiles.add_theme_constant_override("separation", 10)
	texte.add_child(tuiles)
	tuiles.add_child(_tuile("PAGE_LONGUEUR", "—", &"Valeur"))
	var tuile_record := _tuile("PAGE_TON_RECORD", CataloguePistes.formater_temps(_record_pas) if _record_pas > 0 else "—", &"RecordPerso")
	tuile_record.name = "TuileRecord"
	tuiles.add_child(tuile_record)
	var tuile_meilleur := _tuile("PAGE_MEILLEUR_TEMPS", "—", &"Meilleur")
	_meilleur = tuile_meilleur.get_node("Colonne/Valeur")
	tuiles.add_child(tuile_meilleur)

	var vignette_cadre := PanelContainer.new()
	vignette_cadre.theme_type_variation = &"Encart"
	vignette_cadre.custom_minimum_size = Vector2(190, 190)
	haut.add_child(vignette_cadre)
	_vignette = TextureRect.new()
	_vignette.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_vignette.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	vignette_cadre.add_child(_vignette)

	var auteur := PanelContainer.new()
	auteur.theme_type_variation = &"Encart"
	var auteur_colonne := VBoxContainer.new()
	auteur_colonne.add_theme_constant_override("separation", 2)
	auteur.add_child(auteur_colonne)
	var auteur_titre := Label.new()
	auteur_titre.text = "PAGE_AUTEUR"
	auteur_titre.uppercase = true
	auteur_titre.theme_type_variation = &"SurTitre"
	auteur_colonne.add_child(auteur_titre)
	var auteur_nom := Label.new()
	auteur_nom.text = String(infos["auteur"]) if String(infos["auteur"]) != "" else "—"
	auteur_nom.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	auteur_nom.theme_type_variation = &"Valeur"
	auteur_colonne.add_child(auteur_nom)
	carte.ajouter(auteur)

	var fantomes := PanelContainer.new()
	fantomes.theme_type_variation = &"Encart"
	var fantomes_texte := Label.new()
	fantomes_texte.text = "PAGE_FANTOME_INFO"
	fantomes_texte.theme_type_variation = &"Secondaire"
	fantomes_texte.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	fantomes_texte.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	fantomes.add_child(fantomes_texte)
	carte.ajouter(fantomes)

	bouton_jouer = BoutonGoofy.new()
	bouton_jouer.cle = "JOUER"
	bouton_jouer.variante = BoutonGoofy.Variante.PRINCIPAL
	bouton_jouer.icone_nom = "play"
	bouton_jouer.icon_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	bouton_jouer.custom_minimum_size = Vector2(0, 54)
	bouton_jouer.add_theme_font_size_override("font_size", 24)
	bouton_jouer.pressed.connect(lancer.bind(false, ""))
	carte.ajouter(bouton_jouer)

	var autres := HBoxContainer.new()
	autres.add_theme_constant_override("separation", 10)
	carte.ajouter(autres)
	bouton_endurance = BoutonGoofy.new()
	bouton_endurance.cle = "PAGE_ENDURANCE"
	bouton_endurance.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bouton_endurance.custom_minimum_size = Vector2(0, 46)
	bouton_endurance.pressed.connect(lancer.bind(true, ""))
	autres.add_child(bouton_endurance)
	bouton_record = BoutonGoofy.new()
	bouton_record.cle = "PAGE_REGARDER_CHRONO"
	bouton_record.icone_nom = "replay"
	bouton_record.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bouton_record.custom_minimum_size = Vector2(0, 46)
	bouton_record.pressed.connect(lancer.bind(false, "record"))
	autres.add_child(bouton_record)
	bouton_derniere = BoutonGoofy.new()
	bouton_derniere.cle = "PAGE_REVOIR_DERNIERE"
	bouton_derniere.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bouton_derniere.custom_minimum_size = Vector2(0, 46)
	bouton_derniere.pressed.connect(lancer.bind(false, "derniere"))
	autres.add_child(bouton_derniere)
	_actualiser_boutons()
	return carte


func _tuile(cle_texte: String, valeur: String, variation: StringName) -> PanelContainer:
	var tuile := PanelContainer.new()
	tuile.theme_type_variation = &"Encart"
	tuile.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var colonne := VBoxContainer.new()
	colonne.name = "Colonne"
	colonne.add_theme_constant_override("separation", 2)
	tuile.add_child(colonne)
	var etiquette := Label.new()
	etiquette.text = cle_texte
	etiquette.uppercase = true
	etiquette.theme_type_variation = &"SurTitre"
	etiquette.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	etiquette.add_theme_font_size_override("font_size", 13)
	colonne.add_child(etiquette)
	var texte := Label.new()
	texte.name = "Valeur"
	texte.text = valeur
	texte.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	texte.theme_type_variation = variation
	texte.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	texte.add_theme_font_size_override("font_size", 24)
	colonne.add_child(texte)
	return tuile


func _actualiser_boutons() -> void:
	bouton_record.disabled = _record_pas <= 0
	bouton_derniere.visible = not CataloguePistes.replay_valide(cle, "derniere").is_empty()
	var tuile := find_child("TuileRecord", true, false)
	if tuile != null:
		var valeur: Label = tuile.get_node("Colonne/Valeur")
		valeur.text = CataloguePistes.formater_temps(_record_pas) if _record_pas > 0 else "—"


## Lance la course (ou la revue d'un replay) : « revoir » vaut « », « record » ou « derniere ».
func lancer(endurance: bool, revoir: String) -> void:
	get_node("/root/Ecrans").ouvrir(chemin_course, {"cle": cle, "endurance": endurance, "revoir": revoir})


# --- Carte de droite : le classement -----------------------------------------------------------------------------------

func _carte_classement(parent: Control) -> PanelContainer:
	var carte: Carte = preload("res://ui/composants/carte.tscn").instantiate()
	parent.add_child(carte)
	carte.titre_cle = "PAGE_CLASSEMENT"
	carte.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_onglets = preload("res://ui/composants/onglets.tscn").instantiate()
	_onglets.style = Onglets.Style.SEGMENT
	_onglets.cles = PackedStringArray(["PAGE_MONDIAL", "PAGE_AMIS", "PAGE_MOI"])
	_onglets.onglet_change.connect(_sur_onglet)
	carte.ajouter(_onglets)
	_compte = Label.new()
	_compte.theme_type_variation = &"Discret"
	_compte.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_compte.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	carte.ajouter(_compte)
	var defilement := ScrollContainer.new()
	defilement.size_flags_vertical = Control.SIZE_EXPAND_FILL
	defilement.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	defilement.custom_minimum_size = Vector2(0, 300)
	carte.ajouter(defilement)
	var contenu := VBoxContainer.new()
	contenu.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	contenu.add_theme_constant_override("separation", 6)
	defilement.add_child(contenu)
	_statut = Label.new()
	_statut.theme_type_variation = &"Secondaire"
	_statut.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_statut.visible = false
	contenu.add_child(_statut)
	_liste = VBoxContainer.new()
	_liste.add_theme_constant_override("separation", 4)
	contenu.add_child(_liste)
	return carte


func _sur_onglet(index: int) -> void:
	_vider()
	_compte.text = ""
	match index:
		0:
			_message("PAGE_CLASSEMENT_CHARGEMENT")
			_classement.charger(cle)
		1:
			_message("PAGE_AMIS_CONNEXION")
		2:
			_afficher_local()


func _vider() -> void:
	for ligne in _liste.get_children():
		_liste.remove_child(ligne)
		ligne.queue_free()
	_statut.visible = false


func _message(cle_texte: String) -> void:
	_statut.text = cle_texte
	_statut.visible = true


func _sur_classement(resultat: Dictionary) -> void:
	_dernier_resultat = resultat
	if _onglets.index != 0:
		return
	_vider()
	match resultat.get("etat", ""):
		"ok":
			var entrees: Array = resultat["entrees"]
			if entrees.is_empty():
				_message("PAGE_CLASSEMENT_VIDE")
				return
			_compte.text = tr("PAGE_JOUEURS").format({"n": resultat["total"]})
			_meilleur.text = CataloguePistes.formater_temps(int(entrees[0]["pas"]))
			for entree in entrees:
				_liste.add_child(_ligne(entree))
		"sans_identifiant":
			_message("PAGE_CLASSEMENT_SANS_IDENTIFIANT")
		_:
			_message("PAGE_CLASSEMENT_HORS_LIGNE")


## L'onglet « Moi » : le record local (et la dernière course), lus dans `user://replays/<clé>/`.
func _afficher_local() -> void:
	var entrees: Array[Dictionary] = []
	if _record_pas > 0:
		entrees.append({"rang": 1, "pseudo": tr("PAGE_MON_RECORD"), "pays": "", "pas": _record_pas, "date": "", "manette": false})
	var derniere := CataloguePistes.replay_valide(cle, "derniere")
	if not derniere.is_empty() and int(derniere["pas_arrivee"]) != _record_pas:
		entrees.append({"rang": 2, "pseudo": tr("PAGE_DERNIERE_COURSE"), "pays": "", "pas": int(derniere["pas_arrivee"]), "date": "", "manette": false})
	if entrees.is_empty():
		_message("PAGE_AUCUN_RECORD")
		return
	for entree in entrees:
		_liste.add_child(_ligne(entree))


func _ligne(entree: Dictionary) -> Control:
	var rangee := PanelContainer.new()
	var s := StyleBoxFlat.new()
	s.bg_color = Color(1, 1, 1, 0.04)
	s.content_margin_left = 10
	s.content_margin_right = 12
	s.content_margin_top = 6
	s.content_margin_bottom = 6
	rangee.add_theme_stylebox_override("panel", s)
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", 12)
	rangee.add_child(ligne)
	var rang := PanelContainer.new()
	var sr := StyleBoxFlat.new()
	sr.bg_color = Couleurs.TEXTE
	sr.set_corner_radius_all(2)
	sr.content_margin_left = 0
	sr.content_margin_right = 0
	rang.add_theme_stylebox_override("panel", sr)
	rang.custom_minimum_size = Vector2(28, 28)
	rang.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var numero := Label.new()
	numero.text = str(entree["rang"])
	numero.theme_type_variation = &"Valeur"
	numero.add_theme_font_size_override("font_size", 18)
	numero.add_theme_color_override("font_color", Couleurs.TEXTE_SUR_CLAIR)
	numero.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	numero.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	numero.size_flags_vertical = Control.SIZE_EXPAND_FILL
	rang.add_child(numero)
	ligne.add_child(rang)
	if String(entree["pays"]) != "":
		var pays := Label.new()
		pays.text = entree["pays"]
		pays.theme_type_variation = &"Discret"
		pays.add_theme_font_size_override("font_size", 13)
		pays.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		ligne.add_child(pays)
	var nom := Label.new()
	nom.text = String(entree["pseudo"]).to_upper()
	nom.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	nom.theme_type_variation = &"Valeur"
	nom.add_theme_font_size_override("font_size", 20)
	nom.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	nom.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	ligne.add_child(nom)
	if entree["manette"]:
		var manette := Label.new()
		manette.text = "PAGE_MANETTE"
		manette.theme_type_variation = &"Discret"
		manette.add_theme_font_size_override("font_size", 12)
		manette.uppercase = true
		ligne.add_child(manette)
	var droite := VBoxContainer.new()
	droite.add_theme_constant_override("separation", -2)
	ligne.add_child(droite)
	var temps := Label.new()
	temps.text = CataloguePistes.formater_temps(int(entree["pas"]))
	temps.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	temps.theme_type_variation = &"Meilleur" if int(entree["rang"]) == 1 else &"Valeur"
	temps.add_theme_font_size_override("font_size", 22)
	temps.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	droite.add_child(temps)
	if String(entree["date"]) != "":
		var date := Label.new()
		date.text = entree["date"]
		date.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		date.theme_type_variation = &"Discret"
		date.add_theme_font_size_override("font_size", 12)
		date.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		droite.add_child(date)
	return rangee
