extends Node3D
# Le fantôme : une seconde simulation Strox (même piste) qui rejoue le record pas à pas en même temps que la course,
# affichée par une voiture semi-transparente (voiture.tscn), sans son et sans collision avec le joueur (aucune
# physique commune : ce sont deux simulations séparées) ; sauf en « fantôme solide » (touche O) où circuit.gd le donne
# comme obstacle à la simulation du joueur (pousser_obstacle).

const VOITURE := preload("res://scenes/voiture.tscn")
const COULEUR := Color(0.55, 0.8, 1.0, 0.42)

const PAS := 0.001  # un pas de Strox : 1 ms

var simulation := SimulationStrox.new()
var arme := false  # un replay est armé : le fantôme est placé au départ et avance avec pas_replay()
var _voiture: Node3D


func _ready() -> void:
	name = "Fantome"
	_voiture = VOITURE.instantiate()
	add_child(_voiture)
	_rendre_transparent(_voiture)
	visible = false


func charger_piste(octets: PackedByteArray) -> bool:
	return simulation.charger_piste(octets)


# Remet le fantôme au départ avec ce replay (octets). Faux (et fantôme caché) si le replay ne convient pas à la piste.
func armer(octets: PackedByteArray) -> bool:
	arme = not octets.is_empty() and simulation.jouer_replay(octets)
	visible = arme and _voulu
	if arme:
		_voiture.afficher(simulation)
	return arme


func desarmer() -> void:
	arme = false
	visible = false


var _voulu := true  # touche G


func basculer() -> void:
	_voulu = not _voulu
	visible = arme and _voulu


func est_voulu() -> bool:
	return _voulu


# Un pas du fantôme (un par pas du joueur). Sans effet une fois le replay épuisé : le fantôme reste où il est.
func avancer() -> void:
	if arme:
		simulation.pas_replay()


func afficher() -> void:
	if arme and visible:
		_voiture.afficher(simulation)


# Toutes les surfaces de la voiture passent en transparence alpha (les matériaux sont copiés : le modèle d'origine
# n'est pas modifié) et ne projettent plus d'ombre.
func _rendre_transparent(racine: Node) -> void:
	for noeud in racine.find_children("*", "MeshInstance3D", true, false):
		var instance := noeud as MeshInstance3D
		instance.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		if instance.material_override != null:
			instance.material_override = _transparente(instance.material_override)
		elif instance.mesh != null:
			for i in instance.mesh.get_surface_count():
				instance.set_surface_override_material(i, _transparente(instance.get_active_material(i)))


func _transparente(origine: Material) -> StandardMaterial3D:
	var matiere: StandardMaterial3D
	if origine is StandardMaterial3D:
		matiere = (origine as StandardMaterial3D).duplicate()
	else:
		matiere = StandardMaterial3D.new()
	matiere.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	matiere.albedo_color = matiere.albedo_color * COULEUR
	matiere.emission_enabled = false
	return matiere


# ---------------------------------------------------------------- fantôme solide (touche O)

var _pos_prec := Vector3.ZERO
var _cap_prec := 0.0


# Le cap de la voiture : la rotation autour de l'axe vertical.
func _cap() -> float:
	var avant := simulation.rotation() * Vector3(0.0, 0.0, 1.0)
	return atan2(avant.x, avant.z)


# Donne à la simulation du joueur la pose et la vitesse du fantôme (obstacle `id`). La vitesse se déduit du pas qui vient
# d'être joué (1 ms) ; `depart` : première pose, sans vitesse.
func pousser_obstacle(joueur: SimulationStrox, id: int, depart := false) -> void:
	var position := simulation.position()
	var cap := _cap()
	var vitesse := Vector3.ZERO
	var rotation_y := 0.0
	if not depart:
		vitesse = (position - _pos_prec) / PAS
		rotation_y = angle_difference(_cap_prec, cap) / PAS
	joueur.mettre_a_jour_obstacle(id, position, simulation.rotation(), vitesse, rotation_y)
	_pos_prec = position
	_cap_prec = cap
