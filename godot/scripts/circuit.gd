extends "res://scripts/principale.gd"
# Un circuit : la piste (fichier .piste), ses maillages d'affichage, son décor, la voiture, les caméras et le son
# de l'étape 2 (la boucle de principale.gd) ; en plus, la course (étape 4) : départ, chrono avec secteurs, arrivée,
# replays et fantôme.
#
# Déroulement : la voiture attend sur la ligne, simulation figée, chrono à 0:00.000. La course démarre à la première
# commande de conduite (accélérer, freiner, braquer) : le pas 0 est joué avec cette commande. Recommencer (T / Y) remet
# en attente ; la réapparition (R / A) est gérée par la simulation (dernier point de passage). À l'arrivée, le replay de
# la course (enregistré par Strox à chaque pas) est écrit dans user://replays/<clé>/derniere.gtrp et, si c'est un record,
# meilleure.gtrp. Le record est rejoué en fantôme par une seconde simulation. « Revoir » rejoue un replay : la simulation
# avance par pas_replay(), les vitesses ×0,5 / ×1 / ×2 changent le nombre de pas par image, jamais la durée d'un pas.
# Rien d'aléatoire : les pas de Strox sont de 1 ms exactement, le chrono est numero_pas × 0,001 s.
#
# Variables d'environnement (développement et captures) : GOOFY_CIRCUIT remplace `cle` ; GOOFY_REPLAY (« meilleure » ou
# « derniere ») lance directement un replay ; GOOFY_REPLAYS change le dossier des replays ; GOOFY_PILOTE=<fichier .cmd>
# joue les commandes du pilote automatique ; GOOFY_ECHELLE_TEMPS (réel > 0) accélère le temps (plus de pas par image) ;
# GOOFY_ENDURANCE=1 lance le mode Endurance.

const Stockage := preload("res://scripts/course/stockage.gd")
const Chrono := preload("res://scripts/course/chrono.gd")
const CommandesCmd := preload("res://scripts/course/commandes_cmd.gd")
const Actions := preload("res://scripts/course/actions.gd")
const HudCourse := preload("res://scripts/course/hud_course.gd")
const Fantome := preload("res://scripts/course/fantome.gd")
const StatsReplay := preload("res://scripts/course/stats_replay.gd")
const Pause := preload("res://ecrans/course/pause.gd")
const Resultats := preload("res://ecrans/course/resultats.gd")
const BarreReplay := preload("res://ecrans/course/barre_replay.gd")
const Statistiques := preload("res://ecrans/course/statistiques.gd")
const Style := preload("res://ecrans/course/style.gd")

# Interface V3.0 : le HUD (hud_course.gd, hud_conduite.gd), la pause, les résultats, la barre de replay et les statistiques
# sont dans ecrans/course/ ; ce script garde toute la logique de course. Point d'entrée (utilisé par l'écran des pistes) :
#   Ecrans.ouvrir("res://scenes/circuit.tscn", {"cle": "spa", "endurance": false, "revoir": ""})
# `revoir` : "" = course, "record" = rejouer meilleure.gtrp, "derniere" = rejouer derniere.gtrp. Quitter = Ecrans.retour()
# (ou retour à l'accueil si la pile est vide). Lancée directement (tests, captures), la scène se fait ouvrir par Ecrans.

enum Etat { ATTENTE, COURSE, ARRIVEE, REPLAY }

const LEGENDE_COURSE := """Haut / W / gâchette droite : accélérer (la course démarre à la première commande)
Bas / S / gâchette gauche : freiner, reculer
Gauche, droite / A, D / stick, croix : braquer
R / A (manette) : dernier point de passage
T / Y (manette) : recommencer
G : afficher / masquer le fantôme
O : fantôme solide (course non comptée pour les records)
V / X (manette) : revoir la dernière course
C / B (manette) : changer de caméra
P / Start : pause
Échap / Retour (manette) : menu"""
const LEGENDE_REPLAY := """P / Start : pause
1, 2, 3 : vitesse ×0,5, ×1, ×2
T / Y (manette) : recommencer la lecture
C / B (manette) : changer de caméra
Échap / Retour (manette) : menu"""
const REGLAGES_ENDURANCE := [5.0, 5.0, 5.0]  # réservoir, moteur, pneus : les réglages par défaut du jeu (game/mod/apex-endurance.js, 15 points)
const DUREE_NOTICE := 4000  # ms
const INDICE_PAS := 9000  # l'indice « atteignez le premier point de passage » reste 9 s de course
const VITESSES_REPLAY := {"vitesse_demi": 0.5, "vitesse_normale": 1.0, "vitesse_double": 2.0}

# La clé du circuit : coaster, dijon, forest, monaco, montbeliard, spa ou strasbourg.
@export var cle := "spa"
# « meilleure » ou « derniere » : lance directement ce replay (le menu : « Revoir le record »).
@export var replay_initial := ""
# Vrai : la piste se joue en mode Endurance (carburant, pneus, stands) avec les réglages par défaut du jeu ; aucun
# record ni replay n'est enregistré ni comparé (le menu : la case « Endurance »).
@export var endurance := false

# Les matières du décor, par rôle (les couleurs sont dans les sommets, linéaires comme dans le jeu).
const RUGOSITE_DECOR := {"sol": 1.0, "decor": 0.9}
const DOSSIER_ASSETS := "res://assets/"

# Environnement du terrain des pistes sans décor (ete, hiver, desert, riviera) : celui du fichier .piste (pistes
# officielles) ; « ete » par défaut si le fichier n'en porte pas. Variable d'environnement GOOFY_ENVIRONNEMENT : la remplace.
@export var environnement := "ete"
const GRAINE_TERRAIN := 2024

var _arrivee_traitee := false
var _boite_pieces := AABB()  # emprise des pièces affichées (monde)

var _etat := Etat.ATTENTE
var _hud: HudCourse = null
var _fantome: Fantome = null
var _piste_chargee := false
var _record := {}  # le record valide pour cette version de la piste : {octets, pas_arrivee, passages} ({} si aucun)
var _ref := {}  # le record qui sert de référence à la course en cours (celui d'avant la course : un nouveau record ne se compare pas à lui-même)
var _derniere := {}  # la dernière course finie de cette session : même format
var _passages := PackedInt32Array()  # temps cumulés des points franchis dans la course en cours
var _points_vus := 0
var _replay := {}  # le replay en lecture
var _replay_nom := ""
var _replay_fini := false
var _vitesse_replay := 1.0
var _pilote := {}  # commandes du pilote automatique (GOOFY_PILOTE), vide en conduite normale
var _pilote_curseur := 0
var _echelle_env := 1.0
var _solide := false  # touche O : le fantôme est un obstacle pour le joueur
var _obstacle := -1  # l'identifiant de l'obstacle du fantôme dans la simulation du joueur (-1 : aucun)
var _non_comptee := false  # la course en cours ne compte pas pour les records (fantôme solide)
var _contacts_vus := 0
var _notice := ""  # un message passager du bas de l'écran
var _notice_fin := 0
var _par_ecrans := false  # ouverte par Ecrans.ouvrir (sinon : lancée directement, elle se fait ouvrir par Ecrans)
var _pause: Pause
var _resultats: Resultats
var _barre: BarreReplay
var _stats_fenetre: Statistiques
var _cible_replay := -1  # saut dans un replay : le pas visé (le replay est rejoué depuis le départ jusqu'à lui)
var _stats_octets := PackedByteArray()  # le replay dont les statistiques sont calculées
var _stats_cache := {}  # nom du replay -> statistiques déjà calculées
var _stats_ouvertes := false
var _quitte := false
var _ignorer_menu := false


# Hook de Ecrans : lit les données d'ouverture {cle, endurance, revoir}.
func preparer(donnees: Dictionary) -> void:
	_par_ecrans = true
	cle = String(donnees.get("cle", cle))
	endurance = bool(donnees.get("endurance", endurance))
	var revoir := String(donnees.get("revoir", ""))
	match revoir:
		"record":
			replay_initial = "meilleure"
		"derniere":
			replay_initial = "derniere"
		_:
			if revoir != "":
				replay_initial = revoir


func _ready() -> void:
	if not _par_ecrans:
		# lancée directement (tests, captures, ancien menu) : on se fait ouvrir par Ecrans (pile, Échap, focus)
		set_process(false)
		var donnees := {"cle": cle, "endurance": endurance, "revoir": replay_initial}
		Ecrans.ouvrir.call_deferred(scene_file_path, donnees)
		queue_free()
		return
	debug = false
	super()
	_maj_legende()
	# un écran caché par Ecrans (réglages ouverts par-dessus) cache aussi son interface
	visibility_changed.connect(func() -> void: ($Interface as CanvasLayer).visible = visible)


# Écran du socle : le focus à l'ouverture va au bouton utile (pause, résultats, statistiques), sinon nulle part.
func premier_focus() -> Control:
	if _stats_fenetre != null and _stats_fenetre.visible:
		return _stats_fenetre.premier_focus()
	if _pause != null and _pause.visible:
		return _pause.premier_focus()
	if _resultats != null and _resultats.visible:
		return _resultats.premier_focus()
	return null


# Échap / B : la course les gère elle-même (pause, retour) ; Ecrans ne doit jamais dépiler la course à ma place.
func gerer_retour() -> bool:
	return true


func _preparer() -> void:
	var cle_env := OS.get_environment("GOOFY_CIRCUIT")
	if cle_env != "":
		cle = cle_env
	if OS.get_environment("GOOFY_ENDURANCE") == "1":
		endurance = true
	camera.far = 8000.0
	Actions.enregistrer()
	_creer_hud()
	var echelle := OS.get_environment("GOOFY_ECHELLE_TEMPS")
	if echelle.is_valid_float() and float(echelle) > 0.0:
		_echelle_env = float(echelle)
	var chemin := "res://assets/pistes/%s.piste" % cle
	var octets := FileAccess.get_file_as_bytes(chemin)
	if octets.is_empty() or not simulation.charger_piste(octets):
		push_error("circuit : piste %s illisible ou invalide (%s)" % [chemin, error_string(FileAccess.get_open_error())])
		simulation.creer_sol_plat()
		return
	_piste_chargee = true
	if endurance:
		# mode Endurance : ni record ni fantôme (la voiture n'a pas la même physique), réglages par défaut du jeu
		simulation.activer_endurance(REGLAGES_ENDURANCE[0], REGLAGES_ENDURANCE[1], REGLAGES_ENDURANCE[2])
		_record = {}
	else:
		_record = Stockage.valide(cle, "meilleure", simulation)
	_ref = _record
	var pilote := OS.get_environment("GOOFY_PILOTE")
	if pilote != "":
		_pilote = CommandesCmd.lire(pilote)
		if _pilote.is_empty():
			push_error("circuit : commandes du pilote illisibles (%s)" % pilote)
	_creer_fantome(octets)
	_afficher_pieces()
	_afficher_decor()
	var demande := OS.get_environment("GOOFY_REPLAY")
	if demande == "":
		demande = replay_initial
	if demande != "" and not _lancer_replay(demande, Stockage.lire(cle, demande)):
		push_warning("circuit : replay « %s » absent ou d'une autre version de la piste" % demande)


func _creer_hud() -> void:
	var couche := $Interface as CanvasLayer
	_hud = HudCourse.new()
	couche.add_child(_hud)
	couche.move_child(_hud, 0)
	_hud.secteur_clique.connect(_chapitre)
	# la pause est derrière le HUD (le chrono reste net), les autres écrans devant
	_pause = Pause.new()
	couche.add_child(_pause)
	couche.move_child(_pause, 0)
	_pause.reprendre_demande.connect(_fermer_pause)
	_pause.recommencer_demande.connect(func() -> void:
		_fermer_pause()
		_recommencer())
	_pause.parametres_demande.connect(_ouvrir_parametres)
	_pause.quitter_demande.connect(_quitter)
	_resultats = Resultats.new()
	_barre = BarreReplay.new()
	_stats_fenetre = Statistiques.new()
	for ecran in [_barre, _resultats, _stats_fenetre]:
		couche.add_child(ecran)
	_resultats.recommencer_demande.connect(_recommencer)
	_resultats.revoir_demande.connect(_revoir_derniere)
	_resultats.statistiques_demande.connect(_statistiques_de_la_derniere)
	_resultats.menu_demande.connect(_quitter)
	_barre.retour_demande.connect(_quitter)
	_barre.statistiques_demande.connect(_ouvrir_statistiques)
	_barre.parametres_demande.connect(_ouvrir_parametres)
	_barre.lecture_demandee.connect(func() -> void: _mettre_en_pause(not en_pause))
	_barre.vitesse_demandee.connect(func(v: float) -> void: _vitesse_replay = v)
	_barre.saut_demande.connect(_sauter_a)
	_barre.camera_demandee.connect(func(v: int) -> void: camera.definir_vue(v))
	_stats_fenetre.fermee.connect(func() -> void: _stats_ouvertes = false)
	# les infos de mise au point (F3) passent sous le chrono
	infos.offset_top = 124.0
	infos.offset_bottom = 260.0
	legende.offset_top = -250.0


# Le fantôme : seconde simulation de la même piste, armée avec le record s'il y en a un.
func _creer_fantome(octets_piste: PackedByteArray) -> void:
	_fantome = Fantome.new()
	add_child(_fantome)
	if not _fantome.charger_piste(octets_piste):
		push_error("circuit : le fantôme n'a pas pu charger la piste")
		return
	_armer_fantome()


func _armer_fantome() -> void:
	if _fantome == null:
		return
	if _record.is_empty() or not _fantome.armer(_record["octets"]):
		_fantome.desarmer()


func _maj_legende() -> void:
	legende.text = LEGENDE_REPLAY if _etat == Etat.REPLAY else LEGENDE_COURSE


# Un MeshInstance3D par pièce posée. Chaque glb n'est chargé qu'une fois ; le maillage d'un type est retrouvé par
# son nom dans la scène importée (« circuits/<cle>/<cle>.glb#<Maillage> »).
func _afficher_pieces() -> void:
	var conteneur := Node3D.new()
	conteneur.name = "Pieces"
	add_child(conteneur)
	var scenes := {}  # chemin du glb -> scène instanciée (gardée pour que les maillages restent valides)
	var maillages := {}  # affichage -> Mesh
	var posees := 0
	_boite_pieces = AABB()
	var premiere := true
	for piece in simulation.pieces_affichage():
		var affichage: String = piece["affichage"]
		if not maillages.has(affichage):
			maillages[affichage] = _maillage(affichage, scenes)
		var maillage: Mesh = maillages[affichage]
		if maillage == null:
			continue
		var instance := MeshInstance3D.new()
		instance.mesh = maillage
		instance.transform = Transform3D(Basis(piece["rotation"]), piece["position"])
		conteneur.add_child(instance)
		var boite := instance.transform * maillage.get_aabb()
		_boite_pieces = boite if premiere else _boite_pieces.merge(boite)
		premiere = false
		posees += 1
	print("circuit %s : %d pièces affichées (%d maillages)" % [cle, posees, maillages.size()])


func _maillage(affichage: String, scenes: Dictionary) -> Mesh:
	var parties := affichage.split("#")
	var chemin := DOSSIER_ASSETS + parties[0]
	if not scenes.has(chemin):
		var paquet := load(chemin) as PackedScene if ResourceLoader.exists(chemin) else null
		scenes[chemin] = paquet.instantiate() if paquet != null else null
		if paquet == null:
			push_error("circuit : %s introuvable (importez le projet : godot --headless --path godot --import)" % chemin)
	var racine := scenes[chemin] as Node
	if racine == null or parties.size() < 2:
		return null
	var noeud := racine.find_child(parties[1], true, false) as MeshInstance3D
	if noeud == null:
		push_error("circuit : maillage « %s » absent de %s" % [parties[1], chemin])
		return null
	return noeud.mesh


# Le décor de goofy-logic (Monaco, villes, Forest Speedway), construit en Rust comme dans essai_decor.gd. Sans décor
# (Goofy Coaster), le sol quadrillé reste affiché.
func _afficher_decor() -> void:
	var decors := DecorCircuit.new()
	var octets := FileAccess.get_file_as_bytes("res://assets/decors/%s/%s.json" % [cle, cle]) if cle in decors.circuits() else PackedByteArray()
	if octets.is_empty():
		_afficher_terrain()
		return
	var conteneur := Node3D.new()
	conteneur.name = "Decor"
	add_child(conteneur)
	for partie in decors.construire(cle, octets):
		var instance := MeshInstance3D.new()
		instance.name = String(partie["materiau"]).capitalize()
		instance.mesh = partie["maillage"]
		var matiere := StandardMaterial3D.new()
		matiere.vertex_color_use_as_albedo = true
		matiere.roughness = RUGOSITE_DECOR[partie["materiau"]]
		instance.material_override = matiere
		instance.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON if partie["ombre"] else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		conteneur.add_child(instance)
	sol.visible = false


# Le terrain (collines, montagnes, forêts : TerrainCircuit, visuel seulement) autour de l'emprise des pièces. Le sol
# plat reste à y = 0 sous la piste : il est réduit à l'emprise + 30 m, là où le terrain commence.
func _afficher_terrain() -> void:
	var env := OS.get_environment("GOOFY_ENVIRONNEMENT")
	if env == "":
		env = simulation.environnement_piste()
	if env == "":
		env = environnement
	var boite := _boite_pieces
	if boite.size == Vector3.ZERO:
		boite = AABB(Vector3(-20, 0, -20), Vector3(40, 5, 40))
	var constructeur := TerrainCircuit.new()
	var debut := Time.get_ticks_msec()
	var parties: Array = constructeur.construire(env, boite.position, boite.end, GRAINE_TERRAIN)
	if parties.is_empty():
		return
	print("circuit %s : terrain %s construit en %d ms, %s" % [cle, env, Time.get_ticks_msec() - debut, constructeur.statistiques()])
	var conteneur := Node3D.new()
	conteneur.name = "Terrain"
	add_child(conteneur)
	for partie in parties:
		var instance := MeshInstance3D.new()
		instance.name = String(partie["materiau"]).capitalize()
		instance.mesh = partie["maillage"]
		var matiere := StandardMaterial3D.new()
		matiere.vertex_color_use_as_albedo = true
		matiere.roughness = RUGOSITE_DECOR[partie["materiau"]]
		instance.material_override = matiere
		instance.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON if partie["ombre"] else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		conteneur.add_child(instance)
	if sol != null and sol is MeshInstance3D and sol.mesh is PlaneMesh:
		var plan := (sol.mesh as PlaneMesh).duplicate() as PlaneMesh
		plan.size = Vector2(boite.size.x + 60.0, boite.size.z + 60.0)
		sol.mesh = plan
		sol.position = Vector3(boite.position.x + boite.size.x * 0.5, 0.0, boite.position.z + boite.size.z * 0.5)


# ---------------------------------------------------------------- entrées

func _process(delta: float) -> void:
	if _quitte:
		return
	_ignorer_menu = false
	# les fenêtres ouvertes se ferment avec B / Échap avant tout
	if Input.is_action_just_pressed("ui_cancel"):
		if _stats_fenetre.visible:
			_stats_fenetre.fermer()
			_ignorer_menu = true
		elif _pause.visible:
			_fermer_pause()
			_ignorer_menu = true
		elif _resultats.visible:
			_quitter()
			return
	if _fantome != null and Input.is_action_just_pressed("fantome"):
		_fantome.basculer()
	if Input.is_action_just_pressed("solide"):
		_basculer_solide()
	if Input.is_action_just_pressed("revoir") and (_etat == Etat.ATTENTE or _etat == Etat.ARRIVEE):
		_revoir_derniere()
	if _etat == Etat.REPLAY:
		for action in VITESSES_REPLAY:
			if Input.is_action_just_pressed(action):
				_vitesse_replay = VITESSES_REPLAY[action]
		_avancer_vers_cible()
	super(delta)


# Échap / Retour de la manette : la pause en course, quitter en replay et sur l'écran d'arrivée.
func _demande_menu() -> bool:
	if _ignorer_menu or (_stats_fenetre != null and _stats_fenetre.visible):
		return false
	if _etat == Etat.REPLAY or _resultats.visible:
		_quitter()
		return true
	_basculer_pause()
	return false


# P / Start : la pause en course, lecture / pause en replay.
func _demande_pause() -> void:
	if _resultats.visible:
		return
	if _etat == Etat.REPLAY:
		_mettre_en_pause(not en_pause)
	else:
		_basculer_pause()


# ---------------------------------------------------------------- pause et sortie

func _basculer_pause() -> void:
	if _pause.visible:
		_fermer_pause()
	else:
		_ouvrir_pause()


func _ouvrir_pause() -> void:
	if not _piste_chargee or _etat == Etat.REPLAY or _resultats.visible:
		return
	var texte_record := Style.temps(int(_record["pas_arrivee"])) if not _record.is_empty() else ""
	_pause.configurer(simulation.nom_piste(), texte_record)
	_pause.ouvrir()
	_mettre_en_pause(true)


func _fermer_pause() -> void:
	_pause.fermer()
	_mettre_en_pause(false)
	if _stats_fenetre.visible:
		return
	get_viewport().gui_release_focus()


func _ouvrir_parametres() -> void:
	if ResourceLoader.exists(Pause.CHEMIN_PARAMETRES):
		Ecrans.ouvrir(Pause.CHEMIN_PARAMETRES)


# Quitter : retour à l'écran qui a ouvert la course (la page de la piste), ou à l'accueil si la pile est vide.
func _quitter() -> void:
	_quitte = true
	_pause.fermer()
	if Ecrans.ecran_courant() == self and Ecrans.profondeur() > 1:
		Ecrans.retour()
		return
	Ecrans.revenir_a_l_accueil()
	if Ecrans.chemin_accueil == "":
		get_tree().change_scene_to_file("res://scenes/menu.tscn")


func _echelle_temps() -> float:
	return _echelle_env * (_vitesse_replay if _etat == Etat.REPLAY else 1.0)


# ---------------------------------------------------------------- collisions avec le fantôme (touche O)

# Vrai si la course en cours peut devenir un record : ni endurance, ni fantôme solide.
func _compte_pour_records() -> bool:
	return not endurance and not _non_comptee


func _basculer_solide() -> void:
	if _etat == Etat.REPLAY or not _piste_chargee:
		return
	if endurance:
		_dire(tr("NOTICE_SOLIDE_ENDURANCE"))
		return
	if _solide:
		_desactiver_solide()
		_dire(tr("NOTICE_SOLIDE_COUPE"))
		return
	if _fantome == null or not _fantome.arme:
		_dire(tr("NOTICE_SOLIDE_SANS_RECORD"))
		return
	_activer_solide()
	_dire(tr("NOTICE_SOLIDE_ACTIF"))


# Le fantôme devient un obstacle de la simulation du joueur (une seule fois : l'ancien est retiré s'il existe).
func _activer_solide() -> void:
	if _obstacle >= 0:
		simulation.retirer_obstacle(_obstacle)
	_obstacle = simulation.ajouter_obstacle()
	_solide = _obstacle >= 0
	if _solide:
		_fantome.pousser_obstacle(simulation, _obstacle, true)
	_contacts_vus = 0


func _desactiver_solide() -> void:
	if _obstacle >= 0:
		simulation.retirer_obstacle(_obstacle)
	_obstacle = -1
	_solide = false


# Un pas du fantôme, puis (s'il est solide) sa pose et sa vitesse pour le prochain pas du joueur.
func _avancer_fantome() -> void:
	_fantome.avancer()
	if _obstacle >= 0:
		_fantome.pousser_obstacle(simulation, _obstacle)


func _dire(texte: String) -> void:
	_notice = texte
	_notice_fin = Time.get_ticks_msec() + DUREE_NOTICE


# ---------------------------------------------------------------- la course

func _jouer_pas(nombre: int, haut: bool, droite: bool, bas: bool, gauche: bool) -> void:
	if not _piste_chargee:
		super(nombre, haut, droite, bas, gauche)
		return
	match _etat:
		Etat.REPLAY:
			_jouer_replay(nombre)
			return
		Etat.ARRIVEE:
			# la voiture roule sur son erre, sans commande ; le replay est déjà enregistré
			reapparition_demandee = false
			for i in nombre:
				simulation.pas(false, false, false, false, false)
				_avancer_fantome()
			return
		Etat.ATTENTE:
			# la simulation reste figée jusqu'à la première commande de conduite
			reapparition_demandee = false
			if _pilote.is_empty() and not (haut or droite or bas or gauche):
				return
			_etat = Etat.COURSE
	for i in nombre:
		if not _pilote.is_empty():
			var c := _commande_pilote(simulation.numero_pas())
			haut = c[0]
			droite = c[1]
			bas = c[2]
			gauche = c[3]
			reapparition_demandee = c[4]
		if _obstacle >= 0:
			_non_comptee = true
		simulation.pas(haut, droite, bas, gauche, reapparition_demandee)
		reapparition_demandee = false
		_avancer_fantome()
		_suivre_passages()
		if simulation.pas_arrivee() >= 0:
			_terminer_course()
			break


# Les commandes du pilote automatique à ce pas : [haut, droite, bas, gauche, reset].
func _commande_pilote(pas: int) -> Array:
	if pas >= int(_pilote["duree"]):
		return [false, false, false, false, false]
	_pilote_curseur = CommandesCmd.a_ce_pas(_pilote["segments"], _pilote_curseur, pas)
	var c: Array = _pilote["segments"][_pilote_curseur]
	return [c[1] != 0, c[2] != 0, c[3] != 0, c[4] != 0, c[5] != 0]


# Les points de passage franchis : le secteur fini compte pour les meilleurs secteurs de la session.
func _suivre_passages() -> void:
	var points := simulation.prochain_point()
	if points == _points_vus:
		return
	_points_vus = points
	var passages := simulation.passages()
	for k in range(_passages.size(), passages.size()):
		if not _compte_pour_records():
			break
		Chrono.noter_secteur(cle, k, Chrono.duree(passages, k))
	_passages = passages


func _terminer_course() -> void:
	_etat = Etat.ARRIVEE
	var arrivee := simulation.pas_arrivee()
	_suivre_passages()
	if _compte_pour_records():
		Chrono.noter_secteur(cle, _passages.size(), arrivee - (_passages[_passages.size() - 1] if _passages.size() > 0 else 0))
	var ecran := {"surtitre": "RESULTATS_ARRIVEE", "temps": arrivee, "cle": cle, "passages": _passages, "arrivee": arrivee,
		"ref_passages": _ref["passages"] if not _ref.is_empty() else PackedInt32Array(), "ref_arrivee": int(_ref["pas_arrivee"]) if not _ref.is_empty() else -1,
		"course": true, "revoir": false, "statistiques": false, "record": int(_ref["pas_arrivee"]) if not _ref.is_empty() else -1}
	if not _compte_pour_records():
		# Endurance ou fantôme solide : la course n'est ni enregistrée ni comparée au record
		var raison := tr("RESULTATS_NOTE_ENDURANCE") if endurance else tr("RESULTATS_NOTE_SOLIDE")
		print("circuit %s : arrivée %s (%d pas), %s" % [cle, Chrono.formater(arrivee), arrivee, raison])
		ecran["note"] = raison
		ecran["record"] = -1
		_resultats.montrer(ecran)
		return
	var cette_course := Stockage.depuis_octets(simulation.replay_octets(), simulation)
	if cette_course.is_empty() or int(cette_course["pas_arrivee"]) != arrivee:
		push_error("circuit : le replay de la course n'est pas valide, rien n'est enregistré")
		ecran["note"] = tr("RESULTATS_NOTE_REPLAY")
		_resultats.montrer(ecran)
		return
	Stockage.ecrire(cle, "derniere", cette_course["octets"])
	_derniere = cette_course
	var detail := ""
	ecran["revoir"] = true
	ecran["statistiques"] = true
	if _record.is_empty():
		detail = "Nouveau record"
		ecran["nouveau_record"] = true
	else:
		var ecart := arrivee - int(_record["pas_arrivee"])
		ecran["ecart"] = ecart
		ecran["nouveau_record"] = ecart < 0
		detail = "Écart au record : %s" % Chrono.ecart(ecart)
	if _record.is_empty() or arrivee < int(_record["pas_arrivee"]):
		if Stockage.ecrire(cle, "meilleure", cette_course["octets"]):
			_record = cette_course
	print("circuit %s : arrivée %s (%d pas), %s" % [cle, Chrono.formater(arrivee), arrivee, detail])
	_resultats.montrer(ecran)


# ---------------------------------------------------------------- les replays

func _revoir_derniere() -> void:
	if _derniere.is_empty():
		_derniere = Stockage.valide(cle, "derniere", simulation)
	if _derniere.is_empty() or not _lancer_replay("derniere", _derniere["octets"]):
		push_warning("circuit : aucune course à revoir")


# Lance la lecture d'un replay (octets) : la simulation repart du départ et avance par pas_replay().
func _lancer_replay(nom: String, octets: PackedByteArray) -> bool:
	var infos := Stockage.depuis_octets(octets, simulation)
	if infos.is_empty() or not simulation.jouer_replay(octets):
		return false
	_desactiver_solide()
	_replay = infos
	_replay_nom = nom
	_replay_fini = false
	_cible_replay = -1
	_etat = Etat.REPLAY
	_fantome.desarmer()
	_resultats.cacher()
	_apres_remise_au_depart()
	_maj_legende()
	return true


func _jouer_replay(nombre: int) -> void:
	if _replay_fini:
		return
	for i in nombre:
		if not simulation.pas_replay() or simulation.pas_arrivee() >= 0:
			_finir_replay()
			break


func _finir_replay() -> void:
	_replay_fini = true
	var arrivee := int(_replay["pas_arrivee"])
	var record := int(_record["pas_arrivee"]) if not _record.is_empty() and _replay_nom != "meilleure" else -1
	_resultats.montrer({"surtitre": "RESULTATS_FIN_REPLAY", "temps": arrivee, "cle": cle, "record": record,
		"ecart": arrivee - record if record >= 0 else 0, "passages": _replay["passages"], "arrivee": arrivee,
		"ref_passages": _record["passages"] if record >= 0 else PackedInt32Array(), "ref_arrivee": record, "course": false,
		"revoir": false, "statistiques": true, "texte_recommencer": "RESULTATS_REJOUER"})


# Saut dans le replay : il repart du départ et rejoue jusqu'au pas visé (déterministe : c'est le même rejeu que la
# lecture, par pas_replay(), seulement plus vite). Un chapitre = le début d'un secteur.
func _sauter_a(pas: int) -> void:
	if _etat != Etat.REPLAY:
		return
	pas = clampi(pas, 0, maxi(int(_replay["pas_arrivee"]) - 1, 0))
	if pas < simulation.numero_pas() or _replay_fini:
		_lancer_replay(_replay_nom, _replay["octets"])
	_cible_replay = pas


func _chapitre(index: int) -> void:
	var passages: PackedInt32Array = _replay.get("passages", PackedInt32Array())
	if index == 0:
		_sauter_a(0)
	elif index - 1 < passages.size():
		_sauter_a(passages[index - 1])


# Rejoue vers le pas visé par un saut, par tranches de 20 000 pas par image (aussi quand la lecture est en pause).
func _avancer_vers_cible() -> void:
	if _cible_replay < 0:
		return
	var restant := _cible_replay - simulation.numero_pas()
	if restant <= 0 or _replay_fini:
		_cible_replay = -1
		return
	for i in mini(restant, 20000):
		if not simulation.pas_replay() or simulation.pas_arrivee() >= 0:
			_cible_replay = -1
			return


func _nom_replay() -> String:
	return tr("REPLAY_NOM_RECORD") if _replay_nom == "meilleure" else tr("REPLAY_NOM_DERNIERE")


# Les statistiques du replay en cours (calculées une fois, en GDScript : voir stats_replay.gd).
func _ouvrir_statistiques() -> void:
	if _etat != Etat.REPLAY or _stats_fenetre.visible:
		return
	_stats_fenetre.ouvrir(_nom_replay())
	_stats_ouvertes = true
	var cle_cache := "%s|%s|%d" % [cle, _replay_nom, _replay["pas_arrivee"]]
	if not _stats_cache.has(cle_cache):
		var octets_piste := FileAccess.get_file_as_bytes("res://assets/pistes/%s.piste" % cle)
		_stats_cache[cle_cache] = await StatsReplay.calculer(get_tree(), octets_piste, _replay["octets"])
	if is_instance_valid(_stats_fenetre) and _stats_fenetre.visible:
		_stats_fenetre.fournir(_stats_cache[cle_cache])


# « Statistiques » de l'écran d'arrivée : la dernière course est rejouée jusqu'à la fin (en pause) et la fenêtre s'ouvre.
func _statistiques_de_la_derniere() -> void:
	if _etat != Etat.REPLAY:
		if _derniere.is_empty():
			_derniere = Stockage.valide(cle, "derniere", simulation)
		if _derniere.is_empty() or not _lancer_replay("derniere", _derniere["octets"]):
			return
	_resultats.cacher()
	_cible_replay = maxi(int(_replay["pas_arrivee"]) - 1, 0)
	_mettre_en_pause(true)
	_ouvrir_statistiques()


# Après une remise au départ : l'affichage repart de zéro (caméra, temps non joué, moteur).
func _apres_remise_au_depart() -> void:
	reste = 0.0
	reapparition_demandee = false
	_arrivee_traitee = false
	simulation.definir_moteur_en_marche(true)
	camera.definir_vue(camera.vue)


func _recommencer() -> void:
	if not _piste_chargee:
		super()
		return
	if _etat == Etat.REPLAY:
		# recommencer la lecture
		_lancer_replay(_replay_nom, _replay["octets"])
		return
	super()
	_etat = Etat.ATTENTE
	_non_comptee = false
	_contacts_vus = 0
	if endurance:
		simulation.activer_endurance(REGLAGES_ENDURANCE[0], REGLAGES_ENDURANCE[1], REGLAGES_ENDURANCE[2])
	_passages = PackedInt32Array()
	_points_vus = 0
	_pilote_curseur = 0
	_resultats.cacher()
	_ref = _record
	_armer_fantome()
	if _solide:
		_activer_solide()
	_apres_remise_au_depart()
	_maj_legende()


# ---------------------------------------------------------------- l'affichage

func _afficher(delta: float) -> void:
	# comme le jeu : le moteur ne tourne que pour une voiture pas arrivée
	var arrivee := simulation.pas_arrivee() >= 0
	if arrivee != _arrivee_traitee:
		_arrivee_traitee = arrivee
		simulation.definir_moteur_en_marche(not arrivee)
	if _fantome != null:
		_fantome.afficher()
	if _hud != null and _piste_chargee:
		_hud.afficher(_donnees_hud())
		_afficher_replay()
		_snaps_traiter()
	super(delta)


# La barre de lecture et la courbe des statistiques (en replay seulement).
func _afficher_replay() -> void:
	var replay := _etat == Etat.REPLAY
	if not replay:
		if _barre.visible:
			_barre.fermer()
		return
	_barre.ouvrir()
	var pas := simulation.numero_pas()
	_barre.afficher({"temps": pas, "duree": int(_replay["pas_arrivee"]), "chapitres": _replay["passages"], "en_pause": en_pause,
		"vitesse": _vitesse_replay, "vue": camera.vue, "nom": _nom_replay(), "temps_total": Style.temps(int(_replay["pas_arrivee"]))})
	_stats_fenetre.suivre(pas)


# Ce que montre le HUD : le temps, les secteurs et l'écart au record (ou, en replay du record lui-même, aucun écart).
func _donnees_hud() -> Dictionary:
	var temps := simulation.numero_pas()
	var arrivee := simulation.pas_arrivee()
	var passages := _passages
	var titre := simulation.nom_piste()
	var ref_passages := PackedInt32Array()
	var ref_arrivee := -1
	var reference := _record if _etat == Etat.REPLAY else _ref  # en replay : le record actuel ; en course : celui d'avant la course
	if not reference.is_empty() and not (_etat == Etat.REPLAY and _replay_nom == "meilleure"):
		ref_passages = reference["passages"]
		ref_arrivee = int(reference["pas_arrivee"])
	if arrivee >= 0:
		temps = arrivee
	if _etat == Etat.REPLAY:
		passages = PackedInt32Array()
		for p in _replay["passages"]:
			if p <= temps:
				passages.append(p)
		titre = tr("CHRONO_REPLAY") % _nom_replay()
	elif _etat == Etat.ATTENTE:
		titre = tr("CHRONO_PRET")
	elif _etat == Etat.ARRIVEE:
		titre = tr("CHRONO_TERMINE")
	else:
		titre = tr("CHRONO_EN_COURS")
	# l'écart en direct : au dernier point franchi (ou à l'arrivée) par rapport au record
	var cumul := Chrono.cumuls(passages, arrivee)
	var ref := Chrono.cumuls(ref_passages, ref_arrivee)
	var ecart := ""
	var signe := 0
	if not cumul.is_empty() and cumul.size() <= ref.size():
		var diff := cumul[cumul.size() - 1] - ref[cumul.size() - 1]
		ecart = Chrono.ecart(diff)
		signe = -1 if diff < 0 else (1 if diff > 0 else 0)
	return {
		"titre": titre, "temps": temps, "record": ref_arrivee if _etat != Etat.REPLAY or _replay_nom != "meilleure" else int(_record["pas_arrivee"]),
		"ecart": ecart, "ecart_signe": signe, "total": simulation.nombre_points(), "passages": passages, "arrivee": arrivee,
		"ref_passages": ref_passages, "ref_arrivee": ref_arrivee, "course": _etat != Etat.REPLAY, "cle": cle,
		"points": simulation.prochain_point(), "replay": _etat == Etat.REPLAY,
		"indice": not en_pause and (_etat == Etat.ATTENTE or _etat == Etat.COURSE) and simulation.prochain_point() == 0 and temps < INDICE_PAS,
	}


func _texte_course() -> String:
	var texte := "%d / %d points" % [mini(simulation.prochain_point(), simulation.nombre_points()), simulation.nombre_points()]
	if _etat == Etat.REPLAY:
		texte = "REPLAY x%s   %s" % [_texte_vitesse(), texte]
	elif _etat == Etat.ATTENTE:
		texte += "   en attente du départ"
	if _fantome != null and _fantome.arme:
		texte += "   fantôme %s" % ("affiché" if _fantome.est_voulu() else "masqué")
	return simulation.nom_piste() + "\n" + texte + "\n"


func _texte_vitesse() -> String:
	return "0,5" if _vitesse_replay < 1.0 else str(int(_vitesse_replay))


# Le HUD de conduite : en plus du rapport, des voyants et de la surface, l'endurance, le mode et les contacts.
func _donnees_conduite(son: Dictionary) -> Dictionary:
	var d := super(son)
	if endurance and simulation.has_method("endurance_etat"):
		d["endurance"] = simulation.endurance_etat()
	d["replay"] = _etat == Etat.REPLAY
	var mode := ""
	if endurance:
		mode = tr("MODE_ENDURANCE")
	elif _solide:
		mode = tr("MODE_SOLIDE")
	elif _non_comptee:
		mode = tr("MODE_NON_COMPTEE")
	if _notice != "" and Time.get_ticks_msec() < _notice_fin:
		mode = _notice if mode == "" else mode + "\n" + _notice
	d["mode"] = mode
	if simulation.has_method("contacts"):
		var contacts: int = simulation.contacts()
		d["contact"] = contacts > _contacts_vus
		_contacts_vus = contacts
	return d


# ---------------------------------------------------------------- captures d'écran (développement)

# GOOFY_SNAP="quoi:n:fichier.png,..." enregistre l'image affichée (sans Movie Maker) : `abs` à l'image n ; `fin` n images après
# l'apparition de l'écran d'arrivée ; `replay` n images après le début d'un replay ; `pause` ouvre la pause à l'image n et
# enregistre 5 images plus tard ; `stats` ouvre les statistiques n images après le début du replay et enregistre 40 images
# plus tard. L'ouverture de la pause et des statistiques est faite ici pour les captures seulement.
var _snaps: Array = []
var _snaps_lus := false
var _img_fin := -1
var _img_replay := -1


func _snaps_traiter() -> void:
	if not _snaps_lus:
		_snaps_lus = true
		for entree in OS.get_environment("GOOFY_SNAP").split(",", false):
			var parties := entree.split(":", false, 2)
			if parties.size() == 3:
				_snaps.append([parties[0], int(parties[1]), parties[2]])
	if _img_fin < 0 and _resultats.visible:
		_img_fin = images
	if _img_replay < 0 and _etat == Etat.REPLAY:
		_img_replay = images
	for s in _snaps.duplicate():
		var quoi: String = s[0]
		var n: int = s[1]
		var fait := false
		match quoi:
			"abs":
				fait = images == n
			"fin":
				fait = _img_fin >= 0 and images == _img_fin + n
			"replay":
				fait = _img_replay >= 0 and images == _img_replay + n
			"pause":
				if images == n:
					_ouvrir_pause()
				fait = images == n + 5
			"stats":
				if _img_replay >= 0 and images == _img_replay + n:
					_ouvrir_statistiques()
				fait = _img_replay >= 0 and images == _img_replay + n + 40
		if fait:
			_snaps.erase(s)
			get_viewport().get_texture().get_image().save_png(s[2])
