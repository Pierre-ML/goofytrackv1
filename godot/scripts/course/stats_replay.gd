extends RefCounted
# Les statistiques d'un replay (écran 09 : vitesse en fonction du temps, résumé du tour). Aucun calcul équivalent côté
# Rust (`replay_infos` ne donne que l'arrivée et les points de passage) : le replay est rejoué une fois par une simulation
# à part, par `pas_replay()`, et la vitesse (`vitesse_kmh()`) et la position (`position()`) sont lues à chaque pas. C'est du
# GDScript, dérivé des états de la simulation, donc déterministe comme le replay. Le calcul est fait par tranches de
# 10 000 pas entre deux images pour ne pas figer l'affichage.

const PAS_ECHANTILLON := 100  # un point du graphe tous les 100 pas (0,1 s)
const TRANCHE := 10000


# Renvoie {pas (nombre de pas lus), vitesses (PackedFloat32Array, km/h tous les 100 pas, le premier au pas 0),
# vmax, vmoy (km/h), distance (m), secteurs (PackedInt32Array : durée de chaque secteur en pas), arrivee (pas)}.
# Vide si le replay ne convient pas à la piste. À appeler avec `await`.
static func calculer(arbre: SceneTree, octets_piste: PackedByteArray, octets_replay: PackedByteArray) -> Dictionary:
	var simulation := SimulationStrox.new()
	if not simulation.charger_piste(octets_piste) or not simulation.jouer_replay(octets_replay):
		return {}
	var infos: Dictionary = simulation.replay_infos(octets_replay)
	var vitesses := PackedFloat32Array()
	var vmax := 0.0
	var somme := 0.0
	var distance := 0.0
	var pas := 0
	var precedente: Vector3 = simulation.position()
	vitesses.append(simulation.vitesse_kmh())
	while true:
		var fini := false
		for i in TRANCHE:
			if not simulation.pas_replay():
				fini = true
				break
			pas += 1
			var v: float = simulation.vitesse_kmh()
			var position: Vector3 = simulation.position()
			distance += position.distance_to(precedente)
			precedente = position
			somme += v
			vmax = maxf(vmax, v)
			if pas % PAS_ECHANTILLON == 0:
				vitesses.append(v)
			if simulation.pas_arrivee() >= 0:
				fini = true
				break
		if fini:
			break
		await arbre.process_frame
	var arrivee := int(infos.get("pas_arrivee", pas))
	var secteurs := PackedInt32Array()
	var avant := 0
	for p in infos.get("passages", PackedInt32Array()):
		secteurs.append(p - avant)
		avant = p
	if arrivee >= 0:
		secteurs.append(arrivee - avant)
	return {"pas": pas, "vitesses": vitesses, "vmax": vmax, "vmoy": somme / maxi(pas, 1), "distance": distance,
		"secteurs": secteurs, "arrivee": arrivee}
