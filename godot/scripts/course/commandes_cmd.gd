extends RefCounted
# Les commandes du pilote automatique (target/pilote-strox/<cle>.cmd) : « # duree=N », puis des lignes
# « pas,haut,droite,bas,gauche,reset » (la commande vaut à partir de ce pas, jusqu'à la ligne suivante).


# {duree, segments: [[pas, haut, droite, bas, gauche, reset], ...]} ; vide si illisible.
static func lire(chemin: String) -> Dictionary:
	if not FileAccess.file_exists(chemin):
		return {}
	var duree := 0
	var segments: Array = []
	for texte in FileAccess.get_file_as_string(chemin).split("\n"):
		var t := texte.strip_edges()
		if t.begins_with("# duree="):
			duree = int(t.trim_prefix("# duree="))
		elif t != "" and not t.begins_with("#"):
			var v := t.split(",")
			if v.size() != 6:
				return {}
			segments.append([int(v[0]), int(v[1]), int(v[2]), int(v[3]), int(v[4]), int(v[5])])
	if duree <= 0 or segments.is_empty():
		return {}
	return {"duree": duree, "segments": segments}


# Joue les commandes sur la simulation, du pas 0 à `duree` ou jusqu'à l'arrivée (si `arret_arrivee`). Renvoie le
# nombre de pas joués. Le curseur de segment avance sans jamais revenir en arrière.
static func jouer(simulation: SimulationStrox, commandes: Dictionary, arret_arrivee: bool) -> int:
	var segments: Array = commandes["segments"]
	var courant := 0
	var joues := 0
	for pas in int(commandes["duree"]):
		while courant + 1 < segments.size() and segments[courant + 1][0] <= pas:
			courant += 1
		var c: Array = segments[courant]
		simulation.pas(c[1] != 0, c[2] != 0, c[3] != 0, c[4] != 0, c[5] != 0)
		joues += 1
		if arret_arrivee and simulation.pas_arrivee() >= 0:
			break
	return joues


# La commande à ce pas : [haut, droite, bas, gauche, reset] (pour un pilote joué pas par pas dans le jeu).
static func a_ce_pas(segments: Array, curseur: int, pas: int) -> int:
	var i := curseur
	while i + 1 < segments.size() and segments[i + 1][0] <= pas:
		i += 1
	return i
