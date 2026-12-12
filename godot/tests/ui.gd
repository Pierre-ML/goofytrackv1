extends SceneTree
# Test sans affichage du socle d'interface (étape 6) : traductions, langue, pile d'écrans (ouvrir, retour, remplacer,
# focus mémorisé, Échap), fenêtre modale, notifications, onglets.
# Échec = code de sortie 1.
# Usage : godot --headless --path godot -s res://tests/ui.gd

const SCENE_ESSAI := "res://scenes/essai_ui.tscn"

var _echecs := 0


func _initialize() -> void:
	_executer()


func _verifier(condition: bool, message: String) -> void:
	if condition:
		print("ok      ", message)
	else:
		_echecs += 1
		print("ECHEC   ", message)


func _image() -> void:
	await process_frame
	await process_frame


func _touche(action: StringName) -> void:
	var evenement := InputEventAction.new()
	evenement.action = action
	evenement.pressed = true
	Input.parse_input_event(evenement)
	await _image()


func _executer() -> void:
	await process_frame # les autoloads sont prêts après la première image
	var ecrans := root.get_node_or_null("Ecrans")
	var langue := root.get_node_or_null("Langue")
	var peripherique := root.get_node_or_null("Peripherique")
	_verifier(ecrans != null and langue != null and peripherique != null, "autoloads Ecrans, Langue, Peripherique")
	if ecrans == null or langue == null or peripherique == null:
		quit(1)
		return

	# Traductions : français par défaut, anglais, chaque clé du CSV traduite dans les deux langues.
	langue.changer("fr", false)
	_verifier(TranslationServer.get_locale() == "fr" and TranslationServer.translate("RETOUR") == "Retour", "fr : RETOUR = Retour")
	langue.changer("en", false)
	_verifier(TranslationServer.translate("RETOUR") == "Back", "en : RETOUR = Back")
	var fichier := FileAccess.open("res://traductions/textes.csv", FileAccess.READ)
	fichier.get_csv_line()
	var cles := 0
	var manquantes := 0
	while not fichier.eof_reached():
		var ligne := fichier.get_csv_line()
		if ligne.size() < 3 or ligne[0] == "":
			continue
		cles += 1
		for code in ["fr", "en"]:
			TranslationServer.set_locale(code)
			if TranslationServer.translate(ligne[0]) == ligne[0] and ligne[1 if code == "fr" else 2] != ligne[0]:
				manquantes += 1
	_verifier(cles > 50 and manquantes == 0, "%d clés du CSV traduites en fr et en (%d manquantes)" % [cles, manquantes])
	langue.changer("fr", false)

	# Pile d'écrans.
	peripherique.souris_en_dernier = false
	_verifier(ecrans.profondeur() == 0, "pile vide au départ")
	var premier: Node = ecrans.ouvrir(SCENE_ESSAI, {"niveau": 1})
	await _image()
	_verifier(ecrans.profondeur() == 1 and ecrans.ecran_courant() == premier, "ouvrir : profondeur 1")
	var bouton: Control = premier.premier_focus()
	_verifier(root.gui_get_focus_owner() == bouton, "focus automatique sur le premier élément")
	var second: Node = ecrans.ouvrir(SCENE_ESSAI, {"niveau": 2})
	await _image()
	_verifier(ecrans.profondeur() == 2 and not premier.visible and second.visible, "ouvrir : l'ancien écran est caché")
	_verifier(second.niveau == 2, "les données passent par preparer()")
	await _touche(&"ui_cancel")
	await _image()
	_verifier(ecrans.profondeur() == 1 and premier.visible, "Échap / B : retour")
	_verifier(root.gui_get_focus_owner() == bouton, "le focus est retrouvé au retour")
	var troisieme: Node = ecrans.remplacer(SCENE_ESSAI, {"niveau": 3})
	await _image()
	_verifier(ecrans.profondeur() == 1 and ecrans.ecran_courant() == troisieme and not is_instance_valid(premier) or premier.is_queued_for_deletion(), "remplacer")
	_verifier(not ecrans.retour(), "retour impossible sur le dernier écran")
	ecrans.chemin_accueil = SCENE_ESSAI
	ecrans.revenir_a_l_accueil()
	await _image()
	_verifier(ecrans.profondeur() == 1 and ecrans.ecran_courant().niveau == 1, "revenir_a_l_accueil")

	# Fenêtre modale : Échap = non ; valider sur « oui » = oui.
	var resultat := [null]
	var attendre := func() -> void: resultat[0] = await ecrans.confirmer("ESSAI_CONFIRMER_QUESTION")
	attendre.call()
	await _image()
	_verifier(ecrans.modale_ouverte(), "modale ouverte")
	await _touche(&"ui_cancel")
	_verifier(resultat[0] == false and not ecrans.modale_ouverte(), "modale : Échap = non")
	resultat[0] = null
	attendre.call()
	await _image()
	_verifier(root.gui_get_focus_owner() is BoutonGoofy, "modale : un bouton a le focus")
	root.gui_get_focus_owner().pressed.emit()
	await _image()
	_verifier(resultat[0] == true, "modale : « oui » renvoie true")

	# Notifications.
	ecrans.notifier("ESSAI_NOTIF_BON", 1, 0.3)
	await _image()
	_verifier(ecrans.get_node("Notifications").get_child_count() == 1, "notification affichée")

	# Onglets : LB / RB.
	var onglets = load("res://ui/composants/onglets.tscn").instantiate()
	onglets.cles = PackedStringArray(["ESSAI_ONGLET_1", "ESSAI_ONGLET_2", "ESSAI_ONGLET_3"])
	root.add_child(onglets)
	await _image()
	var choisis: Array[int] = []
	onglets.onglet_change.connect(func(i: int) -> void: choisis.append(i))
	await _touche(&"onglet_suivant")
	await _touche(&"onglet_suivant")
	await _touche(&"onglet_precedent")
	_verifier(choisis == [1, 2, 1] and onglets.index == 1, "onglets : suivant, suivant, précédent")

	# Aide de touches : une touche pour chaque action.
	peripherique.mode = peripherique.Mode.CLAVIER_SOURIS
	_verifier(peripherique.texte_touche(&"ui_cancel") != "" and peripherique.texte_touche(&"ui_accept") != "", "aide : texte des touches du clavier")
	peripherique.mode = peripherique.Mode.MANETTE
	_verifier(peripherique.texte_touche(&"ui_accept") == "A" and peripherique.texte_touche(&"ui_cancel") == "B", "aide : A et B à la manette")
	peripherique.mode = peripherique.Mode.CLAVIER_SOURIS

	print("---- %s" % ("OK" if _echecs == 0 else "%d échec(s)" % _echecs))
	quit(0 if _echecs == 0 else 1)
