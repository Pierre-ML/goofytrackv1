class_name Toast
extends PanelContainer
## Notification brève (toast) : verre sombre et filet de couleur à gauche, elle apparaît, reste puis s'efface.
##
## S'utilise par `Ecrans.notifier("CLE", Toast.Type.BON, 3.0)` : les notifications s'empilent en haut à droite.
## Types : INFO (filet rouge), BON (vert), ALERTE (orange), MAUVAIS (rouge vif). Le message est une clé de traduction
## (ou un texte déjà prêt). Une notification ne prend jamais le focus et ne bloque pas la souris.

enum Type { INFO, BON, ALERTE, MAUVAIS }

const VARIATIONS := ["Toast", "ToastBon", "ToastAlerte", "ToastMauvais"]

var _message := ""
var _type := Type.INFO
var _duree := 3.0

@onready var _texte: Label = %Texte


func configurer(message: String, type: int = Type.INFO, duree: float = 3.0) -> void:
	_message = message
	_type = type
	_duree = duree


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	theme_type_variation = StringName(VARIATIONS[clampi(_type, 0, VARIATIONS.size() - 1)])
	_texte.text = _message
	modulate.a = 0.0
	var tween := create_tween()
	tween.tween_property(self, "modulate:a", 1.0, 0.2)
	tween.tween_interval(_duree)
	tween.tween_property(self, "modulate:a", 0.0, 0.35)
	tween.tween_callback(queue_free)
