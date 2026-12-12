class_name Modale
extends Control
## Fenêtre modale de confirmation : voile sombre, carte centrée, message, boutons « non » et « oui ».
##
## Ne s'instancie pas à la main : `if await Ecrans.confirmer("CLE_MESSAGE", "OUI", "NON", danger): ...`.
## Échap / B = « non ». Le focus reste dans la fenêtre. Avec `danger`, « oui » est rouge, « non » a le focus au départ.
## Signal : choix(oui: bool).

signal choix(oui: bool)

var _message := ""
var _oui := "OUI"
var _non := "NON"
var _danger := false
var _ferme := false

@onready var _texte: Label = %Message
@onready var _bouton_oui: BoutonGoofy = %Oui
@onready var _bouton_non: BoutonGoofy = %Non
@onready var _carte: Control = %Carte


func configurer(message: String, oui: String = "OUI", non: String = "NON", danger: bool = false) -> void:
	_message = message
	_oui = oui
	_non = non
	_danger = danger


func _ready() -> void:
	_texte.text = _message
	_bouton_oui.cle = _oui
	_bouton_non.cle = _non
	_bouton_oui.variante = BoutonGoofy.Variante.DANGER if _danger else BoutonGoofy.Variante.PRINCIPAL
	_bouton_oui.pressed.connect(_choisir.bind(true))
	_bouton_non.pressed.connect(_choisir.bind(false))
	# Le focus ne sort pas de la fenêtre : chaque bouton a l'autre pour voisin dans les deux sens.
	for bouton in [_bouton_oui, _bouton_non]:
		var autre: Control = _bouton_non if bouton == _bouton_oui else _bouton_oui
		for cote in [SIDE_LEFT, SIDE_RIGHT]:
			bouton.set_focus_neighbor(cote, bouton.get_path_to(autre))
		bouton.set_focus_neighbor(SIDE_TOP, bouton.get_path_to(bouton))
		bouton.set_focus_neighbor(SIDE_BOTTOM, bouton.get_path_to(bouton))
		bouton.focus_next = bouton.get_path_to(autre)
		bouton.focus_previous = bouton.get_path_to(autre)
	(_bouton_non if _danger else _bouton_oui).grab_focus.call_deferred()
	# Apparition courte.
	modulate.a = 0.0
	_carte.pivot_offset = _carte.size / 2.0
	create_tween().tween_property(self, "modulate:a", 1.0, 0.12)


func _input(evenement: InputEvent) -> void:
	if _ferme:
		return
	if evenement.is_action_pressed("ui_cancel"):
		get_viewport().set_input_as_handled()
		_choisir(false)


func _choisir(oui: bool) -> void:
	if _ferme:
		return
	_ferme = true
	choix.emit(oui)
	queue_free()
