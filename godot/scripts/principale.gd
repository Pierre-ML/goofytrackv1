extends Node3D
# Scène minimale : un sol, un cube qui suit la simulation Strox.
# Strox avance par pas fixes de 1 ms, découplés de l'image : on accumule le temps écoulé.

const PAS := 0.001
const PAS_MAX_PAR_IMAGE := 100  # évite l'emballement si l'image traîne

var simulation := SimulationStrox.new()
var reste := 0.0

@onready var voiture: Node3D = $Voiture
@onready var camera: Camera3D = $Camera
@onready var sol: Node3D = $Sol


func _ready() -> void:
	simulation.creer_sol_plat()
	_afficher()


func _process(delta: float) -> void:
	reste += delta
	var pas_a_jouer := mini(int(reste / PAS), PAS_MAX_PAR_IMAGE)
	reste = fmod(reste, PAS) if pas_a_jouer < PAS_MAX_PAR_IMAGE else 0.0
	var haut := Input.is_action_pressed("ui_up")
	var bas := Input.is_action_pressed("ui_down")
	var gauche := Input.is_action_pressed("ui_left")
	var droite := Input.is_action_pressed("ui_right")
	var reset := Input.is_key_pressed(KEY_R)
	for i in pas_a_jouer:
		simulation.pas(haut, droite, bas, gauche, reset and i == 0)
	_afficher()


func _afficher() -> void:
	var position := simulation.position()
	voiture.position = position
	voiture.quaternion = simulation.rotation()
	sol.position = Vector3(position.x, 0.21, position.z)
	# caméra qui suit, derrière la voiture (la voiture part vers -z)
	camera.position = position + Vector3(0, 4, 10)
	camera.look_at(position, Vector3.UP)
