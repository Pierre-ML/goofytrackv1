class_name Carte
extends PanelContainer
## Carte : panneau sombre aux bords fins et aux coins arrondis, avec un titre de section facultatif.
##
## Les enfants qu'on met dans la carte (dans l'éditeur ou par `ajouter`) vont dans une colonne `Contenu`.
## Propriétés :
##   titre_cle  clé de traduction du titre de section (capitales espacées, filet rouge) ; vide = pas de titre
##   style      CARTE (défaut), VERRE (fond de verre, panneau de réglages), MODALE (ombre forte), COLONNE (bords
##              gauche et droit seulement : panneau latéral), ENCART (fond clair discret dans une autre carte)
## Les tailles viennent du thème (variations Carte, CarteVerre, Modale, PanneauColonne, Encart).

enum Style { CARTE, VERRE, MODALE, COLONNE, ENCART }

const VARIATIONS := {
	Style.CARTE: "Carte",
	Style.VERRE: "CarteVerre",
	Style.MODALE: "Modale",
	Style.COLONNE: "PanneauColonne",
	Style.ENCART: "Encart",
}

@export var titre_cle := "":
	set(valeur):
		titre_cle = valeur
		_actualiser()
@export var style: Style = Style.CARTE:
	set(valeur):
		style = valeur
		_actualiser()

@onready var _titre: Label = %Titre
@onready var _contenu: VBoxContainer = %Contenu


func _ready() -> void:
	# Les enfants ajoutés à la carte dans la scène parente passent dans la colonne de contenu.
	for enfant in get_children():
		if enfant != $Colonne:
			enfant.reparent(_contenu, false)
	_actualiser()


## Ajoute un élément dans la carte.
func ajouter(noeud: Node) -> void:
	_contenu.add_child(noeud)


func contenu() -> VBoxContainer:
	return _contenu


func _actualiser() -> void:
	theme_type_variation = StringName(VARIATIONS[style])
	if not is_node_ready():
		return
	_titre.text = titre_cle
	_titre.visible = titre_cle != ""
