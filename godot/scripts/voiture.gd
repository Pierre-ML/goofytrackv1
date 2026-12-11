extends Node3D
# La voiture affichée : le modèle voiture.glb, ou un repli (boîte + 4 cylindres) tant qu'il n'existe pas.
# La racine est placée à position()/rotation() de Strox (origine = centre de masse) ;
# les roues Roue0..Roue3 (0 et 1 à l'avant, 2 et 3 à l'arrière) prennent la transform monde donnée par l'extension.

const CHEMIN_MODELE := "res://assets/voiture/voiture.glb"
const RAYON_ROUE := 0.33
const LARGEUR_ROUE := 0.3

var roues: Array[Node3D] = []
var utilise_repli := false
var _feu_stop: MeshInstance3D = null
var _matiere_feu: StandardMaterial3D = null


func _ready() -> void:
	var scene: PackedScene = load(CHEMIN_MODELE) if ResourceLoader.exists(CHEMIN_MODELE) else null
	if scene != null:
		var modele := scene.instantiate()
		add_child(modele)
		for i in 4:
			var roue := modele.find_child("Roue%d" % i, true, false) as Node3D
			if roue == null:
				push_warning("voiture.glb : nœud Roue%d introuvable" % i)
			roues.append(roue)
	else:
		utilise_repli = true
		_creer_repli()


# Place la voiture et ses roues d'après la simulation (SimulationStrox).
func afficher(sim: SimulationStrox) -> void:
	global_transform = Transform3D(Basis(sim.rotation()), sim.position())
	if sim.has_method("roue_position") and sim.has_method("roue_rotation"):
		for i in roues.size():
			if roues[i] != null:
				roues[i].global_transform = Transform3D(Basis(sim.roue_rotation(i)), sim.roue_position(i))
	if _matiere_feu != null and sim.has_method("feu_stop"):
		_matiere_feu.emission_energy_multiplier = 4.0 if sim.feu_stop() else 0.0


func _creer_repli() -> void:
	var carrosserie := MeshInstance3D.new()
	carrosserie.name = "Carrosserie"
	var boite := BoxMesh.new()
	boite.size = Vector3(1.6, 0.5, 3.6)
	carrosserie.mesh = boite
	carrosserie.material_override = _matiere(Color(0.85, 0.12, 0.1))
	add_child(carrosserie)

	var cockpit := MeshInstance3D.new()
	var bulle := BoxMesh.new()
	bulle.size = Vector3(0.7, 0.35, 1.0)
	cockpit.mesh = bulle
	cockpit.position = Vector3(0, 0.4, -0.2)
	cockpit.material_override = _matiere(Color(0.1, 0.1, 0.12))
	add_child(cockpit)

	# le feu stop, à l'arrière (+Z est l'avant de la voiture)
	_feu_stop = MeshInstance3D.new()
	var feu := BoxMesh.new()
	feu.size = Vector3(1.2, 0.12, 0.05)
	_feu_stop.mesh = feu
	_feu_stop.position = Vector3(0, 0.1, -1.82)
	_matiere_feu = _matiere(Color(0.4, 0.0, 0.0))
	_matiere_feu.emission_enabled = true
	_matiere_feu.emission = Color(1.0, 0.05, 0.05)
	_matiere_feu.emission_energy_multiplier = 0.0
	_feu_stop.material_override = _matiere_feu
	add_child(_feu_stop)

	var emplacements := [Vector3(-0.85, -0.2, 1.2), Vector3(0.85, -0.2, 1.2), Vector3(-0.85, -0.2, -1.2), Vector3(0.85, -0.2, -1.2)]
	for i in 4:
		var roue := Node3D.new()
		roue.name = "Roue%d" % i
		roue.position = emplacements[i]
		var cylindre := MeshInstance3D.new()
		var forme := CylinderMesh.new()
		forme.top_radius = RAYON_ROUE
		forme.bottom_radius = RAYON_ROUE
		forme.height = LARGEUR_ROUE
		cylindre.mesh = forme
		cylindre.rotation = Vector3(0, 0, PI / 2.0)  # le cylindre est sur Y : son axe passe sur X, l'axe de la roue
		cylindre.material_override = _matiere(Color(0.05, 0.05, 0.05))
		roue.add_child(cylindre)
		# une marque pour voir la roue tourner
		var marque := MeshInstance3D.new()
		var plaque := BoxMesh.new()
		plaque.size = Vector3(LARGEUR_ROUE + 0.02, 0.08, RAYON_ROUE * 1.6)
		marque.mesh = plaque
		marque.position = Vector3(0, 0, 0)
		marque.material_override = _matiere(Color(0.9, 0.9, 0.9))
		roue.add_child(marque)
		add_child(roue)
		roues.append(roue)


func _matiere(couleur: Color) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = couleur
	return m
