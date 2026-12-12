extends SceneTree
# Test sans affichage des paramètres (étape 6) : écriture et relecture d'un réglage, réassignation d'une action
# retrouvée après rechargement, volumes appliqués aux bus, échange en cas de conflit, section [interface] intacte,
# écrans Paramètres, Patch notes et Remerciements ouverts puis fermés.
# Échec = code de sortie 1.
# Usage : godot --headless --path godot -s res://tests/parametres.gd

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


func _touche(code: Key) -> InputEventKey:
	var e := InputEventKey.new()
	e.physical_keycode = code
	return e


func _executer() -> void:
	await process_frame
	var p := root.get_node_or_null("Parametres")
	var ecrans := root.get_node("Ecrans")
	var langue := root.get_node("Langue")
	_verifier(p != null, "autoload Parametres")
	if p == null:
		quit(1)
		return
	# Départ propre : on sauvegarde le fichier de l'utilisateur et on repart de zéro.
	var chemin := ProjectSettings.globalize_path("user://parametres.cfg")
	var sauvegarde := FileAccess.get_file_as_string("user://parametres.cfg") if FileAccess.file_exists("user://parametres.cfg") else ""
	DirAccess.remove_absolute(chemin)
	p.reinitialiser(true, false)
	langue.changer("fr", true)

	# Valeurs par défaut lisibles par la course.
	_verifier(p.valeur("unite_vitesse") == "kmh" and p.valeur("fantome_par_defaut") == true and p.valeur("camera_par_defaut") == 0, "défauts : unité, fantôme, caméra")

	# Écriture, validation, signal.
	var signaux: Array = []
	p.change.connect(func(cle: String, v: Variant) -> void: signaux.append([cle, v]))
	p.definir("unite_vitesse", "mph")
	p.definir("camera_par_defaut", 9)
	_verifier(p.valeur("unite_vitesse") == "mph" and p.valeur("camera_par_defaut") == 3, "définir : valeur acceptée, entier borné")
	_verifier(signaux.size() == 2 and signaux[0] == ["unite_vitesse", "mph"], "signal change émis")
	var config := ConfigFile.new()
	_verifier(config.load("user://parametres.cfg") == OK and config.get_value("parametres", "unite_vitesse") == "mph", "écrit dans user://parametres.cfg")
	_verifier(config.get_value("interface", "langue") == "fr", "section [interface] (langue) intacte")
	p.definir("unite_vitesse", "kmh")

	# Volumes.
	p.definir("volume_musique", 50)
	var bus := AudioServer.get_bus_index("Musique")
	_verifier(bus != -1 and absf(AudioServer.get_bus_volume_db(bus) - linear_to_db(0.5)) < 0.01, "volume Musique 50 % appliqué au bus")
	p.definir("volume_moteur", 0)
	_verifier(AudioServer.is_bus_mute(AudioServer.get_bus_index("Moteur")), "volume Moteur 0 : bus coupé")
	p.definir("volume_general", 100)
	_verifier(absf(AudioServer.get_bus_volume_db(0)) < 0.01, "volume général 100 % : 0 dB")
	_verifier(AudioServer.get_bus_index("Effets") != -1, "bus Effets")

	# Qualité, limite d'images.
	p.definir("qualite", "basse")
	_verifier(p.valeur("ombres") == 0 and p.valeur("anticrenelage") == 0 and p.valeur("echelle_rendu") == 70 and p.valeur("qualite") == "basse", "préréglage de qualité Basse")
	_verifier(absf(root.scaling_3d_scale - 0.7) < 0.001 and root.msaa_3d == Viewport.MSAA_DISABLED, "échelle de rendu et anticrénelage appliqués")
	p.definir("limite_images", 60)
	_verifier(Engine.max_fps == 60, "limite d'images appliquée")
	p.definir("limite_images", 0)
	p.definir("qualite", "moyenne")

	# Réassignation : « camera » sur la touche J, retrouvée après rechargement.
	var avant: Dictionary = p.evenements("camera")
	_verifier(avant["clavier"].size() == 1, "camera : une touche par défaut")
	var conflit: String = p.assigner("camera", 0, _touche(KEY_J))
	_verifier(conflit == "" and p.evenements("camera")["clavier"][0].physical_keycode == KEY_J, "réassigner camera sur J")
	# Conflit : « pause » prend J, camera reçoit l'ancienne touche de pause (P).
	conflit = p.assigner("pause", 0, _touche(KEY_J))
	_verifier(conflit == "camera", "conflit signalé (camera)")
	var cam: Array = p.evenements("camera")["clavier"]
	_verifier(cam.size() == 1 and cam[0].physical_keycode == KEY_P, "échange : camera prend l'ancienne touche de pause")
	# Gâchette sur recommencer.
	var gachette := InputEventJoypadMotion.new()
	gachette.axis = JOY_AXIS_TRIGGER_RIGHT
	gachette.axis_value = 1.0
	conflit = p.assigner("recommencer", 2, gachette)
	_verifier(conflit == "haut" and p.evenements("haut")["manette"] != null, "conflit de bouton de manette : accélérer échangé")
	p.definir("seuil_gachettes", 40)
	p.sauver()
	# Rechargement : on remet les défauts dans l'InputMap puis on relit le fichier.
	p.reinitialiser_commandes(false)
	_verifier(p.evenements("pause")["clavier"][0].physical_keycode == KEY_P, "après défauts : pause sur P")
	p._charger()
	_verifier(p.evenements("pause")["clavier"][0].physical_keycode == KEY_J and p.evenements("camera")["clavier"][0].physical_keycode == KEY_P, "rechargement : touches réassignées retrouvées")
	_verifier(p.evenements("recommencer")["manette"] is InputEventJoypadMotion, "rechargement : gâchette de recommencer retrouvée")
	_verifier(absf(InputMap.action_get_deadzone("recommencer") - 0.4) < 0.001, "seuil des gâchettes appliqué à l'action")
	var inst: Dictionary = p.instantane()
	p.reinitialiser(true, false)
	_verifier(p.valeur("seuil_gachettes") == 30 and p.evenements("pause")["clavier"][0].physical_keycode == KEY_P, "réinitialiser : défauts")
	p.restaurer(inst)
	_verifier(p.evenements("pause")["clavier"][0].physical_keycode == KEY_J and p.valeur("seuil_gachettes") == 40, "restaurer un instantané")

	# Langue via Parametres.
	p.definir("langue", "en", false)
	_verifier(langue.courante() == "en" and TranslationServer.translate("PARAM_TITRE") == "Settings", "langue changée par Parametres")
	p.definir("langue", "fr", false)

	# Traductions du lot.
	var fichier := FileAccess.open("res://traductions/lot_parametres.csv", FileAccess.READ)
	fichier.get_csv_line()
	var manquantes := 0
	var cles := 0
	while not fichier.eof_reached():
		var ligne := fichier.get_csv_line()
		if ligne.size() < 3 or ligne[0] == "" or ligne[0] == "LOT_PARAMETRES":
			continue
		cles += 1
		for code in ["fr", "en"]:
			TranslationServer.set_locale(code)
			if TranslationServer.translate(ligne[0]) == ligne[0]:
				manquantes += 1
	TranslationServer.set_locale("fr")
	_verifier(cles > 60 and manquantes == 0, "%d clés du lot paramètres traduites en fr et en (%d manquantes)" % [cles, manquantes])

	# Écrans.
	root.get_node("Peripherique").souris_en_dernier = false
	var base: Node = ecrans.ouvrir("res://scenes/essai_ui.tscn") # un écran dessous : retour() ne dépile pas le dernier
	await _image()
	for chemin_scene in ["res://ecrans/parametres/parametres.tscn", "res://ecrans/infos/patch_notes.tscn", "res://ecrans/infos/remerciements.tscn"]:
		var ecran: Node = ecrans.ouvrir(chemin_scene)
		await _image()
		_verifier(ecran != null and ecrans.ecran_courant() == ecran, "ouvrir " + chemin_scene)
		_verifier(root.gui_get_focus_owner() != null, "focus pris : " + chemin_scene)
		var evenement := InputEventAction.new()
		evenement.action = &"ui_cancel"
		evenement.pressed = true
		Input.parse_input_event(evenement)
		await _image()
		await _image()
		_verifier(ecrans.ecran_courant() == base, "Échap ferme " + chemin_scene)
	# Les notes : au moins les 40 versions, la dernière version connue, lue après ouverture.
	var versions := Notes.charger()
	_verifier(versions.size() >= 40 and Notes.derniere_version() == versions[0]["version"], "%d versions de patch notes" % versions.size())
	_verifier(not Notes.non_lu(), "patch notes lues après ouverture")
	_verifier(Notes.date_courte("8 décembre 2026") == "8/12/26", "date courte")

	# Fichier de l'utilisateur remis.
	if sauvegarde != "":
		var f := FileAccess.open("user://parametres.cfg", FileAccess.WRITE)
		f.store_string(sauvegarde)
		f.close()
	else:
		DirAccess.remove_absolute(chemin)
	print("--- %s" % ("TOUT EST OK" if _echecs == 0 else "%d ECHEC(S)" % _echecs))
	quit(1 if _echecs > 0 else 0)
