extends SceneTree
# Test sans affichage de l'accueil et des pistes (étape 6) : l'accueil se charge, la liste contient les 25 pistes, la
# page d'une piste s'ouvre, « Jouer » et « Endurance » ouvrent la scène de course avec les bonnes données (un faux écran
# la remplace), Échap revient, le focus est retrouvé. Aucune requête réseau (GOOFY_HORS_LIGNE).
# Échec = code de sortie 1.
# Usage : godot --headless --path godot -s res://tests/pistes.gd

const ACCUEIL := "res://ecrans/accueil/accueil.tscn"
const PISTES := "res://ecrans/pistes/pistes.tscn"
const PAGE := "res://ecrans/pistes/page_piste.tscn"
const FAUX := "user://faux_circuit.tscn"

var _echecs := 0


func _initialize() -> void:
	_executer()


func _verifier(condition: bool, message: String) -> void:
	if condition:
		print("ok      ", message)
	else:
		_echecs += 1
		print("ECHEC   ", message)


func _images(n := 3) -> void:
	for i in n:
		await process_frame


func _touche(action: StringName) -> void:
	var evenement := InputEventAction.new()
	evenement.action = action
	evenement.pressed = true
	Input.parse_input_event(evenement)
	await _images()


# Un faux écran de course : il garde les données reçues dans les métadonnées du moteur.
func _faux_circuit() -> void:
	var script := GDScript.new()
	script.source_code = "extends Control\nfunc preparer(donnees: Dictionary) -> void:\n\tEngine.set_meta(\"faux_donnees\", donnees)\n"
	script.reload()
	var noeud := Control.new()
	noeud.set_script(script)
	var paquet := PackedScene.new()
	paquet.pack(noeud)
	ResourceSaver.save(paquet, FAUX)
	noeud.free()


func _executer() -> void:
	OS.set_environment("GOOFY_HORS_LIGNE", "1")
	OS.set_environment("GOOFY_REPLAYS", "user://replays_test_pistes")
	await process_frame
	var ecrans := root.get_node("Ecrans")
	root.get_node("Peripherique").souris_en_dernier = false # le focus automatique ne se donne pas après un geste de souris

	# Le catalogue : 25 pistes (8 circuits du mod, 17 officielles).
	var pistes := CataloguePistes.lister()
	var circuits := pistes.filter(func(p: Dictionary) -> bool: return not p["officielle"])
	_verifier(pistes.size() == 25, "le catalogue compte 25 pistes (%d)" % pistes.size())
	_verifier(circuits.size() == 8, "dont 8 circuits du mod (%d)" % circuits.size())
	_verifier(circuits[0]["cle"] == "killer_loop" and circuits[1]["cle"] == "monaco", "circuits dans l'ordre de la V3.0")
	_verifier(pistes[8]["environnement"] == "ete" and pistes[24]["environnement"] == "desert", "officielles : été d'abord, désert à la fin")
	_verifier(CataloguePistes.identifiant_serveur("monaco").length() == 64 and CataloguePistes.identifiant_serveur("summer1") == "",
		"identifiant serveur : les circuits du mod en ont un, pas les pistes officielles")
	_verifier(CataloguePistes.formater_temps(66793) == "01:06.793" and CataloguePistes.formater_temps(0) == "--:--.---", "format des temps")

	# Le classement du serveur : analyse de la réponse (sans réseau), état hors ligne par la variable d'environnement.
	var reponse := ClassementServeur.analyser('{"total":9,"entries":[{"id":1,"userId":"x","nickname":"Julio","countryCode":"fr","frames":52754,"time":"2026-12-08T10:00:00.000Z","carStyle":"a","verifiedState":1,"input":"pad"},{"nickname":"B","countryCode":null,"frames":53077}],"userEntry":null}')
	_verifier(reponse.get("etat") == "ok" and reponse["total"] == 9 and reponse["entrees"].size() == 2, "réponse du classement lue")
	_verifier(reponse["entrees"][0]["pas"] == 52754 and reponse["entrees"][0]["date"] == "08/12/26" and reponse["entrees"][0]["manette"] and reponse["entrees"][0]["pays"] == "FR",
		"entrée : temps, date, manette, pays")
	_verifier(ClassementServeur.analyser("pas du json").is_empty() and ClassementServeur.analyser('{"x":1}').is_empty(), "réponse illisible refusée")
	var classement := ClassementServeur.new()
	root.add_child(classement)
	var recu: Array = []
	classement.termine.connect(func(r: Dictionary) -> void: recu.append(r))
	classement.charger("monaco")
	await _images()
	_verifier(recu.size() == 1 and recu[0]["etat"] == "desactive", "GOOFY_HORS_LIGNE : aucune requête")
	classement.queue_free()

	# L'accueil.
	_faux_circuit()
	PagePiste.chemin_course = FAUX
	ecrans.chemin_accueil = ACCUEIL
	var accueil: Node = ecrans.ouvrir(ACCUEIL)
	await _images()
	_verifier(accueil != null and ecrans.profondeur() == 1, "l'accueil s'ouvre")
	_verifier(accueil.bouton_jouer != null and accueil.boutons_liste.size() == 6, "bouton Jouer et six rangées (multijoueur, garage, boutique, marché, éditeur, quitter)")
	_verifier(root.get_viewport().gui_get_focus_owner() == accueil.bouton_jouer, "Jouer a le focus à l'ouverture")
	await _touche(&"ui_cancel")
	_verifier(ecrans.profondeur() == 1, "Échap à l'accueil ne ferme rien")

	# Jouer -> la liste des pistes.
	accueil.bouton_jouer.pressed.emit()
	await _images()
	var liste: Node = ecrans.ecran_courant()
	_verifier(ecrans.profondeur() == 2 and liste.scene_file_path == PISTES, "Jouer ouvre la liste des pistes")
	_verifier(liste.nombre_pistes() == 25, "la liste contient les 25 pistes (%d)" % liste.nombre_pistes())
	_verifier(root.get_viewport().gui_get_focus_owner() == liste.premier_focus(), "la première carte a le focus")

	# Une carte -> la page de la piste (spa, un circuit du mod).
	var spa: CartePiste = null
	for carte in liste.cartes:
		if carte.infos["cle"] == "spa":
			spa = carte
	_verifier(spa != null and spa.infos["nom"] == "Spa-Francorchamps" and spa.infos["auteur"] == "Shyn", "la carte de Spa : nom et auteur lus dans la piste")
	spa.grab_focus()
	spa.pressed.emit()
	await _images()
	var page: Node = ecrans.ecran_courant()
	_verifier(ecrans.profondeur() == 3 and page.scene_file_path == PAGE and page.cle == "spa", "la carte ouvre la page de Spa")

	# Jouer -> la scène de course avec les bonnes données.
	Engine.remove_meta("faux_donnees") if Engine.has_meta("faux_donnees") else null
	page.bouton_jouer.pressed.emit()
	await _images()
	var donnees: Dictionary = Engine.get_meta("faux_donnees", {})
	_verifier(ecrans.profondeur() == 4 and donnees == {"cle": "spa", "endurance": false, "revoir": ""}, "Jouer ouvre la course : %s" % [donnees])
	await _touche(&"ui_cancel")
	_verifier(ecrans.profondeur() == 3 and ecrans.ecran_courant() == page, "retour de la course vers la page de la piste")
	page.bouton_endurance.pressed.emit()
	await _images()
	donnees = Engine.get_meta("faux_donnees", {})
	_verifier(donnees == {"cle": "spa", "endurance": true, "revoir": ""}, "Endurance : %s" % [donnees])
	ecrans.retour()
	await _images()
	_verifier(page.bouton_record.disabled, "« Regarder mon chrono » est grisé sans record")

	# Retour (Échap) vers la liste, focus mémorisé sur la carte de Spa, puis vers l'accueil.
	await _touche(&"ui_cancel")
	_verifier(ecrans.profondeur() == 2 and ecrans.ecran_courant() == liste, "Échap : retour à la liste")
	await _images()
	_verifier(root.get_viewport().gui_get_focus_owner() == spa, "le focus de la carte de Spa est retrouvé")
	await _touche(&"ui_cancel")
	_verifier(ecrans.profondeur() == 1 and ecrans.ecran_courant() == accueil, "Échap : retour à l'accueil")

	# Une piste officielle : pas de classement en ligne, message explicatif.
	accueil.bouton_jouer.pressed.emit()
	await _images()
	ecrans.ecran_courant().ouvrir_piste("summer1")
	await _images()
	var officielle: Node = ecrans.ecran_courant()
	_verifier(officielle.cle == "summer1" and officielle.infos["officielle"], "page d'une piste officielle")
	ecrans.revenir_a_l_accueil()
	await _images()
	_verifier(ecrans.profondeur() == 1, "revenir à l'accueil vide la pile")

	DirAccess.remove_absolute(ProjectSettings.globalize_path(FAUX))
	print("ECHECS : %d" % _echecs if _echecs > 0 else "TOUT EST OK")
	quit(1 if _echecs > 0 else 0)
