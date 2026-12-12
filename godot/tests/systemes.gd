extends SceneTree
# Test sans affichage des systèmes du mod dans Strox (étape 5) :
#   (a) sable : sur forest.piste, des commandes qui mènent la voiture dans le bac à sable (le pilote automatique
#       target/pilote-strox/forest.cmd s'il existe, sinon tout droit puis braquage) : surface() vaut « sable » au moins
#       une fois, puis le replay rejoué sur une nouvelle simulation donne le même état (etat_octets) ;
#   (b) boîte de vitesses : en accélérant 10 s sur spa, rapport() monte de 1 à 4 au moins et voyants() varie ;
#   (c) endurance : le carburant baisse en accélérant, les pneus s'usent, aucun état hors du mode ;
#   (d) collisions : deux simulations sur spa, chacune obstacle de l'autre, se percutent (contacts() > 0), et deux
#       exécutions identiques donnent le même état (déterminisme).
# Échec = code de sortie 1.
# Usage : godot --headless --path godot -s res://tests/systemes.gd -- [dossier des .cmd du pilote]

const CommandesCmd := preload("res://scripts/course/commandes_cmd.gd")
const DOSSIER_PISTES := "res://assets/pistes/"
const PAS := 0.001
const PAS_SABLE_MAX := 40000  # un parcours qui n'a pas touché le sable au bout de ce nombre de pas est abandonné

var _echecs := 0


func _init() -> void:
	var arguments := OS.get_cmdline_user_args()
	var dossier_cmd: String = arguments[0] if arguments.size() > 0 else ProjectSettings.globalize_path("res://").path_join("../target/pilote-strox").simplify_path()
	_sable(dossier_cmd)
	_boite()
	_endurance()
	_collisions()
	print("systemes : ", "ECHEC (%d)" % _echecs if _echecs > 0 else "OK")
	quit(1 if _echecs > 0 else 0)


func _piste(cle: String) -> PackedByteArray:
	return FileAccess.get_file_as_bytes(DOSSIER_PISTES + cle + ".piste")


func _simulation(cle: String) -> SimulationStrox:
	var sim := SimulationStrox.new()
	if not sim.charger_piste(_piste(cle)):
		_echec("piste %s illisible" % cle)
	return sim


func _echec(message: String) -> void:
	_echecs += 1
	print("systemes : ECHEC, ", message)


# ---------------------------------------------------------------- (a) sable

# Joue un parcours jusqu'au premier pas en « sable » ; renvoie {sim, pas} ou {} si le sable n'est jamais touché.
# `commande` : Callable(pas) -> Array [haut, droite, bas, gauche, reset].
func _jusqu_au_sable(cle: String, commande: Callable, duree: int) -> Dictionary:
	var sim := _simulation(cle)
	if sim.surface() != "route":
		_echec("%s : surface au départ « %s » au lieu de « route »" % [cle, sim.surface()])
	for pas in mini(duree, PAS_SABLE_MAX):
		var c: Array = commande.call(pas)
		sim.pas(c[0], c[1], c[2], c[3], c[4])
		if sim.surface() == "sable":
			return {"sim": sim, "pas": pas + 1}
	return {}


func _sable(dossier_cmd: String) -> void:
	var trouve := {}
	var origine := ""
	var pilote := CommandesCmd.lire(dossier_cmd.path_join("forest.cmd"))
	if not pilote.is_empty():
		var curseur := [0]
		var segments: Array = pilote["segments"]
		var du_pilote := func(pas: int) -> Array:
			curseur[0] = CommandesCmd.a_ce_pas(segments, curseur[0], pas)
			var c: Array = segments[curseur[0]]
			return [c[1] != 0, c[2] != 0, c[3] != 0, c[4] != 0, c[5] != 0]
		trouve = _jusqu_au_sable("forest", du_pilote, int(pilote["duree"]))
		origine = "pilote automatique"
	if trouve.is_empty():
		# sans pilote : tout droit puis braquage fort, d'un côté puis de l'autre
		for depart in [600, 1000, 1500, 2500, 4000]:
			for droite in [true, false]:
				var braquer := func(pas: int) -> Array:
					return [true, droite and pas >= depart, false, (not droite) and pas >= depart, false]
				trouve = _jusqu_au_sable("forest", braquer, 12000)
				if not trouve.is_empty():
					origine = "tout droit %d pas puis braquage %s" % [depart, "à droite" if droite else "à gauche"]
					break
			if not trouve.is_empty():
				break
	if trouve.is_empty():
		_echec("sable : aucun parcours sur forest n'a mené la voiture dans le sable")
		return
	var sim: SimulationStrox = trouve["sim"]
	var pas_sable: int = trouve["pas"]
	# on continue 3 s dans le sable (le sable ralentit) pour que l'état en dépende
	var avant := sim.vitesse_kmh()
	for i in 3000:
		sim.pas(true, false, false, false, false)
	var replay := sim.replay_octets()
	var etat := sim.etat_octets()
	var joues := sim.numero_pas()
	var rejoue := _simulation("forest")
	if not rejoue.jouer_replay(replay):
		_echec("sable : jouer_replay refuse son propre replay")
		return
	var nombre := 0
	while rejoue.pas_replay():
		nombre += 1
	if nombre != joues or rejoue.etat_octets() != etat:
		_echec("sable : le rejeu donne un autre état (%d pas rejoués sur %d)" % [nombre, joues])
		return
	print("sable : forest (%s), sable au pas %d, %.0f km/h puis %.0f km/h après 3 s, surface finale « %s », rejeu identique sur %d pas, OK" % [origine, pas_sable, avant, sim.vitesse_kmh(), sim.surface(), joues])


# ---------------------------------------------------------------- (b) boîte de vitesses

func _boite() -> void:
	var sim := _simulation("spa")
	var rapports := {}
	var voyants := {}
	var rapport_max := 0
	var regime_max := 0.0
	for pas in 10000:
		sim.pas(true, false, false, false, false)
		var r := sim.rapport()
		rapports[r] = true
		voyants[sim.voyants()] = true
		rapport_max = maxi(rapport_max, r)
		regime_max = maxf(regime_max, sim.regime())
		if sim.voyants() < 0 or sim.voyants() > 12:
			_echec("boîte : voyants() = %d hors de 0 à 12" % sim.voyants())
			return
	if not rapports.has(1) or rapport_max < 4:
		_echec("boîte : rapports vus %s, attendu de 1 à 4 au moins" % [rapports.keys()])
		return
	if voyants.size() < 3:
		_echec("boîte : voyants() ne varie pas (%s)" % [voyants.keys()])
		return
	var son := sim.moteur_son()
	if not son.has("rapport") or int(son["rapport"]) != sim.rapport():
		_echec("boîte : moteur_son() n'a pas la clé « rapport » du rapport engagé (%s)" % [son])
		return
	print("boîte : spa, 10 s à fond, rapports vus %s, %d valeurs de voyants, régime max %.2f, %.0f km/h, OK" % [rapports.keys(), voyants.size(), regime_max, sim.vitesse_kmh()])


# ---------------------------------------------------------------- (c) endurance

func _endurance() -> void:
	var sim := _simulation("spa")
	var etat := sim.endurance_etat()
	if etat.get("active", false):
		_echec("endurance : active sans l'avoir demandé")
		return
	sim.activer_endurance(5.0, 5.0, 5.0)
	etat = sim.endurance_etat()
	if not etat.get("active", false) or float(etat["carburant"]) <= 0.0 or float(etat["carburant"]) > float(etat["reservoir"]) + 0.001:
		_echec("endurance : état de départ incohérent (%s)" % [etat])
		return
	var plein: float = etat["carburant"]
	var carburants := [plein]
	for pas in 10000:
		sim.pas(true, false, false, false, false)
		if pas % 2500 == 2499:
			carburants.append(float(sim.endurance_etat()["carburant"]))
	etat = sim.endurance_etat()
	for i in range(1, carburants.size()):
		if carburants[i] >= carburants[i - 1]:
			_echec("endurance : le carburant ne baisse pas en accélérant (%s)" % [carburants])
			return
	if float(etat["usure"]) <= 0.0 or float(etat["usure"]) > 1.0:
		_echec("endurance : usure des pneus %s après 10 s" % etat["usure"])
		return
	# en mode normal (autre simulation), aucun effet
	var libre := _simulation("spa")
	for pas in 10000:
		libre.pas(true, false, false, false, false)
	if libre.endurance_etat().get("active", false):
		_echec("endurance : active sur une simulation normale")
		return
	sim.desactiver_endurance()
	if sim.endurance_etat().get("active", false):
		_echec("endurance : encore active après desactiver_endurance")
		return
	print("endurance : spa, 10 s à fond, carburant %.2f -> %.2f L (réservoir %.0f L), usure des pneus %.1f %%, OK" % [plein, carburants[carburants.size() - 1], float(etat["reservoir"]), float(etat["usure"]) * 100.0])


# ---------------------------------------------------------------- (d) collisions entre voitures

# Deux simulations sur spa : B part 1,5 s avant A puis freine et s'arrête ; A accélère et finit par la percuter. Chacune est
# l'obstacle de l'autre, mise à jour à chaque pas. Renvoie {contacts (max), premier (pas du premier contact), etat_a, etat_b}.
func _duel() -> Dictionary:
	var a := _simulation("spa")
	var b := _simulation("spa")
	var id_a := b.ajouter_obstacle()  # A vu par B
	var id_b := a.ajouter_obstacle()  # B vu par A
	var pos_a := a.position()
	var pos_b := b.position()
	var cap_a := _cap(a)
	var cap_b := _cap(b)
	var contacts_max := 0
	var premier := -1
	var journal := PackedInt32Array()
	for pas in 14000:
		if pas >= 1500:
			a.pas(true, false, false, pas > 9000 and pas < 9400, false)
		# B part le premier : à fond 1,5 s, puis au frein
		b.pas(pas < 1500, false, pas >= 1500, false, false)
		var va := (a.position() - pos_a) / PAS if pas >= 1500 else Vector3.ZERO
		var vb := (b.position() - pos_b) / PAS
		var wa := angle_difference(cap_a, _cap(a)) / PAS
		var wb := angle_difference(cap_b, _cap(b)) / PAS
		b.mettre_a_jour_obstacle(id_a, a.position(), a.rotation(), va, wa)
		a.mettre_a_jour_obstacle(id_b, b.position(), b.rotation(), vb, wb)
		pos_a = a.position()
		pos_b = b.position()
		cap_a = _cap(a)
		cap_b = _cap(b)
		var c := a.contacts()
		journal.append(c)
		if c > 0 and premier < 0:
			premier = pas
		contacts_max = maxi(contacts_max, c)
	return {"contacts": contacts_max, "premier": premier, "journal": journal, "etat_a": a.etat_octets(), "etat_b": b.etat_octets()}


func _cap(sim: SimulationStrox) -> float:
	var avant := sim.rotation() * Vector3(0.0, 0.0, 1.0)
	return atan2(avant.x, avant.z)


func _collisions() -> void:
	var un := _duel()
	if int(un["contacts"]) <= 0:
		_echec("collisions : les deux voitures ne se sont jamais touchées sur spa")
		return
	var deux := _duel()
	if un["etat_a"] != deux["etat_a"] or un["etat_b"] != deux["etat_b"] or un["journal"] != deux["journal"]:
		_echec("collisions : deux exécutions identiques donnent un état ou des contacts différents")
		return
	# un obstacle jamais mis à jour n'est pas solide, et retirer_obstacle le supprime
	var sim := _simulation("spa")
	var id := sim.ajouter_obstacle()
	sim.pas(false, false, false, false, false)
	sim.retirer_obstacle(id)
	sim.pas(false, false, false, false, false)
	if sim.contacts() != 0:
		_echec("collisions : contacts() = %d après retirer_obstacle" % sim.contacts())
		return
	print("collisions : spa, premier contact au pas %d (%d au plus), deux exécutions identiques (état des deux voitures et contacts à chaque pas), OK" % [un["premier"], un["contacts"]])
