extends Node3D
# Scène d'essai des décors générés par goofy-logic (Monaco, villes OSM, Forest Speedway).
# La géométrie vient de l'extension (classe DecorCircuit, calculée en Rust comme dans le jeu) ; ce script lit le JSON
# du circuit, crée les MeshInstance3D avec leur matière et place la caméra en hauteur.
# Variable d'environnement GOOFY_DECOR : remplace `cle` (pratique en ligne de commande).

# Le circuit : monaco, spa, montbeliard, strasbourg, dijon ou forest.
@export var cle := "monaco"
# Inclinaison de la caméra par rapport à la verticale, en degrés (0 : vue de dessus).
@export_range(0.0, 85.0) var inclinaison := 50.0
# Facteur de distance de la caméra (1 : cadre le décor posé sur la route).
@export var distance := 1.0

# Les matières par rôle. Les couleurs sont dans les sommets (linéaires, comme dans le jeu, qui affiche le décor avec
# une seule matière en couleurs de sommets) ; seul le rôle « decor » projette de l'ombre.
const MATIERES := {
	"sol": {"rugosite": 1.0},
	"decor": {"rugosite": 0.9},
}

@onready var camera: Camera3D = $Camera


func _ready() -> void:
	var environnement := OS.get_environment("GOOFY_DECOR")
	if environnement != "":
		cle = environnement
	var chemin := "res://assets/decors/%s/%s.json" % [cle, cle]
	var octets := FileAccess.get_file_as_bytes(chemin)
	if octets.is_empty():
		push_error("essai_decor : %s illisible (%s)" % [chemin, error_string(FileAccess.get_open_error())])
		return
	var constructeur := DecorCircuit.new()
	var debut := Time.get_ticks_msec()
	var parties: Array = constructeur.construire(cle, octets)
	print("essai_decor : %s construit en %d ms, %d maillages, %s" % [cle, Time.get_ticks_msec() - debut, parties.size(), constructeur.statistiques()])
	var boite := AABB()
	var premier := true
	for partie in parties:
		var instance := MeshInstance3D.new()
		instance.name = partie["materiau"].capitalize()
		instance.mesh = partie["maillage"]
		instance.material_override = _matiere(partie["materiau"])
		instance.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON if partie["ombre"] else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(instance)
		print("  %s : %d sommets, boîte %s" % [partie["materiau"], instance.mesh.surface_get_array_len(0), instance.get_aabb()])
		if partie["materiau"] == "decor":
			boite = instance.get_aabb() if premier else boite.merge(instance.get_aabb())
			premier = false
	if premier:
		return
	_placer_camera(boite)


func _matiere(role: String) -> StandardMaterial3D:
	var matiere := StandardMaterial3D.new()
	matiere.vertex_color_use_as_albedo = true  # les couleurs de sommets sont linéaires (vertex_color_is_srgb = false)
	matiere.roughness = MATIERES[role]["rugosite"]
	matiere.cull_mode = BaseMaterial3D.CULL_BACK
	return matiere


# La caméra regarde le cœur de la ville : la moyenne d'un échantillon des sommets des objets (les collines et les
# forêts lointaines, qui étirent la boîte, pèsent peu), assez haut pour cadrer la route et ses abords.
func _placer_camera(boite: AABB) -> void:
	var sommets: PackedVector3Array = $Decor.mesh.surface_get_arrays(0)[Mesh.ARRAY_VERTEX]
	var somme := Vector3.ZERO
	var nombre := 0
	for i in range(0, sommets.size(), 997):
		somme += sommets[i]
		nombre += 1
	var centre := somme / maxi(nombre, 1)
	centre.y = 0.0
	var taille := minf(maxf(boite.size.x, boite.size.z) * 0.25, 1400.0) * distance
	var direction := Vector3(0.0, cos(deg_to_rad(inclinaison)), sin(deg_to_rad(inclinaison)))
	camera.position = centre + direction * taille
	camera.look_at(centre)
