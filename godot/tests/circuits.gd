extends SceneTree
# Test sans affichage : charge chaque fichier .piste de res://assets/pistes/ (circuits du mod et pistes officielles) avec SimulationStrox.charger_piste
# (nombre de pièces, de points de passage et environnement ; une piste officielle sans environnement est un échec), puis, si le pilote automatique a enregistré ses commandes
# (target/pilote-strox/<cle>.cmd, lignes « pas,haut,droite,bas,gauche,reset »), les rejoue et affiche les points
# franchis et le pas d'arrivée. Sans pistes ou sans commandes : signalé, sans échec.
# Usage : godot --headless --path godot -s res://tests/circuits.gd -- [dossier des .cmd]

const DOSSIER_PISTES := "res://assets/pistes/"


func _init() -> void:
	var arguments := OS.get_cmdline_user_args()
	var dossier_cmd: String = arguments[0] if arguments.size() > 0 else ProjectSettings.globalize_path("res://").path_join("../target/pilote-strox").simplify_path()
	quit(_tout_tester(dossier_cmd))


func _tout_tester(dossier_cmd: String) -> int:
	var cles: Array[String] = []
	for f in DirAccess.get_files_at(DOSSIER_PISTES):
		if f.ends_with(".piste"):
			cles.append(f.get_basename())
	cles.sort()
	if cles.is_empty():
		print("circuits : aucune piste dans ", DOSSIER_PISTES, " (cargo run -p strox-ref --release --bin pistes-godot -- tous), test ignoré")
		return 0
	var code := 0
	for cle in cles:
		if _tester(cle, dossier_cmd) != 0:
			code = 1
	return code


func _tester(cle: String, dossier_cmd: String) -> int:
	var octets := FileAccess.get_file_as_bytes(DOSSIER_PISTES + cle + ".piste")
	var simulation := SimulationStrox.new()
	if not simulation.charger_piste(octets):
		print(cle, " : ECHEC, piste invalide")
		return 1
	var pieces := simulation.pieces_affichage().size()
	var points := simulation.nombre_points()
	var environnement := simulation.environnement_piste()
	var ligne := "%s (%s) : %d pièces affichées, %d points de passage" % [cle, simulation.nom_piste(), pieces, points]
	if environnement != "":
		ligne += ", terrain " + environnement
	var officielle := cle.begins_with("summer") or cle.begins_with("winter") or cle.begins_with("desert")
	if officielle != (environnement != "") or (officielle and not environnement in ["ete", "hiver", "desert"]):
		print(ligne, ", ECHEC (environnement « %s » inattendu)" % environnement)
		return 1
	if simulation.cle_piste() != cle or points <= 0 or pieces <= 0:
		print(ligne, ", ECHEC (clé %s)" % simulation.cle_piste())
		return 1
	var chemin := dossier_cmd.path_join(cle + ".cmd")
	if not FileAccess.file_exists(chemin):
		print(ligne, ", commandes du pilote absentes (", chemin, ")")
		return 0
	var segments := _lire_cmd(chemin)
	if segments.is_empty():
		print(ligne, ", ECHEC, ", chemin, " illisible")
		return 1
	var duree: int = segments[0]
	var courant := 1
	var c: Array = segments[courant]
	for pas in duree:
		# le segment actif est le dernier dont le pas de départ est <= pas
		while courant + 1 < segments.size() and segments[courant + 1][0] <= pas:
			courant += 1
		c = segments[courant]
		simulation.pas(c[1] != 0, c[2] != 0, c[3] != 0, c[4] != 0, c[5] != 0)
		if simulation.pas_arrivee() >= 0:
			break
	var arrivee := simulation.pas_arrivee()
	print(ligne, " ; pilote : %d/%d points, " % [simulation.prochain_point(), points], "arrivée au pas %d" % arrivee if arrivee >= 0 else "pas d'arrivée en %d pas" % duree)
	return 0


# [durée, [pas, haut, droite, bas, gauche, reset], ...] ; vide si illisible.
func _lire_cmd(chemin: String) -> Array:
	var resultat: Array = [0]
	for texte in FileAccess.get_file_as_string(chemin).split("\n"):
		var t := texte.strip_edges()
		if t.begins_with("# duree="):
			resultat[0] = int(t.trim_prefix("# duree="))
		elif t != "" and not t.begins_with("#"):
			var v := t.split(",")
			if v.size() != 6:
				return []
			resultat.append([int(v[0]), int(v[1]), int(v[2]), int(v[3]), int(v[4]), int(v[5])])
	return resultat if resultat[0] > 0 and resultat.size() > 1 else []
