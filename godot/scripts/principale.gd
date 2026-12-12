extends Node3D
# Scène de conduite (sol plat ; circuit.gd en dérive pour les circuits) : Strox avance par pas fixes de 1 ms, découplés de l'image.
# Ce script lit les commandes, fait avancer la simulation et affiche (voiture, caméra, son, infos).

const PAS := 0.001  # un pas de Strox = 1 ms
const PAS_MAX_PAR_IMAGE := 100  # rattrapage plafonné : si l'image traîne, on laisse le temps filer
const CARROSSERIE_PAR_DEFAUT := "r26"
const HudConduite := preload("res://scripts/course/hud_conduite.gd")

const LEGENDE := """Haut / W / gâchette droite : accélérer
Bas / S / gâchette gauche : freiner, reculer
Gauche, droite / A, D / stick, croix : braquer
R / A (manette) : dernier point de passage
T / Y (manette) : recommencer
C / B (manette) : changer de caméra
P / Start : pause
Échap / Retour (manette) : menu"""

var simulation := SimulationStrox.new()
var reste := 0.0  # temps réel non encore joué, en secondes
var en_pause := false
var reapparition_demandee := false
var images := 0
var hud_conduite: HudConduite = null  # rapport, compte-tours, surface, endurance, contacts
var debug := true  # textes de mise au point (aide des touches, caméra, braquage) : F3 les montre ou les cache
var _f3_avant := false

@onready var voiture: Node3D = $Voiture
@onready var camera: Camera3D = $Camera
@onready var sol: Node3D = get_node_or_null("Sol")
@onready var moteur: AudioStreamPlayer = $Moteur
@onready var infos: Label = $Interface/Infos
@onready var legende: Label = $Interface/Legende


func _ready() -> void:
	var carrosserie := OS.get_environment("GOOFY_CARROSSERIE")
	if carrosserie == "":
		carrosserie = CARROSSERIE_PAR_DEFAUT
	hud_conduite = HudConduite.new()
	$Interface.add_child(hud_conduite)
	_preparer()
	if simulation.has_method("definir_carrosserie"):
		simulation.definir_carrosserie(carrosserie)
	moteur.choisir(carrosserie)
	legende.text = LEGENDE
	_appliquer_debug()
	_afficher(0.0)


# Prépare la simulation (à surcharger : circuit.gd charge une piste).
func _preparer() -> void:
	simulation.creer_sol_plat()


# Texte de course ajouté en tête du HUD (vide sur le sol plat).
func _texte_course() -> String:
	return ""


func _process(delta: float) -> void:
	var f3 := Input.is_physical_key_pressed(KEY_F3)
	if f3 and not _f3_avant:
		debug = not debug
		_appliquer_debug()
	_f3_avant = f3
	if Input.is_action_just_pressed("menu") and _demande_menu():
		return
	if Input.is_action_just_pressed("pause"):
		_demande_pause()
	if Input.is_action_just_pressed("camera"):
		camera.vue_suivante()
	if Input.is_action_just_pressed("recommencer"):
		_recommencer()
	if Input.is_action_just_pressed("reapparaitre"):
		reapparition_demandee = true

	# les commandes sont lues une fois par image et appliquées à chaque pas
	var haut := Input.is_action_pressed("haut")
	var bas := Input.is_action_pressed("bas")
	var gauche := Input.is_action_pressed("gauche")
	var droite := Input.is_action_pressed("droite")
	if Capture.actif():
		var c := Capture.commandes(images)
		haut = c.haut
		bas = c.bas
		gauche = c.gauche
		droite = c.droite
		if images % Capture.IMAGES_PAR_VUE == 0:
			camera.definir_vue(Capture.vue(images))

	if not en_pause:
		reste += delta * _echelle_temps()
		var pas_a_jouer := int(reste / PAS)
		if pas_a_jouer > PAS_MAX_PAR_IMAGE:
			pas_a_jouer = PAS_MAX_PAR_IMAGE
			reste = 0.0
		else:
			reste -= pas_a_jouer * PAS
		_jouer_pas(pas_a_jouer, haut, droite, bas, gauche)
	images += 1
	_afficher(delta)


# Échap (ou Retour de la manette). Vrai : la scène change, la suite de l'image est abandonnée. Le sol plat revient au
# menu ; circuit.gd ouvre la pause.
func _demande_menu() -> bool:
	get_tree().change_scene_to_file("res://scenes/menu.tscn")
	return true


# P (ou Start) : le sol plat bascule la pause ; circuit.gd ouvre le menu de pause.
func _demande_pause() -> void:
	_mettre_en_pause(not en_pause)


func _mettre_en_pause(valeur: bool) -> void:
	en_pause = valeur
	moteur.mettre_en_pause(en_pause)


func _appliquer_debug() -> void:
	infos.visible = debug
	legende.visible = debug


# Facteur appliqué au temps réel avant de le convertir en pas (1 : temps réel). Change le nombre de pas joués par
# image, jamais la durée d'un pas.
func _echelle_temps() -> float:
	return 1.0


# Joue `nombre` pas de 1 ms avec ces commandes (à surcharger : circuit.gd gère le départ, l'arrivée, le replay).
func _jouer_pas(nombre: int, haut: bool, droite: bool, bas: bool, gauche: bool) -> void:
	for i in nombre:
		# la commande de réapparition ne vaut que pour le premier pas
		simulation.pas(haut, droite, bas, gauche, reapparition_demandee)
		reapparition_demandee = false


func _recommencer() -> void:
	if simulation.has_method("recommencer"):
		simulation.recommencer()
	reste = 0.0
	reapparition_demandee = false
	camera.definir_vue(camera.vue)


func _afficher(delta: float) -> void:
	var position := simulation.position()
	var rotation := simulation.rotation()
	voiture.afficher(simulation)
	if sol != null and sol.visible:
		sol.position = Vector3(position.x, 0.0, position.z)
	camera.suivre(position, rotation, delta)

	var son := {}
	if simulation.has_method("moteur_son"):
		son = simulation.moteur_son()
		moteur.mettre_a_jour(son)
	var texte := _texte_course() + "%d km/h" % roundi(simulation.vitesse_kmh())
	texte += "\nCaméra : %s" % camera.nom_vue()
	if simulation.has_method("braquage"):
		texte += "   braquage %+.2f" % simulation.braquage()
	if simulation.has_method("roue_contact"):
		var au_sol := 0
		for i in 4:
			if simulation.roue_contact(i):
				au_sol += 1
		texte += "   roues au sol %d/4" % au_sol
	if simulation.has_method("feu_stop") and simulation.feu_stop():
		texte += "   STOP"
	if en_pause:
		texte += "\nPAUSE"
	infos.text = texte
	hud_conduite.afficher(_donnees_conduite(son), delta)


# Ce que montre le HUD de conduite (hud_conduite.gd) : le rapport et les voyants de moteur_son(), la surface sous la
# voiture. circuit.gd y ajoute l'endurance, le mode et les contacts.
func _donnees_conduite(son: Dictionary) -> Dictionary:
	return {
		"vitesse": roundi(simulation.vitesse_kmh()),
		"rapport": int(son.get("rapport", 0)),
		"voyants": int(son.get("voyants", 0)),
		"surface": String(simulation.surface()) if simulation.has_method("surface") else "route",
	}
