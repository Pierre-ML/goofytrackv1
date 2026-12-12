extends CanvasLayer
## Autoload « Ecrans » : pile d'écrans de l'interface, fenêtres modales et notifications.
##
## Un écran est une scène dont la racine est un `Control` (voir « Interface » dans godot/README.md). `Ecrans` l'ajoute
## plein cadre, cache l'écran précédent (il reste en mémoire, tel qu'il était) et le réaffiche au retour.
##
## API :
##   Ecrans.ouvrir(chemin_scene, donnees := {}) -> Node   empile un écran (transition courte)
##   Ecrans.retour(resultat = null) -> bool               dépile ; false s'il ne reste qu'un écran
##   Ecrans.remplacer(chemin_scene, donnees := {}) -> Node  remplace l'écran du dessus
##   Ecrans.revenir_a_l_accueil()                         vide la pile puis ouvre `chemin_accueil`
##   Ecrans.chemin_accueil                                scène de l'accueil (à régler au démarrage)
##   Ecrans.ecran_courant() -> Node, Ecrans.profondeur() -> int, Ecrans.modale_ouverte() -> bool
##   Ecrans.focus_premier() -> bool                       donne le focus au premier élément de l'écran du dessus
##   Ecrans.confirmer(message, oui := "OUI", non := "NON", danger := false) -> bool   (await) fenêtre modale
##   Ecrans.notifier(message, type := Toast.Type.INFO, duree := 3.0)                  notification (toast)
##
## Ce que l'écran peut définir (tout est facultatif) :
##   func preparer(donnees: Dictionary)   appelée avant _ready, avec les données passées à ouvrir()
##   func au_retour(resultat)             appelée quand l'écran du dessus est fermé (résultat de retour())
##   func gerer_retour() -> bool          appelée sur Échap / bouton B ; renvoyer true pour garder la main
##   func premier_focus() -> Control      l'élément qui prend le focus à l'ouverture
##
## Échap (clavier) et B / ○ (manette) = `ui_cancel` = retour. Le focus du premier élément est automatique (sauf si la
## dernière action était un clic de souris) ; au retour, l'élément qui avait le focus le retrouve.

signal ecran_ouvert(chemin: String)
signal ecran_ferme(chemin: String)

const SceneModale := preload("res://ui/composants/modale.tscn")
const SceneToast := preload("res://ui/composants/notification.tscn")
const DUREE_TRANSITION := 0.16
const DECALAGE_TRANSITION := 18.0

## Scène ouverte par `revenir_a_l_accueil()`.
var chemin_accueil := ""

var _pile: Array[Dictionary] = [] # { noeud, chemin, focus : NodePath relatif à l'écran }
var _zone_ecrans: Control
var _zone_modales: Control
var _zone_notifications: VBoxContainer
var _modales_ouvertes := 0


func _ready() -> void:
	layer = 20
	process_mode = Node.PROCESS_MODE_ALWAYS
	_zone_ecrans = _zone("Ecrans")
	_zone_modales = _zone("Modales")
	_zone_notifications = VBoxContainer.new()
	_zone_notifications.name = "Notifications"
	_zone_notifications.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_zone_notifications.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT)
	_zone_notifications.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	_zone_notifications.offset_top = 88
	_zone_notifications.offset_right = -24
	_zone_notifications.add_theme_constant_override("separation", 10)
	add_child(_zone_notifications)


func _zone(nom: String) -> Control:
	var zone := Control.new()
	zone.name = nom
	zone.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	zone.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(zone)
	return zone


# --- Pile -----------------------------------------------------------------------------------------------------------

func ouvrir(chemin_scene: String, donnees: Dictionary = {}) -> Node:
	var nouveau := _creer(chemin_scene, donnees)
	if nouveau == null:
		return null
	if not _pile.is_empty():
		_memoriser_focus(_pile.back())
		_geler(_pile.back()["noeud"], true)
	_empiler(nouveau, chemin_scene)
	return nouveau


func retour(resultat: Variant = null) -> bool:
	if _pile.size() <= 1:
		return false
	var sortant: Dictionary = _pile.pop_back()
	_retirer(sortant)
	var dessous: Dictionary = _pile.back()
	_geler(dessous["noeud"], false)
	_transition(dessous["noeud"])
	if dessous["noeud"].has_method("au_retour"):
		dessous["noeud"].au_retour(resultat)
	_rendre_le_focus.call_deferred(dessous)
	return true


func remplacer(chemin_scene: String, donnees: Dictionary = {}) -> Node:
	var nouveau := _creer(chemin_scene, donnees)
	if nouveau == null:
		return null
	if not _pile.is_empty():
		_retirer(_pile.pop_back())
	_empiler(nouveau, chemin_scene)
	return nouveau


func revenir_a_l_accueil() -> void:
	while not _pile.is_empty():
		_retirer(_pile.pop_back())
	if chemin_accueil != "":
		ouvrir(chemin_accueil)


func ecran_courant() -> Node:
	return _pile.back()["noeud"] if not _pile.is_empty() else null


func modale_ouverte() -> bool:
	return _modales_ouvertes > 0


func profondeur() -> int:
	return _pile.size()


func _creer(chemin_scene: String, donnees: Dictionary) -> Node:
	var scene := load(chemin_scene) as PackedScene
	if scene == null:
		push_error("Ecrans : scène introuvable : %s" % chemin_scene)
		return null
	var noeud := scene.instantiate()
	if noeud.has_method("preparer"):
		noeud.preparer(donnees)
	return noeud


func _empiler(noeud: Node, chemin: String) -> void:
	_zone_ecrans.add_child(noeud)
	if noeud is Control:
		noeud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_pile.push_back({"noeud": noeud, "chemin": chemin, "focus": NodePath()})
	_transition(noeud)
	_focus_automatique.call_deferred(_pile.back())
	ecran_ouvert.emit(chemin)


func _retirer(entree: Dictionary) -> void:
	var noeud: Node = entree["noeud"]
	if is_instance_valid(noeud):
		noeud.queue_free()
	ecran_ferme.emit(entree["chemin"])


func _geler(noeud: Node, gele: bool) -> void:
	noeud.visible = not gele
	noeud.process_mode = Node.PROCESS_MODE_DISABLED if gele else Node.PROCESS_MODE_INHERIT


## Fondu et petit glissement de l'écran qui arrive (l'ancien est caché tout de suite).
func _transition(noeud: Node) -> void:
	if not (noeud is Control):
		return
	var ctrl := noeud as Control
	ctrl.modulate.a = 0.0
	ctrl.offset_transform_enabled = true
	ctrl.offset_transform_position = Vector2(DECALAGE_TRANSITION, 0)
	var tween := ctrl.create_tween().set_parallel(true).set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	tween.tween_property(ctrl, "modulate:a", 1.0, DUREE_TRANSITION)
	tween.tween_property(ctrl, "offset_transform_position", Vector2.ZERO, DUREE_TRANSITION)
	tween.chain().tween_callback(ctrl.set.bind("offset_transform_enabled", false))


# --- Focus ----------------------------------------------------------------------------------------------------------

func _memoriser_focus(entree: Dictionary) -> void:
	var proprietaire := get_viewport().gui_get_focus_owner()
	var noeud: Node = entree["noeud"]
	if proprietaire != null and noeud.is_ancestor_of(proprietaire):
		entree["focus"] = noeud.get_path_to(proprietaire)


func _focus_automatique(entree: Dictionary) -> void:
	if not _pile.is_empty() and _pile.back() == entree and not Peripherique.souris_en_dernier:
		_rendre_le_focus(entree)


func _rendre_le_focus(entree: Dictionary) -> void:
	var noeud: Node = entree["noeud"]
	if not is_instance_valid(noeud) or _modales_ouvertes > 0:
		return
	if Peripherique.souris_en_dernier:
		return
	var memorise := noeud.get_node_or_null(entree["focus"]) as Control if entree["focus"] != NodePath() else null
	if memorise != null and _peut_prendre_le_focus(memorise):
		memorise.grab_focus()
	else:
		_donner_focus(noeud)


## Donne le focus au premier élément de l'écran du dessus (celui mémorisé au retour, sinon le premier de l'écran).
func focus_premier() -> bool:
	if _pile.is_empty() or _modales_ouvertes > 0:
		return false
	var entree: Dictionary = _pile.back()
	var noeud: Node = entree["noeud"]
	var memorise := noeud.get_node_or_null(entree["focus"]) as Control if entree["focus"] != NodePath() else null
	if memorise != null and _peut_prendre_le_focus(memorise):
		memorise.grab_focus()
		return true
	return _donner_focus(noeud)


func _donner_focus(ecran: Node) -> bool:
	var cible: Control = null
	if ecran.has_method("premier_focus"):
		cible = ecran.premier_focus()
	if cible == null:
		cible = _premier_focalisable(ecran)
	if cible == null:
		return false
	cible.grab_focus()
	return true


func _premier_focalisable(noeud: Node) -> Control:
	for enfant in noeud.get_children():
		if enfant is Control:
			var ctrl := enfant as Control
			if not ctrl.visible:
				continue
			if _peut_prendre_le_focus(ctrl):
				return ctrl
		var trouve := _premier_focalisable(enfant)
		if trouve != null:
			return trouve
	return null


func _peut_prendre_le_focus(ctrl: Control) -> bool:
	if ctrl.focus_mode != Control.FOCUS_ALL or not ctrl.is_visible_in_tree():
		return false
	if ctrl is BaseButton and (ctrl as BaseButton).disabled:
		return false
	return true


# --- Retour (Échap, B) ----------------------------------------------------------------------------------------------

func _unhandled_input(evenement: InputEvent) -> void:
	if _modales_ouvertes > 0 or not evenement.is_action_pressed("ui_cancel"):
		return
	var ecran := ecran_courant()
	if ecran != null and ecran.has_method("gerer_retour") and ecran.gerer_retour():
		get_viewport().set_input_as_handled()
		return
	if retour():
		get_viewport().set_input_as_handled()


# --- Fenêtres modales et notifications ------------------------------------------------------------------------------

## Fenêtre de confirmation : `if await Ecrans.confirmer("QUITTER_QUESTION"): ...`. Les textes sont des clés de traduction.
## Avec `danger`, le bouton de confirmation est rouge et « non » a le focus au départ.
func confirmer(message: String, oui: String = "OUI", non: String = "NON", danger: bool = false) -> bool:
	var modale := SceneModale.instantiate()
	modale.configurer(message, oui, non, danger)
	_modales_ouvertes += 1
	_zone_modales.add_child(modale)
	var choix: bool = await modale.choix
	_modales_ouvertes -= 1
	if not _pile.is_empty():
		_rendre_le_focus.call_deferred(_pile.back())
	return choix


## Notification brève en haut à droite. `message` est une clé de traduction (ou un texte déjà prêt).
func notifier(message: String, type: int = 0, duree: float = 3.0) -> void:
	var toast := SceneToast.instantiate()
	toast.configurer(message, type, duree)
	_zone_notifications.add_child(toast)
