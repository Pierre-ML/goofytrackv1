extends Node3D
# Scène d'essai du terrain (classe TerrainCircuit, calculée en Rust) autour d'une emprise fictive de 300 × 300 m.
# Variable d'environnement GOOFY_TERRAIN : remplace `environnement` (ete, hiver, desert, riviera).

@export var environnement := "ete"
@export var graine := 2024
# Hauteur et recul de la caméra (m).
@export var hauteur_camera := 450.0
@export var recul_camera := 800.0

const BORNES_MIN := Vector3(-150, 0, -150)
const BORNES_MAX := Vector3(150, 8, 150)

@onready var camera: Camera3D = $Camera


func _ready() -> void:
	var variable := OS.get_environment("GOOFY_TERRAIN")
	if variable != "":
		environnement = variable
	var constructeur := TerrainCircuit.new()
	var debut := Time.get_ticks_msec()
	var parties: Array = constructeur.construire(environnement, BORNES_MIN, BORNES_MAX, graine)
	print("essai_terrain : %s construit en %d ms, %s" % [environnement, Time.get_ticks_msec() - debut, constructeur.statistiques()])
	for partie in parties:
		var instance := MeshInstance3D.new()
		instance.name = String(partie["materiau"]).capitalize()
		instance.mesh = partie["maillage"]
		var matiere := StandardMaterial3D.new()
		matiere.vertex_color_use_as_albedo = true
		matiere.roughness = 1.0
		instance.material_override = matiere
		instance.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON if partie["ombre"] else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(instance)
	# l'emprise fictive : une dalle grise (le sol plat de la piste)
	var dalle := MeshInstance3D.new()
	var plan := PlaneMesh.new()
	plan.size = Vector2(BORNES_MAX.x - BORNES_MIN.x, BORNES_MAX.z - BORNES_MIN.z)
	dalle.mesh = plan
	var gris := StandardMaterial3D.new()
	gris.albedo_color = Color(0.25, 0.25, 0.27)
	dalle.material_override = gris
	dalle.position.y = 0.05
	add_child(dalle)
	camera.position = Vector3(0, hauteur_camera, recul_camera)
	camera.look_at(Vector3(0, 60, 0))
