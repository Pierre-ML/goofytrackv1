extends Node
## Autoload « Parametres » : réglages persistants de GoofyTrack et leur application.
##
## Fichier : user://parametres.cfg, sections [parametres] (réglages), [commandes] (touches et boutons réassignés) ;
## la section [interface] (langue) appartient à `Langue` et n'est jamais touchée.
##
## API :
##   Parametres.valeur(cle) -> Variant         valeur courante (« unite_vitesse » "kmh"/"mph", « fantome_par_defaut » bool,
##                                             « camera_par_defaut » int 0..3 : Poursuite, Large, Embarquée, TV)
##   Parametres.definir(cle, v, sauver := true)  valide, applique, émet `change` ; sauver = false : essai sans écrire
##   Parametres.defaut(cle), Parametres.reinitialiser(avec_commandes := true), Parametres.sauver()
##   Parametres.instantane() / restaurer(instantane)   pour annuler des essais
##   Parametres.evenements(action) / assigner(action, indice, evenement) / reinitialiser_commandes()
##   signal change(cle, valeur), commandes_changees
## Clés : voir DEFINITIONS (volumes, plein écran, vsync, limite d'images, ombres, anticrénelage, échelle de rendu,
## affichage des FPS, interface des joueurs, zone morte du stick, seuil des gâchettes...).

signal change(cle: String, valeur: Variant)
signal commandes_changees

const FICHIER := "user://parametres.cfg"
const SECTION := "parametres"
const SECTION_COMMANDES := "commandes"
const BUS := {"volume_general": "Master", "volume_musique": "Musique", "volume_effets": "Effets", "volume_moteur": "Moteur"}
const LIMITES_IMAGES := [0, 30, 60, 120, 144, 240]
const MSAA := [Viewport.MSAA_DISABLED, Viewport.MSAA_2X, Viewport.MSAA_4X, Viewport.MSAA_8X]
## Actions de la conduite réassignables (ordre d'affichage). `pad` : l'action a un bouton de manette modifiable.
const ACTIONS := ["haut", "bas", "gauche", "droite", "reapparaitre", "recommencer", "camera", "pause", "menu", "fantome", "solide", "revoir"]
const ACTIONS_MANETTE := ["haut", "bas", "reapparaitre", "recommencer", "camera", "pause", "menu"]
const QUALITES := {
	"basse": {"ombres": 0, "anticrenelage": 0, "echelle_rendu": 70},
	"moyenne": {"ombres": 1, "anticrenelage": 1, "echelle_rendu": 100},
	"haute": {"ombres": 2, "anticrenelage": 2, "echelle_rendu": 100},
}

## cle -> [défaut, min, max] pour les entiers ; défaut seul pour les autres.
const DEFINITIONS := {
	"unite_vitesse": ["kmh"],
	"fantome_par_defaut": [true],
	"camera_par_defaut": [0, 0, 3],
	"plein_ecran": [false],
	"vsync": [true],
	"limite_images": [0, 0, 240],
	"ombres": [1, 0, 2],
	"anticrenelage": [1, 0, 3],
	"echelle_rendu": [100, 50, 100],
	"afficher_fps": [false],
	"volume_general": [100, 0, 100],
	"volume_musique": [80, 0, 100],
	"volume_effets": [100, 0, 100],
	"volume_moteur": [100, 0, 100],
	"joueurs_ui": [true],
	"joueurs_nom": [true],
	"joueurs_temps": [true],
	"joueurs_opacite": [100, 0, 100],
	"zone_morte_stick": [25, 5, 60],
	"seuil_gachettes": [30, 5, 90],
}

var _valeurs := {}
var _defauts_commandes := {}   # action -> Array[InputEvent]
var _fps: Label


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	var actions = load("res://scripts/course/actions.gd")
	if actions != null:
		actions.enregistrer()
	for cle in DEFINITIONS:
		_valeurs[cle] = DEFINITIONS[cle][0]
	for action in ACTIONS:
		if InputMap.has_action(action):
			_defauts_commandes[action] = InputMap.action_get_events(action).duplicate()
	_assurer_bus()
	_charger()
	get_tree().node_added.connect(_sur_noeud)
	Input.joy_connection_changed.connect(_sur_manette)
	appliquer_tout()


func _process(_dt: float) -> void:
	if _fps != null and _fps.visible:
		_fps.text = "%d FPS" % Engine.get_frames_per_second()


# --- Lecture, écriture ----------------------------------------------------------------------------------------------

func valeur(cle: String) -> Variant:
	if cle == "langue":
		return Langue.courante()
	if cle == "qualite":
		return _qualite()
	return _valeurs.get(cle)


func defaut(cle: String) -> Variant:
	return DEFINITIONS[cle][0] if DEFINITIONS.has(cle) else null


func definir(cle: String, v: Variant, sauver_fichier: bool = true) -> void:
	if cle == "langue":
		Langue.changer(String(v), false)
		change.emit(cle, Langue.courante())
		if sauver_fichier:
			sauver()
		return
	if cle == "qualite":
		if QUALITES.has(v):
			for sous in QUALITES[v]:
				definir(sous, QUALITES[v][sous], false)
			if sauver_fichier:
				sauver()
		return
	if not DEFINITIONS.has(cle):
		push_warning("Parametres : clé inconnue : %s" % cle)
		return
	var nouveau: Variant = _valider(cle, v)
	if nouveau == _valeurs[cle]:
		return
	_valeurs[cle] = nouveau
	_appliquer(cle)
	change.emit(cle, nouveau)
	if sauver_fichier:
		sauver()


func _valider(cle: String, v: Variant) -> Variant:
	var d: Array = DEFINITIONS[cle]
	if d[0] is bool:
		return bool(v)
	if d[0] is int:
		return clampi(int(v), d[1], d[2])
	if cle == "unite_vitesse":
		return "mph" if String(v) == "mph" else "kmh"
	return v


func _qualite() -> String:
	for nom in QUALITES:
		var ok := true
		for sous in QUALITES[nom]:
			if _valeurs[sous] != QUALITES[nom][sous]:
				ok = false
		if ok:
			return nom
	return "perso"


func reinitialiser(avec_commandes: bool = true, sauver_fichier: bool = true) -> void:
	for cle in DEFINITIONS:
		definir(cle, DEFINITIONS[cle][0], false)
	if avec_commandes:
		reinitialiser_commandes(false)
	if sauver_fichier:
		sauver()


func instantane() -> Dictionary:
	return {"valeurs": _valeurs.duplicate(), "langue": Langue.courante(), "commandes": _commandes_serialisees()}


func restaurer(inst: Dictionary) -> void:
	for cle in inst["valeurs"]:
		definir(cle, inst["valeurs"][cle], false)
	Langue.changer(inst["langue"], false)
	change.emit("langue", inst["langue"])
	_appliquer_commandes(inst["commandes"])


# --- Fichier --------------------------------------------------------------------------------------------------------

func _charger() -> void:
	var config := ConfigFile.new()
	if config.load(FICHIER) != OK:
		return
	for cle in DEFINITIONS:
		if config.has_section_key(SECTION, cle):
			_valeurs[cle] = _valider(cle, config.get_value(SECTION, cle))
	var commandes := {}
	if config.has_section(SECTION_COMMANDES):
		for action in config.get_section_keys(SECTION_COMMANDES):
			commandes[action] = Array(config.get_value(SECTION_COMMANDES, action))
	_appliquer_commandes(commandes)


func sauver() -> void:
	var config := ConfigFile.new()
	config.load(FICHIER) # garde [interface] et le reste
	for cle in DEFINITIONS:
		config.set_value(SECTION, cle, _valeurs[cle])
	config.set_value("interface", "langue", Langue.courante())
	if config.has_section(SECTION_COMMANDES):
		config.erase_section(SECTION_COMMANDES)
	var commandes := _commandes_serialisees()
	for action in commandes:
		config.set_value(SECTION_COMMANDES, action, commandes[action])
	config.save(FICHIER)


# --- Application ----------------------------------------------------------------------------------------------------

func appliquer_tout() -> void:
	for cle in DEFINITIONS:
		_appliquer(cle)


func _appliquer(cle: String) -> void:
	match cle:
		"plein_ecran":
			if DisplayServer.get_name() != "headless":
				DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN if _valeurs[cle] else DisplayServer.WINDOW_MODE_WINDOWED)
		"vsync":
			DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_ENABLED if _valeurs[cle] else DisplayServer.VSYNC_DISABLED)
		"limite_images":
			Engine.max_fps = _valeurs[cle]
		"ombres":
			_appliquer_ombres()
		"anticrenelage":
			get_viewport().msaa_3d = MSAA[_valeurs[cle]]
		"echelle_rendu":
			get_viewport().scaling_3d_scale = _valeurs[cle] / 100.0
		"afficher_fps":
			_appliquer_fps()
		"zone_morte_stick", "seuil_gachettes":
			_appliquer_zones()
		_:
			if BUS.has(cle):
				_appliquer_volume(cle)


func _assurer_bus() -> void:
	for nom in ["Musique", "Effets", "Moteur"]:
		if AudioServer.get_bus_index(nom) == -1:
			AudioServer.add_bus()
			var i := AudioServer.bus_count - 1
			AudioServer.set_bus_name(i, nom)
			AudioServer.set_bus_send(i, "Master")


func _appliquer_volume(cle: String) -> void:
	var i := AudioServer.get_bus_index(BUS[cle])
	if i == -1:
		return
	var lineaire: float = _valeurs[cle] / 100.0
	AudioServer.set_bus_mute(i, lineaire <= 0.0)
	AudioServer.set_bus_volume_db(i, linear_to_db(maxf(lineaire, 0.0001)))


func _appliquer_ombres() -> void:
	var niveau: int = _valeurs["ombres"]
	# Niveau 1 = réglages par défaut de Godot (atlas 4096, ombres douces basses) : un atlas plus petit ou des ombres
	# dures donnent de l'acné d'ombre (ondulations) sur les grandes pistes.
	RenderingServer.directional_shadow_atlas_set_size(4096, true)
	RenderingServer.directional_soft_shadow_filter_set_quality(RenderingServer.SHADOW_QUALITY_SOFT_LOW if niveau < 2 else RenderingServer.SHADOW_QUALITY_SOFT_MEDIUM)
	_parcourir_lumieres(get_tree().root)


func _parcourir_lumieres(noeud: Node) -> void:
	if noeud is DirectionalLight3D:
		_regler_lumiere(noeud)
	for enfant in noeud.get_children():
		_parcourir_lumieres(enfant)


func _regler_lumiere(lumiere: DirectionalLight3D) -> void:
	if not lumiere.has_meta("ombre_origine"):
		lumiere.set_meta("ombre_origine", lumiere.shadow_enabled)
	lumiere.shadow_enabled = bool(lumiere.get_meta("ombre_origine")) and _valeurs["ombres"] > 0


func _sur_noeud(noeud: Node) -> void:
	if noeud is DirectionalLight3D:
		_regler_lumiere.call_deferred(noeud)


func _appliquer_fps() -> void:
	if _fps == null:
		var couche := CanvasLayer.new()
		couche.layer = 100
		add_child(couche)
		_fps = Label.new()
		_fps.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		_fps.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_RIGHT, Control.PRESET_MODE_MINSIZE, 16)
		_fps.grow_horizontal = Control.GROW_DIRECTION_BEGIN
		_fps.grow_vertical = Control.GROW_DIRECTION_BEGIN
		_fps.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_fps.add_theme_color_override("font_color", Couleurs.TEXTE_PALE)
		couche.add_child(_fps)
	_fps.visible = _valeurs["afficher_fps"]


## Zone morte du stick (gauche, droite) et seuil des gâchettes (actions liées à un axe de gâchette).
func _appliquer_zones() -> void:
	for action in ACTIONS:
		if not InputMap.has_action(action):
			continue
		var zone := -1.0
		for e in InputMap.action_get_events(action):
			if e is InputEventJoypadMotion:
				zone = _valeurs["seuil_gachettes"] / 100.0 if e.axis >= JOY_AXIS_TRIGGER_LEFT else _valeurs["zone_morte_stick"] / 100.0
		if zone >= 0.0:
			InputMap.action_set_deadzone(action, zone)


# --- Commandes ------------------------------------------------------------------------------------------------------

## Événements de l'action : clavier (au plus 2) et manette (1 bouton ou gâchette).
func evenements(action: String) -> Dictionary:
	var clavier: Array = []
	var pad: InputEvent = null
	if InputMap.has_action(action):
		for e in InputMap.action_get_events(action):
			if e is InputEventKey:
				clavier.append(e)
			elif pad == null and (e is InputEventJoypadButton or (e is InputEventJoypadMotion and e.axis >= JOY_AXIS_TRIGGER_LEFT)):
				pad = e
	return {"clavier": clavier, "manette": pad}


## Assigne `evenement` à la case `indice` (0, 1 = clavier ; 2 = manette) de l'action. Si une autre action de la
## conduite l'avait, elle prend l'ancien événement (échange). Renvoie l'action en conflit, ou "".
func assigner(action: String, indice: int, evenement: InputEvent) -> String:
	var avant: Dictionary = evenements(action)
	var ancien: InputEvent = null
	if indice == 2:
		ancien = avant["manette"]
	elif indice < avant["clavier"].size():
		ancien = avant["clavier"][indice]
	var conflit := ""
	for autre in ACTIONS:
		if autre == action or not InputMap.has_action(autre):
			continue
		for e in InputMap.action_get_events(autre):
			if _meme(e, evenement):
				conflit = autre
				InputMap.action_erase_event(autre, e)
				if ancien != null:
					InputMap.action_add_event(autre, ancien.duplicate())
				break
		if conflit != "":
			break
	if ancien != null:
		InputMap.action_erase_event(action, ancien)
	# un doublon dans la même action : on le retire
	for e in InputMap.action_get_events(action):
		if _meme(e, evenement):
			InputMap.action_erase_event(action, e)
	InputMap.action_add_event(action, evenement)
	_appliquer_zones()
	commandes_changees.emit()
	return conflit


func vider_case(action: String, indice: int) -> void:
	var e: Dictionary = evenements(action)
	var cible: InputEvent = e["manette"] if indice == 2 else (e["clavier"][indice] if indice < e["clavier"].size() else null)
	if cible != null:
		InputMap.action_erase_event(action, cible)
		commandes_changees.emit()


func reinitialiser_commandes(sauver_fichier: bool = true) -> void:
	for action in _defauts_commandes:
		_poser(action, _defauts_commandes[action])
	_appliquer_zones()
	commandes_changees.emit()
	if sauver_fichier:
		sauver()


func _poser(action: String, liste: Array) -> void:
	InputMap.action_erase_events(action)
	for e in liste:
		InputMap.action_add_event(action, (e as InputEvent).duplicate())


func _meme(a: InputEvent, b: InputEvent) -> bool:
	if a is InputEventKey and b is InputEventKey:
		return _code(a) == _code(b) and a.ctrl_pressed == b.ctrl_pressed
	if a is InputEventJoypadButton and b is InputEventJoypadButton:
		return a.button_index == b.button_index
	if a is InputEventJoypadMotion and b is InputEventJoypadMotion:
		return a.axis == b.axis and signf(a.axis_value) == signf(b.axis_value)
	return false


func _code(e: InputEventKey) -> int:
	return e.physical_keycode if e.physical_keycode != KEY_NONE else e.keycode


func _commandes_serialisees() -> Dictionary:
	var sortie := {}
	for action in ACTIONS:
		if not InputMap.has_action(action):
			continue
		var l := PackedStringArray()
		for e in InputMap.action_get_events(action):
			var texte := _serialiser(e)
			if texte != "":
				l.append(texte)
		sortie[action] = l
	return sortie


func _serialiser(e: InputEvent) -> String:
	if e is InputEventKey:
		return "k:%d:%d" % [_code(e), 1 if e.ctrl_pressed else 0]
	if e is InputEventJoypadButton:
		return "b:%d" % e.button_index
	if e is InputEventJoypadMotion:
		return "a:%d:%d" % [e.axis, int(signf(e.axis_value))]
	return ""


func _deserialiser(texte: String) -> InputEvent:
	var p := texte.split(":")
	if p[0] == "k" and p.size() >= 3:
		var k := InputEventKey.new()
		k.physical_keycode = int(p[1]) as Key
		k.ctrl_pressed = p[2] == "1"
		return k
	if p[0] == "b" and p.size() >= 2:
		var b := InputEventJoypadButton.new()
		b.button_index = int(p[1]) as JoyButton
		return b
	if p[0] == "a" and p.size() >= 3:
		var m := InputEventJoypadMotion.new()
		m.axis = int(p[1]) as JoyAxis
		m.axis_value = float(int(p[2]))
		return m
	return null


func _appliquer_commandes(commandes: Dictionary) -> void:
	for action in commandes:
		if not ACTIONS.has(action) or not InputMap.has_action(action):
			continue
		var liste: Array = []
		for texte in commandes[action]:
			var e := _deserialiser(String(texte))
			if e != null:
				liste.append(e)
		_poser(action, liste)
	_appliquer_zones()
	commandes_changees.emit()


## Remet seulement les touches du clavier (`pad` = false) ou seulement les boutons de la manette (`pad` = true) par défaut.
func reinitialiser_type(pad: bool, sauver_fichier: bool = false) -> void:
	for action in _defauts_commandes:
		var liste: Array = []
		for e in InputMap.action_get_events(action):
			if (e is InputEventKey) != pad:
				liste.append(e)
		for e in _defauts_commandes[action]:
			if (e is InputEventKey) != pad:
				continue
			liste.append(e)
		_poser(action, liste)
	if pad:
		definir("zone_morte_stick", defaut("zone_morte_stick"), false)
		definir("seuil_gachettes", defaut("seuil_gachettes"), false)
	_appliquer_zones()
	commandes_changees.emit()
	if sauver_fichier:
		sauver()


## « Manette connectée : nom » / « Manette déconnectée » (comme le mod).
func _sur_manette(id: int, connectee: bool) -> void:
	var ecrans := get_node_or_null("/root/Ecrans")
	if ecrans == null:
		return
	if connectee:
		ecrans.notifier(tr("MANETTE_TOAST_ON") + Input.get_joy_name(id).get_slice(" (", 0), 0, 3.0)
	else:
		ecrans.notifier(tr("MANETTE_TOAST_OFF"), 2, 3.0)
