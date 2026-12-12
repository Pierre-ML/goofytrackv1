extends Control
# Ancien menu de départ, remplacé par l'accueil (res://ecrans/accueil/accueil.tscn) et la liste des pistes. Cette scène
# n'est gardée que pour les scripts de course qui y revenaient par `change_scene_to_file` : elle renvoie à l'accueil.


func _ready() -> void:
	Ecrans.revenir_a_l_accueil.call_deferred()
	queue_free()
