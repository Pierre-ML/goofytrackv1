class_name Onglets
extends PanelContainer
## Onglets : une barre d'onglets soulignés en rouge (atelier, boutique), ou un contrôle segmenté (choix d'un mode).
##
## Propriétés :
##   cles     clés de traduction des onglets, dans l'ordre (PackedStringArray)
##   style    BARRE (onglets larges, le choisi est souligné) ou SEGMENT (cadre sombre, l'option choisie est blanche)
##   index    onglet choisi (change aussi le choix depuis le code, sans émettre le signal)
## Signal : onglet_change(index) quand l'utilisateur en choisit un autre (clic, flèches + valider, LB / RB, Ctrl+PgUp / PgDn).
## LB / RB (manette) et Ctrl+PgUp / PgDn passent à l'onglet précédent / suivant (actions `onglet_precedent` et
## `onglet_suivant` de project.godot) tant que la barre est visible.

signal onglet_change(index: int)

enum Style { BARRE, SEGMENT }

@export var cles: PackedStringArray = PackedStringArray():
	set(valeur):
		cles = valeur
		_construire()
@export var style: Style = Style.BARRE:
	set(valeur):
		style = valeur
		_construire()
@export var index := 0:
	set(valeur):
		index = clampi(valeur, 0, maxi(cles.size() - 1, 0))
		_marquer()

var _boutons: Array[BoutonGoofy] = []
var _groupe := ButtonGroup.new()

@onready var _ligne: HBoxContainer = $Ligne


func _ready() -> void:
	_construire()


func _construire() -> void:
	if not is_node_ready():
		return
	theme_type_variation = &"BarreOnglets" if style == Style.BARRE else &"CadreSegment"
	_ligne.add_theme_constant_override("separation", 0 if style == Style.BARRE else 3)
	for ancien in _boutons:
		ancien.queue_free()
		_ligne.remove_child(ancien)
	_boutons.clear()
	for i in cles.size():
		var bouton := BoutonGoofy.new()
		bouton.variante = BoutonGoofy.Variante.ONGLET if style == Style.BARRE else BoutonGoofy.Variante.SEGMENT
		bouton.cle = cles[i]
		bouton.majuscules = style == Style.BARRE
		bouton.button_group = _groupe
		bouton.size_flags_horizontal = Control.SIZE_EXPAND_FILL if style == Style.SEGMENT else Control.SIZE_FILL
		bouton.pressed.connect(_choisi.bind(i))
		_ligne.add_child(bouton)
		_boutons.append(bouton)
	_marquer()


func _marquer() -> void:
	for i in _boutons.size():
		_boutons[i].set_pressed_no_signal(i == index)


## Une fenêtre modale ouverte bloque les raccourcis de la barre.
func _modale_ouverte() -> bool:
	var ecrans := get_node_or_null("/root/Ecrans")
	return ecrans != null and ecrans.modale_ouverte()


func _choisi(i: int) -> void:
	if i == index:
		return
	index = i
	onglet_change.emit(i)


func _unhandled_input(evenement: InputEvent) -> void:
	if not is_visible_in_tree() or _boutons.size() < 2 or _modale_ouverte():
		return
	var pas := 0
	if evenement.is_action_pressed("onglet_precedent"):
		pas = -1
	elif evenement.is_action_pressed("onglet_suivant"):
		pas = 1
	if pas == 0:
		return
	get_viewport().set_input_as_handled()
	var nouveau := posmod(index + pas, _boutons.size())
	_choisi(nouveau)
