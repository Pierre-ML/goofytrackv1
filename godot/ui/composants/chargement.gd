class_name Chargement
extends Control
## Indicateur de chargement : cercle qui tourne, texte en capitales espacées, barre de progression facultative.
##
## Propriétés :
##   texte_cle    clé de traduction du texte (« CHARGEMENT » par défaut)
##   progression  0.0 à 1.0 pour afficher la barre rouge ; -1 = pas de barre (attente indéterminée)
## Se place où l'on veut (il se centre dans son parent) ; mettre `visible = false` pour le cacher.

@export var texte_cle := "CHARGEMENT":
	set(valeur):
		texte_cle = valeur
		_actualiser()
@export var progression := -1.0:
	set(valeur):
		progression = valeur
		_actualiser()

@onready var _texte: Label = %Texte
@onready var _barre: ProgressBar = %Barre


func _ready() -> void:
	_actualiser()


func _actualiser() -> void:
	if not is_node_ready():
		return
	_texte.text = texte_cle
	_barre.visible = progression >= 0.0
	_barre.value = clampf(progression, 0.0, 1.0) * 100.0
