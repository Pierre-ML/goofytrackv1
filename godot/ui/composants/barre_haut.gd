class_name BarreHaut
extends PanelContainer
## Barre du haut d'un écran : bouton retour, repère rouge, titre en capitales, actions à droite et solde de pièces.
##
## Propriétés :
##   titre_cle        clé de traduction du titre
##   retour_visible   affiche le bouton retour (flèche)
##   retour_auto      le bouton appelle `Ecrans.retour()` lui-même (sinon, écouter `retour_demande`)
##   solde_visible    affiche le solde de pièces (icône de pièce dorée et le nombre) ; `solde` donne le nombre
## Signal : retour_demande (toujours émis avant l'éventuel retour automatique).
## Pour ajouter des boutons à droite : `barre.actions().add_child(bouton)` (ou des enfants de %Actions dans une scène).

signal retour_demande

@export var titre_cle := "":
	set(valeur):
		titre_cle = valeur
		_actualiser()
@export var retour_visible := true:
	set(valeur):
		retour_visible = valeur
		_actualiser()
@export var retour_auto := true
@export var solde_visible := false:
	set(valeur):
		solde_visible = valeur
		_actualiser()
@export var solde := 0:
	set(valeur):
		solde = valeur
		_actualiser()

@onready var _retour: Button = %Retour
@onready var _repere: Control = %Repere
@onready var _titre: Label = %Titre
@onready var _actions: HBoxContainer = %Actions
@onready var _solde: Control = %Solde
@onready var _valeur_solde: Label = %ValeurSolde


func _ready() -> void:
	_retour.pressed.connect(_sur_retour)
	_actualiser()


func actions() -> HBoxContainer:
	return _actions


func _sur_retour() -> void:
	retour_demande.emit()
	if retour_auto:
		var ecrans := get_node_or_null("/root/Ecrans")
		if ecrans != null:
			ecrans.retour()


func _actualiser() -> void:
	if not is_node_ready():
		return
	_retour.visible = retour_visible
	_titre.text = titre_cle
	_repere.visible = titre_cle != ""
	_solde.visible = solde_visible
	_valeur_solde.text = _grouper(solde)


## 12450 -> « 12 450 » (espace insécable fine, comme les chiffres du mod).
static func _grouper(nombre: int) -> String:
	var texte := str(absi(nombre))
	var resultat := ""
	for i in texte.length():
		if i > 0 and (texte.length() - i) % 3 == 0:
			resultat += " "
		resultat += texte[i]
	return ("-" if nombre < 0 else "") + resultat
