extends Node
## Autoload « Peripherique » : dernier périphérique utilisé (clavier et souris, ou manette).
##
## Comme `game/mod/apex-gamepad.js` : à la manette, le curseur de la souris est caché et le focus est toujours visible ;
## à la souris, le focus est relâché après un clic (pas d'anneau rouge sur un bouton cliqué). Les aides de touches
## (`AideTouches`) se mettent à jour sur le signal `peripherique_change`.
##
## API :
##   Peripherique.mode            -> Mode.CLAVIER_SOURIS ou Mode.MANETTE
##   Peripherique.est_manette()   -> bool
##   Peripherique.souris_en_dernier -> bool (le dernier événement était la souris)
##   Peripherique.est_playstation() -> bool (selon le nom de la manette ; sinon Xbox)
##   Peripherique.texte_touche(action) -> libellé de la touche (ou du bouton) de l'action pour le mode courant
##   signal peripherique_change(mode)

signal peripherique_change(mode: int)

enum Mode { CLAVIER_SOURIS, MANETTE }

## Seuil d'un stick ou d'une gâchette pour compter comme « la manette est utilisée » (évite la dérive des sticks).
const SEUIL_AXE := 0.55
## Déplacement minimal de la souris (pixels) pour compter comme « la souris est utilisée ».
const SEUIL_SOURIS := 3.0

# Noms des boutons de manette (indice SDL / Godot), comme NAMES_XBOX et NAMES_PS du mod.
const BOUTONS_XBOX := ["A", "B", "X", "Y", "View", "Xbox", "Menu", "LS", "RS", "LB", "RB", "↑", "↓", "←", "→"]
const BOUTONS_PLAYSTATION := ["✕", "○", "□", "△", "Share", "PS", "Options", "L3", "R3", "L1", "R1", "↑", "↓", "←", "→"]

var mode: int = Mode.CLAVIER_SOURIS:
	set(valeur):
		if valeur == mode:
			return
		mode = valeur
		_appliquer_mode()
		peripherique_change.emit(mode)

## Vrai si le dernier événement utile était la souris (pas de focus automatique dans ce cas).
var souris_en_dernier := true

var _souris_visible_avant := Input.MOUSE_MODE_VISIBLE


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	# Une manette déjà branchée ne change pas le mode : le premier appui décide.
	Input.joy_connection_changed.connect(func(_i: int, _connectee: bool) -> void: peripherique_change.emit(mode))


func est_manette() -> bool:
	return mode == Mode.MANETTE


func est_playstation() -> bool:
	for id in Input.get_connected_joypads():
		var nom := Input.get_joy_name(id).to_lower()
		if nom.contains("ps") or nom.contains("playstation") or nom.contains("dualshock") or nom.contains("dualsense") or nom.contains("sony"):
			return true
		return false
	return false


func _input(evenement: InputEvent) -> void:
	if evenement is InputEventMouseButton or (evenement is InputEventMouseMotion and evenement.relative.length() >= SEUIL_SOURIS):
		souris_en_dernier = true
	elif (evenement is InputEventKey and evenement.pressed) or (evenement is InputEventJoypadButton and evenement.pressed) or (evenement is InputEventJoypadMotion and absf(evenement.axis_value) >= SEUIL_AXE):
		souris_en_dernier = false
	if evenement is InputEventJoypadButton and evenement.pressed:
		_utiliser(Mode.MANETTE, evenement)
	elif evenement is InputEventJoypadMotion and absf(evenement.axis_value) >= SEUIL_AXE:
		_utiliser(Mode.MANETTE, evenement)
	elif evenement is InputEventKey and evenement.pressed:
		_utiliser(Mode.CLAVIER_SOURIS, evenement)
	elif evenement is InputEventMouseButton:
		_utiliser(Mode.CLAVIER_SOURIS, evenement)
		if not evenement.pressed:
			_relacher_focus_apres_clic.call_deferred()
	elif evenement is InputEventMouseMotion and evenement.relative.length() >= SEUIL_SOURIS:
		_utiliser(Mode.CLAVIER_SOURIS, evenement)


## Passe dans le mode donné. Si l'événement est une touche de navigation et qu'aucun élément n'a le focus,
## le premier élément de l'écran le prend et l'événement est consommé (sinon il le ferait avancer d'un cran de trop).
func _utiliser(nouveau: int, evenement: InputEvent) -> void:
	var etait := mode
	mode = nouveau
	if nouveau == etait:
		return
	if get_viewport().gui_get_focus_owner() == null and _est_navigation(evenement):
		var ecrans := get_node_or_null("/root/Ecrans")
		if ecrans != null and ecrans.focus_premier():
			get_viewport().set_input_as_handled()


func _est_navigation(evenement: InputEvent) -> bool:
	for action in ["ui_up", "ui_down", "ui_left", "ui_right", "ui_focus_next", "ui_focus_prev"]:
		if evenement.is_action_pressed(action):
			return true
	return false


func _appliquer_mode() -> void:
	if mode == Mode.MANETTE:
		var courant := Input.mouse_mode
		if courant == Input.MOUSE_MODE_VISIBLE:
			_souris_visible_avant = courant
			Input.mouse_mode = Input.MOUSE_MODE_HIDDEN
	elif Input.mouse_mode == Input.MOUSE_MODE_HIDDEN:
		Input.mouse_mode = _souris_visible_avant


## À la souris, un bouton cliqué ne garde pas son anneau de focus (les champs de saisie le gardent).
func _relacher_focus_apres_clic() -> void:
	if mode != Mode.CLAVIER_SOURIS:
		return
	var proprietaire := get_viewport().gui_get_focus_owner()
	if proprietaire == null or proprietaire is LineEdit or proprietaire is TextEdit or proprietaire is Slider:
		return
	proprietaire.release_focus()


## Libellé de la touche de l'action pour le périphérique courant : « Entrée », « Échap », « A », « ✕ »...
func texte_touche(action: StringName) -> String:
	if not InputMap.has_action(action):
		return String(action)
	var evenements := InputMap.action_get_events(action)
	if mode == Mode.MANETTE:
		for evenement in evenements:
			if evenement is InputEventJoypadButton:
				var noms: Array = BOUTONS_PLAYSTATION if est_playstation() else BOUTONS_XBOX
				return noms[evenement.button_index] if evenement.button_index < noms.size() else str(evenement.button_index)
		for evenement in evenements:
			if evenement is InputEventJoypadMotion:
				return "LS" if evenement.axis < 2 else ("RS" if evenement.axis < 4 else ("LT" if evenement.axis == 4 else "RT"))
	for evenement in evenements:
		if evenement is InputEventKey:
			return _nom_touche(evenement)
	return String(action)


func _nom_touche(evenement: InputEventKey) -> String:
	var code: Key = evenement.physical_keycode if evenement.physical_keycode != KEY_NONE else evenement.keycode
	var texte := ""
	match code:
		KEY_ESCAPE: texte = tr("TOUCHE_ECHAP")
		KEY_ENTER, KEY_KP_ENTER: texte = tr("TOUCHE_ENTREE")
		KEY_SPACE: texte = tr("TOUCHE_ESPACE")
		KEY_TAB: texte = "Tab"
		KEY_UP: texte = "↑"
		KEY_DOWN: texte = "↓"
		KEY_LEFT: texte = "←"
		KEY_RIGHT: texte = "→"
		KEY_PAGEUP: texte = "PgUp"
		KEY_PAGEDOWN: texte = "PgDn"
		_: texte = OS.get_keycode_string(DisplayServer.keyboard_get_keycode_from_physical(code))
	if evenement.ctrl_pressed:
		texte = "Ctrl+" + texte
	return texte
