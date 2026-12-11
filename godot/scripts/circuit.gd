extends "res://scripts/principale.gd"
# Un circuit : la piste (fichier .piste), ses maillages d'affichage, son décor, la voiture, les caméras et le son
# de l'étape 2 (la boucle de principale.gd) ; en plus, un chrono et les points de passage au HUD.
# Rien d'aléatoire : les pas de Strox sont de 1 ms exactement, le chrono est numero_pas × 0,001 s.
# Variable d'environnement GOOFY_CIRCUIT : remplace `cle` (pratique en ligne de commande).

# La clé du circuit : coaster, dijon, forest, monaco, montbeliard, spa ou strasbourg.
@export var cle := "spa"

# Les matières du décor, par rôle (les couleurs sont dans les sommets, linéaires comme dans le jeu).
const RUGOSITE_DECOR := {"sol": 1.0, "decor": 0.9}
const DOSSIER_ASSETS := "res://assets/"

var _arrivee_traitee := false


func _preparer() -> void:
	var environnement := OS.get_environment("GOOFY_CIRCUIT")
	if environnement != "":
		cle = environnement
	camera.far = 8000.0
	var chemin := "res://assets/pistes/%s.piste" % cle
	var octets := FileAccess.get_file_as_bytes(chemin)
	if octets.is_empty() or not simulation.charger_piste(octets):
		push_error("circuit : piste %s illisible ou invalide (%s)" % [chemin, error_string(FileAccess.get_open_error())])
		simulation.creer_sol_plat()
		return
	_afficher_pieces()
	_afficher_decor()


# Un MeshInstance3D par pièce posée. Chaque glb n'est chargé qu'une fois ; le maillage d'un type est retrouvé par
# son nom dans la scène importée (« circuits/<cle>/<cle>.glb#<Maillage> »).
func _afficher_pieces() -> void:
	var conteneur := Node3D.new()
	conteneur.name = "Pieces"
	add_child(conteneur)
	var scenes := {}  # chemin du glb -> scène instanciée (gardée pour que les maillages restent valides)
	var maillages := {}  # affichage -> Mesh
	var posees := 0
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


func _afficher(delta: float) -> void:
	# comme le jeu : le moteur ne tourne que pour une voiture pas arrivée
	var arrivee := simulation.pas_arrivee() >= 0
	if arrivee != _arrivee_traitee:
		_arrivee_traitee = arrivee
		simulation.definir_moteur_en_marche(not arrivee)
	super(delta)


func _recommencer() -> void:
	super()
	_arrivee_traitee = false
	simulation.definir_moteur_en_marche(true)


func _texte_course() -> String:
	var texte := "%s   %d / %d points" % [_chrono(simulation.numero_pas()), mini(simulation.prochain_point(), simulation.nombre_points()), simulation.nombre_points()]
	if simulation.pas_arrivee() >= 0:
		texte = "ARRIVÉE   %s   %d / %d points" % [_chrono(simulation.pas_arrivee()), simulation.nombre_points(), simulation.nombre_points()]
	return simulation.nom_piste() + "\n" + texte + "\n"


# m:ss.mmm d'un nombre de pas de 1 ms.
static func _chrono(pas: int) -> String:
	@warning_ignore("integer_division")
	return "%d:%02d.%03d" % [pas / 60000, (pas / 1000) % 60, pas % 1000]
