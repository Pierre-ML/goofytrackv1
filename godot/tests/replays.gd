extends SceneTree
# Test sans affichage des replays : pour chaque piste de res://assets/pistes/ qui a des commandes du pilote automatique
# (<dossier>/<cle>.cmd, lignes « pas,haut,droite,bas,gauche,reset », lues par course/commandes_cmd.gd), le test
#   1. joue les commandes avec pas() sur une simulation et en récupère replay_octets() ;
#   2. vérifie replay_infos() (piste, empreinte, nombre de pas, même pas d'arrivée, mêmes points de passage) ;
#   3. rejoue ce replay sur une NOUVELLE simulation (jouer_replay + pas_replay jusqu'à épuisement) : même pas d'arrivée
#      au pas près (donc même temps au millième), mêmes passages, même état final (etat_octets identiques) ;
#   4. refuse un replay d'une autre piste ou corrompu ;
#   5. fait un aller-retour par fichier (écrit sous user://, relu, rejoué : identique).
# Échec = code de sortie 1. Sans piste ou sans commandes : signalé, sans échec.
# Usage : godot --headless --path godot -s res://tests/replays.gd -- [dossier des .cmd]

const Stockage := preload("res://scripts/course/stockage.gd")
const CommandesCmd := preload("res://scripts/course/commandes_cmd.gd")
const DOSSIER_PISTES := "res://assets/pistes/"
const DOSSIER_ESSAI := "user://replays_essai"
const PAS_MAX := 300000  # une course plus longue (pilote qui n'arrive jamais, ou course longue) est coupée : le test porte sur le rejeu


func _init() -> void:
	var arguments := OS.get_cmdline_user_args()
	var dossier_cmd: String = arguments[0] if arguments.size() > 0 else ProjectSettings.globalize_path("res://").path_join("../target/pilote-strox").simplify_path()
	# les écritures du test vont dans user://replays_essai, jamais dans les vrais replays du joueur
	OS.set_environment("GOOFY_REPLAYS", DOSSIER_ESSAI)
	var code := _tout_tester(dossier_cmd)
	_nettoyer(DOSSIER_ESSAI)
	quit(code)


func _tout_tester(dossier_cmd: String) -> int:
	var cles: Array[String] = []
	for f in DirAccess.get_files_at(DOSSIER_PISTES):
		if f.ends_with(".piste") and FileAccess.file_exists(dossier_cmd.path_join(f.get_basename() + ".cmd")):
			cles.append(f.get_basename())
	cles.sort()
	if cles.is_empty():
		print("replays : aucune piste avec des commandes du pilote dans ", dossier_cmd, ", test ignoré")
		return 0
	var code := 0
	var octets_par_cle := {}
	for cle in cles:
		var octets := _tester(cle, dossier_cmd)
		if octets.is_empty():
			code = 1
		else:
			octets_par_cle[cle] = octets
	if code == 0 and octets_par_cle.size() >= 2 and _tester_autre_piste(octets_par_cle) != 0:
		code = 1
	return code


# Renvoie les octets du replay, ou un tableau vide en cas d'échec.
func _tester(cle: String, dossier_cmd: String) -> PackedByteArray:
	var commandes := CommandesCmd.lire(dossier_cmd.path_join(cle + ".cmd"))
	var octets_piste := FileAccess.get_file_as_bytes(DOSSIER_PISTES + cle + ".piste")
	if commandes.is_empty():
		print(cle, " : ECHEC, commandes illisibles")
		return PackedByteArray()
	commandes["duree"] = mini(int(commandes["duree"]), PAS_MAX)

	# 1. la course
	var origine := SimulationStrox.new()
	if not origine.charger_piste(octets_piste):
		print(cle, " : ECHEC, piste invalide")
		return PackedByteArray()
	var joues := CommandesCmd.jouer(origine, commandes, true)
	var replay := origine.replay_octets()
	var arrivee := origine.pas_arrivee()
	var passages := origine.passages()
	var etat := origine.etat_octets()

	# 2. replay_infos
	var infos := origine.replay_infos(replay)
	if not infos["valide"] or infos["cle_piste"] != cle or infos["empreinte"] != origine.empreinte_piste():
		return _echec(cle, "replay_infos : piste ou empreinte différentes (%s)" % [infos])
	if infos["nombre_pas"] != joues or infos["pas_arrivee"] != arrivee or infos["passages"] != passages:
		return _echec(cle, "replay_infos : %d pas / arrivée %d / passages %s au lieu de %d / %d / %s" % [infos["nombre_pas"], infos["pas_arrivee"], infos["passages"], joues, arrivee, passages])
	if origine.commandes_replay(0) != -1:
		return _echec(cle, "commandes_replay donne une valeur sans replay armé")

	# 3. le rejeu sur une nouvelle simulation
	var rejoue := SimulationStrox.new()
	rejoue.charger_piste(octets_piste)
	if not rejoue.jouer_replay(replay):
		return _echec(cle, "jouer_replay refuse son propre replay")
	var premieres: Array = commandes["segments"][0]
	var attendu_0 := (1 if premieres[1] != 0 else 0) | (2 if premieres[2] != 0 else 0) | (4 if premieres[3] != 0 else 0) | (8 if premieres[4] != 0 else 0) | (16 if premieres[5] != 0 else 0)
	if rejoue.commandes_replay(0) != attendu_0 or rejoue.commandes_replay(joues) != -1 or rejoue.commandes_replay(joues - 1) < 0:
		return _echec(cle, "commandes_replay : %d au pas 0 (attendu %d), %d hors bornes" % [rejoue.commandes_replay(0), attendu_0, rejoue.commandes_replay(joues)])
	var nombre := 0
	while rejoue.pas_replay():
		nombre += 1
	var erreur := _comparer(rejoue, nombre, joues, arrivee, passages, etat)
	if erreur != "":
		return _echec(cle, "rejeu : " + erreur)
	# lire les octets d'un replay n'a pas changé la simulation d'origine
	if origine.replay_octets() != replay:
		return _echec(cle, "replay_octets change d'un appel à l'autre")

	# 5. aller-retour par fichier (Stockage écrit sous user://replays_essai à cause de GOOFY_REPLAYS)
	if not Stockage.ecrire(cle, "derniere", replay) or Stockage.lire(cle, "derniere") != replay:
		return _echec(cle, "aller-retour par fichier : octets différents")
	var depuis_fichier := SimulationStrox.new()
	depuis_fichier.charger_piste(octets_piste)
	if not depuis_fichier.jouer_replay(Stockage.lire(cle, "derniere")):
		return _echec(cle, "aller-retour par fichier : jouer_replay refuse le fichier relu")
	nombre = 0
	while depuis_fichier.pas_replay():
		nombre += 1
	erreur = _comparer(depuis_fichier, nombre, joues, arrivee, passages, etat)
	if erreur != "":
		return _echec(cle, "aller-retour par fichier : " + erreur)
	if arrivee >= 0:
		var valide := Stockage.valide(cle, "derniere", depuis_fichier)
		if valide.is_empty() or valide["pas_arrivee"] != arrivee:
			return _echec(cle, "Stockage.valide ne reconnaît pas le replay relu")

	print("%s : %d pas, %s, %d points de passage, rejeu identique (état final compris), fichier %d octets, OK" % [
		cle, joues, "arrivée au pas %d (%d:%02d.%03d)" % [arrivee, arrivee / 60000, (arrivee / 1000) % 60, arrivee % 1000] if arrivee >= 0 else "sans arrivée", passages.size(), replay.size()])
	return replay


func _comparer(sim: SimulationStrox, nombre: int, joues: int, arrivee: int, passages: PackedInt32Array, etat: PackedByteArray) -> String:
	if nombre != joues or sim.numero_pas() != joues:
		return "%d pas rejoués (numero_pas %d) au lieu de %d" % [nombre, sim.numero_pas(), joues]
	if sim.pas_arrivee() != arrivee:
		return "arrivée au pas %d au lieu de %d" % [sim.pas_arrivee(), arrivee]
	if sim.passages() != passages:
		return "points de passage %s au lieu de %s" % [sim.passages(), passages]
	if sim.etat_octets() != etat:
		return "état final différent"
	return ""


# Le replay d'une piste refusé par une autre piste, et un replay corrompu refusé.
func _tester_autre_piste(octets_par_cle: Dictionary) -> int:
	var cles: Array = octets_par_cle.keys()
	cles.sort()
	var a: String = cles[0]
	var b: String = cles[1]
	print("replays : refus attendus (les deux lignes ERROR de jouer_replay qui suivent sont normales)")
	var sim := SimulationStrox.new()
	sim.charger_piste(FileAccess.get_file_as_bytes(DOSSIER_PISTES + b + ".piste"))
	if sim.jouer_replay(octets_par_cle[a]):
		print("replays : ECHEC, un replay de ", a, " est accepté sur ", b)
		return 1
	if sim.replay_infos(octets_par_cle[a])["cle_piste"] == b:
		print("replays : ECHEC, replay_infos prend le replay de ", a, " pour celui de ", b)
		return 1
	var abime: PackedByteArray = octets_par_cle[b].duplicate()
	abime = abime.slice(0, 5)
	if sim.jouer_replay(abime) or sim.replay_infos(abime)["valide"]:
		print("replays : ECHEC, un replay tronqué est accepté")
		return 1
	print("replays : un replay d'une autre piste (", a, " sur ", b, ") ou tronqué est refusé, OK")
	return 0


func _echec(cle: String, message: String) -> PackedByteArray:
	print(cle, " : ECHEC, ", message)
	return PackedByteArray()


func _nettoyer(dossier: String) -> void:
	if not DirAccess.dir_exists_absolute(dossier):
		return
	for sous in DirAccess.get_directories_at(dossier):
		_nettoyer(dossier.path_join(sous))
	for f in DirAccess.get_files_at(dossier):
		DirAccess.remove_absolute(dossier.path_join(f))
	DirAccess.remove_absolute(dossier)
