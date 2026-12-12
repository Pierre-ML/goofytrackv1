class_name Spinner
extends Control
## Cercle de chargement : anneau fin gris et arc rouge qui tourne (`.loading-spinner-ui` du mod : 3 px).

@export var diametre := 44.0
@export var vitesse := 5.2 ## radians par seconde

var _angle := 0.0


func _ready() -> void:
	custom_minimum_size = Vector2(diametre, diametre)


func _process(delta: float) -> void:
	_angle = fmod(_angle + vitesse * delta, TAU)
	queue_redraw()


func _draw() -> void:
	var centre := size / 2.0
	var rayon := diametre / 2.0 - 2.0
	draw_arc(centre, rayon, 0.0, TAU, 48, Couleurs.LIGNE, 3.0, true)
	draw_arc(centre, rayon, _angle, _angle + PI * 0.5, 16, Couleurs.ACCENT, 3.0, true)
