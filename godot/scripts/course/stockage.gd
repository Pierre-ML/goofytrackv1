extends RefCounted
# Les fichiers de replays : <racine>/<clé de la piste>/derniere.gtrp (la dernière course finie) et meilleure.gtrp (le record).
# La racine est user://replays ; la variable d'environnement GOOFY_REPLAYS la remplace (tests, captures : pas de
# pollution des vrais enregistrements du joueur).
# Un replay ne vaut que pour la version de la piste qui l'a produit : replay_infos() donne l'empreinte de la piste,
# comparée à celle de la piste chargée ; un record d'une ancienne version est ignoré.

const EXTENSION := ".gtrp"


static func racine() -> String:
	var env := OS.get_environment("GOOFY_REPLAYS")
	return env if env != "" else "user://replays"


static func chemin(cle: String, nom: String) -> String:
	return racine().path_join(cle).path_join(nom + EXTENSION)


static func existe(cle: String, nom: String) -> bool:
	return FileAccess.file_exists(chemin(cle, nom))


# Écrit un replay (crée les dossiers). Faux si l'écriture échoue.
static func ecrire(cle: String, nom: String, octets: PackedByteArray) -> bool:
	var fichier_chemin := chemin(cle, nom)
	var erreur := DirAccess.make_dir_recursive_absolute(fichier_chemin.get_base_dir())
	if erreur != OK:
		push_error("replays : dossier %s impossible (%s)" % [fichier_chemin.get_base_dir(), error_string(erreur)])
		return false
	var fichier := FileAccess.open(fichier_chemin, FileAccess.WRITE)
	if fichier == null:
		push_error("replays : écriture de %s impossible (%s)" % [fichier_chemin, error_string(FileAccess.get_open_error())])
		return false
	fichier.store_buffer(octets)
	fichier.close()
	return true


# Les octets d'un replay ; vide s'il n'existe pas.
static func lire(cle: String, nom: String) -> PackedByteArray:
	if not existe(cle, nom):
		return PackedByteArray()
	return FileAccess.get_file_as_bytes(chemin(cle, nom))


# Le replay valide pour la piste chargée dans `simulation`, avec arrivée : {octets, pas_arrivee, passages}, ou {}
# s'il est illisible, d'une autre piste ou d'une autre version de la piste.
static func depuis_octets(octets: PackedByteArray, simulation: SimulationStrox) -> Dictionary:
	if octets.is_empty():
		return {}
	var infos: Dictionary = simulation.replay_infos(octets)
	if not infos.get("valide", false):
		return {}
	if String(infos["cle_piste"]) != simulation.cle_piste() or int(infos["empreinte"]) != simulation.empreinte_piste():
		return {}
	if int(infos["pas_arrivee"]) < 0:
		return {}
	return {"octets": octets, "pas_arrivee": int(infos["pas_arrivee"]), "passages": infos["passages"]}


static func valide(cle: String, nom: String, simulation: SimulationStrox) -> Dictionary:
	return depuis_octets(lire(cle, nom), simulation)
