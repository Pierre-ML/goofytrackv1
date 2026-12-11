extends SceneTree
# Test sans affichage : rejoue chaque fichier de référence (<nom>.bin) d'un dossier avec SimulationStrox sur
# le sol plat et compare l'état, octet par octet, à chaque pas. Une ligne par scénario ; code de sortie 0 si
# tout est identique, 1 sinon.
# Usage : godot --headless --path godot -s res://tests/scenarios.gd -- <dossier des références>

const TAILLE_ETAT := 85
const TAILLE_ENREGISTREMENT := 1 + TAILLE_ETAT


func _init() -> void:
	var arguments := OS.get_cmdline_user_args()
	if arguments.size() < 1:
		printerr("ECHEC : dossier des références manquant")
		quit(1)
		return
	quit(_tout_comparer(arguments[0]))


func _tout_comparer(dossier: String) -> int:
	var noms: Array[String] = []
	for f in DirAccess.get_files_at(dossier):
		if f.ends_with(".bin"):
			noms.append(f)
	noms.sort()
	if noms.is_empty():
		printerr("ECHEC : aucune référence .bin dans ", dossier)
		return 1
	var code := 0
	for f in noms:
		if _comparer(f.get_basename(), dossier.path_join(f)) != 0:
			code = 1
	return code


func _comparer(nom: String, chemin: String) -> int:
	var fichier := FileAccess.open(chemin, FileAccess.READ)
	if fichier == null:
		print(nom, " : ECHEC, fichier illisible")
		return 1
	var donnees := fichier.get_buffer(fichier.get_length())
	if donnees.size() == 0 or donnees.size() % TAILLE_ENREGISTREMENT != 0:
		print(nom, " : ECHEC, taille invalide ", donnees.size())
		return 1
	var nombre_pas := donnees.size() / TAILLE_ENREGISTREMENT
	var simulation := SimulationStrox.new()
	simulation.creer_sol_plat()
	for i in nombre_pas:
		var debut := i * TAILLE_ENREGISTREMENT
		var c := donnees[debut]
		simulation.pas((c & 1) != 0, (c & 2) != 0, (c & 4) != 0, (c & 8) != 0, (c & 16) != 0)
		var attendu := donnees.slice(debut + 1, debut + TAILLE_ENREGISTREMENT)
		var obtenu := simulation.etat_octets()
		if obtenu != attendu:
			var octet := 0
			while octet < attendu.size() and obtenu[octet] == attendu[octet]:
				octet += 1
			print(nom, " : ", nombre_pas, " pas, ECHEC, premier pas divergent = ", i + 1, " (octet ", octet, " de l'état)")
			return 1
	print(nom, " : ", nombre_pas, " pas, OK")
	return 0
