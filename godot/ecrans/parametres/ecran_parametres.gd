extends Control
## Écran des paramètres de la V3.0 (fiches 21 et 22 de docs/GODOT-INTERFACE.md) : une barre en haut (fermer,
## titre, réinitialiser, appliquer), les sections à gauche (Langue, Jouabilité, Graphismes, Audio, Joueurs, Commandes
## clavier, Commandes manette) et, dans un grand panneau, toutes les sections l'une sous l'autre.
##
## Les changements s'appliquent tout de suite (essai) et ne sont écrits qu'avec « Appliquer » ; Échap / B / la croix
## abandonnent (avec confirmation s'il y a des changements). Réassignation : clic sur une touche ou un bouton, puis
## appui sur la nouvelle ; une touche déjà prise est échangée avec l'autre action (et signalée).
## Ouvert par : Ecrans.ouvrir("res://ecrans/parametres/parametres.tscn", {"section": 0..6}).

const SceneBarre := preload("res://ui/composants/barre_haut.tscn")
const SceneCarte := preload("res://ui/composants/carte.tscn")
const SceneAide := preload("res://ui/composants/aide_touches.tscn")

const SECTIONS := ["PARAM_S_LANGUE", "PARAM_S_JOUABILITE", "PARAM_S_GRAPHISMES", "PARAM_S_AUDIO", "PARAM_S_JOUEURS", "PARAM_S_CLAVIER", "PARAM_S_MANETTE"]
const DELAI_ATTENTE := 6.0

var _section_demandee := 0
var _initial: Dictionary
var _noeuds_sections: Array[Control] = []
var _boutons_nav: Array[BoutonGoofy] = []
var _defilement: ScrollContainer
var _rafraichisseurs: Array[Callable] = []
var _attente := {}   # { action, indice, bouton, fin }
var _boutons_commandes := {}   # "action:indice" -> Button
var _etat_manette: Label
var _delai_manette := 0.0
var _nav_forcee := -1
var _quitte := false
var _barre: BarreHaut


func preparer(donnees: Dictionary) -> void:
	_section_demandee = int(donnees.get("section", 0))


func _ready() -> void:
	if AideCapture.relancer_par_ecrans(self):
		return
	_initial = Parametres.instantane()
	_construire()
	Parametres.change.connect(func(_c: String, _v: Variant) -> void: _rafraichir())
	Parametres.commandes_changees.connect(_rafraichir)
	Langue.langue_changee.connect(func(_c: String) -> void: _rafraichir())
	Peripherique.peripherique_change.connect(func(_m: int) -> void: _rafraichir())
	_rafraichir()
	AideCapture.appliquer(self)
	var section := _section_demandee
	if OS.get_environment("GOOFY_SECTION") != "":
		section = int(OS.get_environment("GOOFY_SECTION"))
	if section > 0:
		_aller_a_apres_mise_en_page(section)


func premier_focus() -> Control:
	return _boutons_nav[clampi(_section_demandee, 0, _boutons_nav.size() - 1)]


# --- Construction ---------------------------------------------------------------------------------------------------

func _construire() -> void:
	var fond := ColorRect.new()
	fond.color = Couleurs.ENCRE_950
	fond.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(fond)
	var colonne := VBoxContainer.new()
	colonne.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	colonne.add_theme_constant_override("separation", 0)
	add_child(colonne)

	_barre = SceneBarre.instantiate()
	_barre.titre_cle = "PARAM_TITRE"
	_barre.retour_auto = false
	_barre.retour_demande.connect(_quitter)
	colonne.add_child(_barre)
	var retour := _barre.find_child("Retour", true, false) as BoutonGoofy
	if retour != null:
		retour.icone_nom = "close"
	var reinit := _bouton("REINITIALISER")
	reinit.pressed.connect(_reinitialiser)
	_barre.actions().add_child(reinit)
	var appliquer := _bouton("APPLIQUER", BoutonGoofy.Variante.PRINCIPAL)
	appliquer.pressed.connect(_appliquer)
	_barre.actions().add_child(appliquer)

	var marge := MarginContainer.new()
	marge.size_flags_vertical = Control.SIZE_EXPAND_FILL
	marge.add_theme_constant_override("margin_left", 48)
	marge.add_theme_constant_override("margin_right", 48)
	marge.add_theme_constant_override("margin_top", 32)
	marge.add_theme_constant_override("margin_bottom", 48)
	colonne.add_child(marge)
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", 32)
	marge.add_child(ligne)

	var nav := VBoxContainer.new()
	nav.custom_minimum_size.x = 320
	nav.add_theme_constant_override("separation", 4)
	ligne.add_child(nav)
	var groupe := ButtonGroup.new()
	for i in SECTIONS.size():
		var b := _bouton(SECTIONS[i], BoutonGoofy.Variante.NAVIGATION)
		b.toggle_mode = true
		b.button_group = groupe
		b.button_pressed = i == 0
		b.pressed.connect(_aller_a.bind(i, true))
		b.focus_entered.connect(_nav_focus.bind(i))
		nav.add_child(b)
		_boutons_nav.append(b)

	var carte: Carte = SceneCarte.instantiate()
	carte.style = Carte.Style.VERRE
	carte.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	carte.size_flags_vertical = Control.SIZE_EXPAND_FILL
	ligne.add_child(carte)
	_defilement = ScrollContainer.new()
	_defilement.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_defilement.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_defilement.follow_focus = true
	carte.ajouter(_defilement)
	var contenu := VBoxContainer.new()
	contenu.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	contenu.add_theme_constant_override("separation", 6)
	_defilement.add_child(contenu)
	_defilement.get_v_scroll_bar().value_changed.connect(_sur_defilement)

	_section_langue(_nouvelle_section(contenu, 0))
	_section_jouabilite(_nouvelle_section(contenu, 1))
	_section_graphismes(_nouvelle_section(contenu, 2))
	_section_audio(_nouvelle_section(contenu, 3))
	_section_joueurs(_nouvelle_section(contenu, 4))
	_section_clavier(_nouvelle_section(contenu, 5))
	_section_manette(_nouvelle_section(contenu, 6))
	var espace := Control.new()
	espace.custom_minimum_size.y = 520
	contenu.add_child(espace)

	var aide: AideTouches = SceneAide.instantiate()
	aide.entrees = PackedStringArray(["ui_accept:AIDE_VALIDER", "ui_cancel:AIDE_RETOUR", "onglet_precedent/onglet_suivant:AIDE_ONGLET"])
	aide.set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM)
	aide.grow_horizontal = Control.GROW_DIRECTION_BOTH
	aide.grow_vertical = Control.GROW_DIRECTION_BEGIN
	aide.offset_bottom = -10
	add_child(aide)


func _bouton(cle: String, variante: BoutonGoofy.Variante = BoutonGoofy.Variante.SECONDAIRE, icone := "") -> BoutonGoofy:
	var b := BoutonGoofy.new()
	b.cle = cle
	b.variante = variante
	b.icone_nom = icone
	return b


func _nouvelle_section(parent: Control, i: int) -> VBoxContainer:
	var section := VBoxContainer.new()
	section.add_theme_constant_override("separation", 0)
	parent.add_child(section)
	var espace_haut := Control.new()
	espace_haut.custom_minimum_size.y = 28
	section.add_child(espace_haut)
	var titre := Label.new()
	titre.text = SECTIONS[i]
	titre.theme_type_variation = &"TitreSection"
	titre.uppercase = true
	section.add_child(titre)
	var espace_bas := Control.new()
	espace_bas.custom_minimum_size.y = 8
	section.add_child(espace_bas)
	_noeuds_sections.append(section)
	return section


## Une ligne de réglage : le libellé à gauche, le contrôle à droite, un filet dessous.
func _ligne(section: Control, cle: String, controle: Control) -> HBoxContainer:
	var ligne := HBoxContainer.new()
	ligne.custom_minimum_size.y = 70
	var etiquette := Label.new()
	etiquette.text = cle
	etiquette.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	etiquette.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	ligne.add_child(etiquette)
	controle.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	ligne.add_child(controle)
	section.add_child(ligne)
	section.add_child(HSeparator.new())
	return ligne


## Choix segmenté (cadre sombre, l'option choisie est blanche). `cles` : textes ou clés de traduction.
func _segment(cles: Array, rappel: Callable, majuscules := false, etire := false) -> PanelContainer:
	var cadre := PanelContainer.new()
	cadre.theme_type_variation = &"CadreSegment"
	var rangee := HBoxContainer.new()
	rangee.add_theme_constant_override("separation", 3)
	cadre.add_child(rangee)
	for i in cles.size():
		var b := BoutonGoofy.new()
		b.variante = BoutonGoofy.Variante.SEGMENT
		b.cle = cles[i]
		b.majuscules = majuscules
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL if etire else Control.SIZE_FILL
		b.pressed.connect(rappel.bind(i))
		rangee.add_child(b)
	cadre.set_meta("rangee", rangee)
	return cadre


func _marquer_segment(cadre: Control, index: int) -> void:
	var rangee: HBoxContainer = cadre.get_meta("rangee")
	for i in rangee.get_child_count():
		(rangee.get_child(i) as Button).set_pressed_no_signal(i == index)


## Segment lié à un réglage : `valeurs[i]` est la valeur du réglage pour le choix i.
func _ligne_choix(section: Control, cle_libelle: String, param: String, cles: Array, valeurs: Array, majuscules := false) -> void:
	var cadre := _segment(cles, func(i: int) -> void:
		Parametres.definir(param, valeurs[i], false)
		_rafraichir(), majuscules)
	_ligne(section, cle_libelle, cadre)
	_rafraichisseurs.append(func() -> void: _marquer_segment(cadre, valeurs.find(Parametres.valeur(param))))


func _ligne_bool(section: Control, cle_libelle: String, param: String) -> void:
	_ligne_choix(section, cle_libelle, param, ["PARAM_DESACTIVE", "PARAM_ACTIVE"], [false, true])


func _ligne_curseur(section: Control, cle_libelle: String, param: String, suffixe := " %") -> void:
	var boite := HBoxContainer.new()
	boite.add_theme_constant_override("separation", 14)
	var curseur := HSlider.new()
	curseur.min_value = Parametres.DEFINITIONS[param][1]
	curseur.max_value = Parametres.DEFINITIONS[param][2]
	curseur.step = 1
	curseur.custom_minimum_size = Vector2(320, 32)
	curseur.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	boite.add_child(curseur)
	var valeur := Label.new()
	valeur.theme_type_variation = &"Secondaire"
	valeur.custom_minimum_size.x = 64
	valeur.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	valeur.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	boite.add_child(valeur)
	curseur.value_changed.connect(func(v: float) -> void:
		Parametres.definir(param, int(v), false)
		valeur.text = "%d%s" % [int(v), suffixe])
	_ligne(section, cle_libelle, boite)
	_rafraichisseurs.append(func() -> void:
		curseur.set_value_no_signal(Parametres.valeur(param))
		valeur.text = "%d%s" % [Parametres.valeur(param), suffixe])


# --- Sections -------------------------------------------------------------------------------------------------------

func _section_langue(section: VBoxContainer) -> void:
	var cadre := _segment(["LANGUE_FR", "LANGUE_EN"], func(i: int) -> void:
		Parametres.definir("langue", Langue.LANGUES[i], false)
		_rafraichir(), true, true)
	cadre.custom_minimum_size.x = 600
	cadre.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var marge := MarginContainer.new()
	marge.add_theme_constant_override("margin_top", 14)
	marge.add_theme_constant_override("margin_bottom", 14)
	marge.add_theme_constant_override("margin_left", 16)
	marge.add_theme_constant_override("margin_right", 16)
	marge.add_child(cadre)
	section.add_child(marge)
	_rafraichisseurs.append(func() -> void: _marquer_segment(cadre, Langue.LANGUES.find(Langue.courante())))


func _section_jouabilite(section: VBoxContainer) -> void:
	_ligne_choix(section, "PARAM_UNITES", "unite_vitesse", ["PARAM_METRIQUE", "PARAM_IMPERIAL"], ["kmh", "mph"])
	_ligne_bool(section, "PARAM_FANTOME", "fantome_par_defaut")
	_ligne_choix(section, "PARAM_CAMERA", "camera_par_defaut", ["PARAM_CAM_0", "PARAM_CAM_1", "PARAM_CAM_2", "PARAM_CAM_3"], [0, 1, 2, 3])


func _section_graphismes(section: VBoxContainer) -> void:
	_ligne_choix(section, "PARAM_AFFICHAGE", "plein_ecran", ["PARAM_FENETRE", "PARAM_PLEIN_ECRAN"], [false, true])
	_ligne_bool(section, "PARAM_VSYNC", "vsync")
	_ligne_choix(section, "PARAM_LIMITE", "limite_images", ["PARAM_ILLIMITEE", "30", "60", "120", "144", "240"], Parametres.LIMITES_IMAGES)
	_ligne_choix(section, "PARAM_QUALITE", "qualite", ["PARAM_Q_BASSE", "PARAM_Q_MOYENNE", "PARAM_Q_HAUTE"], ["basse", "moyenne", "haute"])
	_ligne_choix(section, "PARAM_OMBRES", "ombres", ["PARAM_OMBRES_0", "PARAM_OMBRES_1", "PARAM_OMBRES_2"], [0, 1, 2])
	_ligne_choix(section, "PARAM_AA", "anticrenelage", ["PARAM_AA_0", "2x", "4x", "8x"], [0, 1, 2, 3])
	_ligne_curseur(section, "PARAM_ECHELLE", "echelle_rendu")
	_ligne_bool(section, "PARAM_FPS", "afficher_fps")


func _section_audio(section: VBoxContainer) -> void:
	_ligne_curseur(section, "PARAM_VOL_GENERAL", "volume_general")
	_ligne_curseur(section, "PARAM_VOL_MUSIQUE", "volume_musique")
	_ligne_curseur(section, "PARAM_VOL_EFFETS", "volume_effets")
	_ligne_curseur(section, "PARAM_VOL_MOTEUR", "volume_moteur")


func _section_joueurs(section: VBoxContainer) -> void:
	_ligne_bool(section, "PARAM_J_UI", "joueurs_ui")
	_ligne_bool(section, "PARAM_J_NOM", "joueurs_nom")
	_ligne_bool(section, "PARAM_J_TEMPS", "joueurs_temps")
	_ligne_curseur(section, "PARAM_J_OPACITE", "joueurs_opacite")


func _section_clavier(section: VBoxContainer) -> void:
	var note := Label.new()
	note.text = "PARAM_CLAVIER_NOTE"
	note.theme_type_variation = &"Secondaire"
	note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	note.custom_minimum_size.y = 56
	section.add_child(note)
	section.add_child(HSeparator.new())
	for action in Parametres.ACTIONS:
		var boite := HBoxContainer.new()
		boite.add_theme_constant_override("separation", 8)
		for indice in 2:
			boite.add_child(_bouton_commande(action, indice))
		_ligne(section, "PARAM_CMD_" + String(action).to_upper(), boite)
	var reinit := _bouton("REINITIALISER")
	reinit.pressed.connect(func() -> void:
		_annuler_attente()
		Parametres.reinitialiser_type(false))
	_ligne(section, "PARAM_CLAVIER_DEFAUT", reinit)


func _section_manette(section: VBoxContainer) -> void:
	_etat_manette = Label.new()
	_etat_manette.theme_type_variation = &"Secondaire"
	_etat_manette.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	_etat_manette.custom_minimum_size.y = 56
	_etat_manette.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	section.add_child(_etat_manette)
	section.add_child(HSeparator.new())
	var sous := Label.new()
	sous.text = "MANETTE_COURSE"
	sous.theme_type_variation = &"SurTitre"
	sous.uppercase = true
	sous.custom_minimum_size.y = 40
	sous.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	section.add_child(sous)
	var tourner := _bouton("MANETTE_STICK")
	tourner.disabled = true
	tourner.custom_minimum_size.x = 190
	_ligne(section, "MANETTE_TOURNER", tourner)
	for action in Parametres.ACTIONS_MANETTE:
		_ligne(section, "PARAM_CMD_" + String(action).to_upper(), _bouton_commande(action, 2))
	var sens := Label.new()
	sens.text = "MANETTE_SENSIBILITE"
	sens.theme_type_variation = &"SurTitre"
	sens.uppercase = true
	sens.custom_minimum_size.y = 56
	sens.vertical_alignment = VERTICAL_ALIGNMENT_BOTTOM
	section.add_child(sens)
	_ligne_curseur(section, "MANETTE_ZONE", "zone_morte_stick")
	_ligne_curseur(section, "MANETTE_SEUIL", "seuil_gachettes")
	var reinit := _bouton("REINITIALISER")
	reinit.pressed.connect(func() -> void:
		_annuler_attente()
		Parametres.reinitialiser_type(true))
	_ligne(section, "MANETTE_DEFAUT", reinit)


func _bouton_commande(action: String, indice: int) -> BoutonGoofy:
	var b := BoutonGoofy.new()
	b.variante = BoutonGoofy.Variante.SECONDAIRE
	b.custom_minimum_size.x = 150 if indice < 2 else 190
	b.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	b.pressed.connect(_demander.bind(action, indice, b))
	_boutons_commandes["%s:%d" % [action, indice]] = b
	return b


# --- Navigation entre sections --------------------------------------------------------------------------------------

func _aller_a(i: int, doucement: bool) -> void:
	if i < 0 or i >= _noeuds_sections.size():
		return
	_marquer_nav(i)
	_nav_forcee = i
	var cible := int(_noeuds_sections[i].position.y)
	if doucement:
		var tween := create_tween().set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
		tween.tween_property(_defilement, "scroll_vertical", cible, 0.2)
		tween.tween_callback(func() -> void: _nav_forcee = -1)
	else:
		_defilement.scroll_vertical = cible
		_nav_forcee = -1


func _nav_focus(i: int) -> void:
	if not Peripherique.souris_en_dernier and _boutons_nav[i].button_pressed == false:
		_aller_a(i, true)


## Le bouton de section de gauche suit la section qui est en haut du panneau.
func _sur_defilement(valeur: float) -> void:
	if _nav_forcee >= 0 or _noeuds_sections.is_empty():
		return
	var courante := 0
	for i in _noeuds_sections.size():
		if _noeuds_sections[i].position.y <= valeur + 40.0:
			courante = i
	_marquer_nav(courante)


func _unhandled_input(evenement: InputEvent) -> void:
	if not is_visible_in_tree() or not _attente.is_empty() or Ecrans.modale_ouverte():
		return
	var pas := 0
	if evenement.is_action_pressed("onglet_precedent"):
		pas = -1
	elif evenement.is_action_pressed("onglet_suivant"):
		pas = 1
	if pas == 0:
		return
	get_viewport().set_input_as_handled()
	var courante := 0
	for i in _boutons_nav.size():
		if _boutons_nav[i].button_pressed:
			courante = i
	_aller_a(clampi(courante + pas, 0, SECTIONS.size() - 1), true)


# --- Réassignation --------------------------------------------------------------------------------------------------

func _demander(action: String, indice: int, bouton: BoutonGoofy) -> void:
	if not _attente.is_empty() and _attente["bouton"] == bouton:
		_annuler_attente()
		return
	_annuler_attente()
	_attente = {"action": action, "indice": indice, "bouton": bouton, "fin": Time.get_ticks_msec() / 1000.0 + DELAI_ATTENTE}
	if indice < 2:
		bouton.text = tr("PARAM_APPUIE_TOUCHE")
	else:
		bouton.text = tr("MANETTE_APPUIE") if not Input.get_connected_joypads().is_empty() else tr("MANETTE_BRANCHE")
	bouton.add_theme_color_override("font_color", Couleurs.ACCENT_CLAIR)


func _annuler_attente() -> void:
	if _attente.is_empty():
		return
	(_attente["bouton"] as Button).remove_theme_color_override("font_color")
	_attente = {}
	_rafraichir()


func _input(evenement: InputEvent) -> void:
	if _attente.is_empty():
		return
	var indice: int = _attente["indice"]
	var nouveau: InputEvent = null
	if indice < 2 and evenement is InputEventKey and evenement.pressed and not evenement.echo:
		var code: Key = evenement.physical_keycode if evenement.physical_keycode != KEY_NONE else evenement.keycode
		if code == KEY_ESCAPE:
			get_viewport().set_input_as_handled()
			_annuler_attente()
			return
		if code in [KEY_SHIFT, KEY_CTRL, KEY_ALT, KEY_META, KEY_CAPSLOCK, KEY_NONE]:
			return
		var touche := InputEventKey.new()
		touche.physical_keycode = code
		touche.ctrl_pressed = evenement.ctrl_pressed
		nouveau = touche
	elif indice == 2 and evenement is InputEventJoypadButton and evenement.pressed:
		var bouton := InputEventJoypadButton.new()
		bouton.button_index = evenement.button_index
		nouveau = bouton
	elif indice == 2 and evenement is InputEventJoypadMotion and evenement.axis >= JOY_AXIS_TRIGGER_LEFT and evenement.axis_value > 0.6:
		var gachette := InputEventJoypadMotion.new()
		gachette.axis = evenement.axis
		gachette.axis_value = 1.0
		nouveau = gachette
	elif indice == 2 and evenement is InputEventKey and evenement.pressed and evenement.keycode == KEY_ESCAPE:
		get_viewport().set_input_as_handled()
		_annuler_attente()
		return
	if nouveau == null:
		return
	get_viewport().set_input_as_handled()
	var action: String = _attente["action"]
	_annuler_attente()
	var conflit := Parametres.assigner(action, indice, nouveau)
	if conflit != "":
		Ecrans.notifier(tr("PARAM_CONFLIT") % [tr("PARAM_CMD_" + action.to_upper()), tr("PARAM_CMD_" + conflit.to_upper())], Toast.Type.ALERTE)


# --- Affichage des valeurs ------------------------------------------------------------------------------------------

func _rafraichir() -> void:
	for f in _rafraichisseurs:
		f.call()
	for cle in _boutons_commandes:
		var b: BoutonGoofy = _boutons_commandes[cle]
		if not _attente.is_empty() and _attente["bouton"] == b:
			continue
		var morceaux := (cle as String).split(":")
		var e := Parametres.evenements(morceaux[0])
		var indice := int(morceaux[1])
		var evt: InputEvent = e["manette"] if indice == 2 else (e["clavier"][indice] if indice < e["clavier"].size() else null)
		b.text = nom_evenement(evt)
	_mettre_a_jour_etat_manette()


func _process(delta: float) -> void:
	if not _attente.is_empty() and Time.get_ticks_msec() / 1000.0 > _attente["fin"]:
		_annuler_attente()
	_delai_manette -= delta
	if _delai_manette <= 0.0:
		_delai_manette = 0.5
		_mettre_a_jour_etat_manette()


func _mettre_a_jour_etat_manette() -> void:
	if _etat_manette == null:
		return
	var manettes := Input.get_connected_joypads()
	if manettes.is_empty():
		_etat_manette.text = tr("MANETTE_AUCUNE")
	else:
		var nom := Input.get_joy_name(manettes[0])
		var parenthese := nom.find(" (")
		_etat_manette.text = tr("MANETTE_CONNECTEE") + (nom.substr(0, parenthese) if parenthese > 0 else nom)


## Nom court d'une touche ou d'un bouton, en capitales (« W », « ↑ », « RT », « A »), « — » si vide.
static func nom_evenement(e: InputEvent) -> String:
	if e == null:
		return "—"
	if e is InputEventKey:
		var code: Key = e.physical_keycode if e.physical_keycode != KEY_NONE else e.keycode
		var t := ""
		match code:
			KEY_UP: t = "↑"
			KEY_DOWN: t = "↓"
			KEY_LEFT: t = "←"
			KEY_RIGHT: t = "→"
			KEY_SPACE: t = "Espace"
			KEY_ESCAPE: t = "Échap"
			KEY_ENTER, KEY_KP_ENTER: t = "Entrée"
			_:
				t = OS.get_keycode_string(code) if DisplayServer.get_name() == "headless" else OS.get_keycode_string(DisplayServer.keyboard_get_keycode_from_physical(code))
				if t == "":
					t = OS.get_keycode_string(code)
		if e.ctrl_pressed:
			t = "Ctrl+" + t
		return t.to_upper()
	var ps: bool = Peripherique.est_playstation()
	if e is InputEventJoypadButton:
		var noms: Array = Peripherique.BOUTONS_PLAYSTATION if ps else Peripherique.BOUTONS_XBOX
		return str(noms[e.button_index]) if e.button_index < noms.size() else "B%d" % e.button_index
	if e is InputEventJoypadMotion:
		if e.axis == JOY_AXIS_TRIGGER_LEFT:
			return "L2" if ps else "LT"
		if e.axis == JOY_AXIS_TRIGGER_RIGHT:
			return "R2" if ps else "RT"
		return "AXE %d" % e.axis
	return "—"


# --- Barre du haut --------------------------------------------------------------------------------------------------

func _reinitialiser() -> void:
	_annuler_attente()
	Parametres.reinitialiser(true, false)
	_rafraichir()


func _appliquer() -> void:
	if _quitte:
		return
	_quitte = true
	_annuler_attente()
	Parametres.sauver()
	Ecrans.notifier("PARAM_ENREGISTRE", Toast.Type.BON, 2.0)
	Ecrans.retour()


func _modifie() -> bool:
	return Parametres.instantane() != _initial


func _quitter() -> void:
	if _quitte:
		return
	if _modifie():
		_quitte = true
		var abandonner: bool = await Ecrans.confirmer("PARAM_ABANDONNER_QUESTION", "PARAM_ABANDONNER", "ANNULER", true)
		_quitte = false
		if not abandonner:
			return
		Parametres.restaurer(_initial)
	_quitte = true
	Ecrans.retour()


## Échap / B : annule l'attente d'une touche ; depuis un réglage, revient d'abord aux sections de gauche ; sinon quitte.
func gerer_retour() -> bool:
	if not _attente.is_empty():
		_annuler_attente()
		return true
	var focus := get_viewport().gui_get_focus_owner()
	if focus != null and _defilement.is_ancestor_of(focus):
		for i in _boutons_nav.size():
			if _boutons_nav[i].button_pressed:
				_boutons_nav[i].grab_focus()
		return true
	_quitter.call_deferred()
	return true


func _marquer_nav(i: int) -> void:
	for k in _boutons_nav.size():
		_boutons_nav[k].set_pressed_no_signal(k == i)


## Le panneau n'a pas de mise en page avant la deuxième image : on attend pour connaître la place des sections.
func _aller_a_apres_mise_en_page(i: int) -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	_aller_a(i, false)
