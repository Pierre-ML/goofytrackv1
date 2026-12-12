class_name RangeeListe
extends Button
## Rangée de liste : une ligne cliquable (icône, titre, sous-titre, valeur à droite, chevron), filet en bas.
##
## Sert aux listes de réglages, de pistes, de classements... Le bouton est focalisable (clavier, manette) et émet
## `pressed`. Avec `toggle_mode`, la rangée choisie a un filet rouge à gauche.
## Propriétés :
##   icone        texture de l'icône à gauche (ex. res://ui/icones/trophy.svg) ; vide = pas d'icône
##   titre_cle    clé de traduction du titre
##   sous_titre_cle  clé de traduction du sous-titre (petit, grisé) ; vide = aucun
##   valeur       texte à droite (un chiffre, un temps) : jamais traduit
##   chevron      affiche la flèche « > » à droite (la rangée ouvre un écran)

@export var icone: Texture2D:
	set(valeur):
		icone = valeur
		_actualiser()
@export var titre_cle := "":
	set(valeur):
		titre_cle = valeur
		_actualiser()
@export var sous_titre_cle := "":
	set(valeur):
		sous_titre_cle = valeur
		_actualiser()
@export var valeur := "":
	set(v):
		valeur = v
		_actualiser()
@export var chevron := true:
	set(v):
		chevron = v
		_actualiser()

@onready var _marge: MarginContainer = $Marge
@onready var _icone: TextureRect = %Icone
@onready var _titre: Label = %Titre
@onready var _sous_titre: Label = %SousTitre
@onready var _valeur: Label = %Valeur
@onready var _chevron: Control = %Chevron


func _ready() -> void:
	alignment = HORIZONTAL_ALIGNMENT_LEFT
	_marge.minimum_size_changed.connect(_ajuster_taille)
	_actualiser()
	_ajuster_taille()


## Un Button ne grandit pas avec ses enfants : on recopie la taille minimale du contenu.
func _ajuster_taille() -> void:
	custom_minimum_size.y = maxf(64.0, _marge.get_combined_minimum_size().y)


func _actualiser() -> void:
	if not is_node_ready():
		return
	_icone.texture = icone
	_icone.visible = icone != null
	_titre.text = titre_cle
	_sous_titre.text = sous_titre_cle
	_sous_titre.visible = sous_titre_cle != ""
	_valeur.text = valeur
	_valeur.visible = valeur != ""
	_chevron.visible = chevron
