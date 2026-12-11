extends SceneTree
# Test sans affichage : rejoue le fichier de référence natif avec SimulationStrox et compare
# l'état, octet par octet, à chaque pas. Code de sortie 0 si tout est identique, 1 sinon.
# Usage : godot --headless --path godot -s res://tests/sol_plat.gd -- <fichier de référence>

const TAILLE_ETAT := 85
const TAILLE_ENREGISTREMENT := 1 + TAILLE_ETAT


func _init() -> void:
	var arguments := OS.get_cmdline_user_args()
	var chemin: String = arguments[0] if arguments.size() > 0 else ProjectSettings.globalize_path("res://../target/reference_sol_plat.bin")
	quit(_comparer(chemin))


func _comparer(chemin: String) -> int:
	var fichier := FileAccess.open(chemin, FileAccess.READ)
	if fichier == null:
		printerr("ECHEC : fichier de référence illisible : ", chemin)
		return 1
	var donnees := fichier.get_buffer(fichier.get_length())
	if donnees.size() == 0 or donnees.size() % TAILLE_ENREGISTREMENT != 0:
		printerr("ECHEC : taille de référence invalide : ", donnees.size())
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
			printerr("ECHEC : premier pas divergent = ", i + 1, " (octet ", octet, " de l'état)")
			return 1
	print("OK : ", nombre_pas, " pas comparés, tous identiques au bit près")
	return 0
