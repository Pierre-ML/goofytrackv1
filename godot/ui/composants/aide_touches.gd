class_name AideTouches
extends PanelContainer
## Aide de touches : « [Entrée] VALIDER   [Échap] RETOUR », avec les touches du clavier ou les boutons de la manette
## selon le dernier périphérique utilisé (autoload `Peripherique`).
##
## Propriété :
##   entrees   liste de « action:CLE_TEXTE » ; plusieurs actions séparées par « / » partagent un libellé, par ex.
##             ["ui_accept:AIDE_VALIDER", "ui_cancel:AIDE_RETOUR", "onglet_precedent/onglet_suivant:AIDE_ONGLET"]
## Se met à jour tout seul quand on change de périphérique ou de langue. Se place au bas de l'écran (centré).

@export var entrees: PackedStringArray = PackedStringArray(["ui_accept:AIDE_VALIDER", "ui_cancel:AIDE_RETOUR"]):
	set(valeur):
		entrees = valeur
		_construire()

@onready var _ligne: HBoxContainer = $Ligne


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_peripherique().peripherique_change.connect(_sur_changement)
	_construire()


func _sur_changement(_mode: int) -> void:
	_construire()


func _peripherique() -> Node:
	return get_node("/root/Peripherique")


func _notification(quoi: int) -> void:
	if quoi == NOTIFICATION_TRANSLATION_CHANGED:
		_construire()


func _construire() -> void:
	if not is_node_ready():
		return
	for ancien in _ligne.get_children():
		ancien.queue_free()
		_ligne.remove_child(ancien)
	for entree in entrees:
		var morceaux := entree.split(":", false, 1)
		if morceaux.size() < 2:
			continue
		var groupe := HBoxContainer.new()
		groupe.add_theme_constant_override("separation", 6)
		groupe.mouse_filter = Control.MOUSE_FILTER_IGNORE
		for action in morceaux[0].split("/", false):
			var touche := PanelContainer.new()
			touche.theme_type_variation = &"Touche"
			touche.mouse_filter = Control.MOUSE_FILTER_IGNORE
			var texte := Label.new()
			texte.text = _peripherique().texte_touche(StringName(action))
			texte.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
			texte.theme_type_variation = &"Valeur"
			texte.add_theme_font_size_override("font_size", 16)
			touche.add_child(texte)
			groupe.add_child(touche)
		var libelle := Label.new()
		libelle.text = morceaux[1]
		libelle.uppercase = true
		libelle.theme_type_variation = &"Secondaire"
		libelle.add_theme_font_size_override("font_size", 15)
		libelle.mouse_filter = Control.MOUSE_FILTER_IGNORE
		groupe.add_child(libelle)
		_ligne.add_child(groupe)
