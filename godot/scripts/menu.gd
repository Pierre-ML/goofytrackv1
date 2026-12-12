extends Control
# Menu de départ (provisoire, avant l'interface V3.0) : « Sol plat », la section « Pistes officielles » (été, hiver,
# désert) puis les circuits du mod, un bouton par fichier de res://assets/pistes/. Navigation au clavier et à la
# manette (focus, ui_accept ; la liste défile avec le focus) ; la case « Endurance » lance la piste en mode Endurance ;
# « Revoir le record » à côté des pistes qui en ont un ; Échap dans une course revient ici.

const Stockage := preload("res://scripts/course/stockage.gd")

const DOSSIER_PISTES := "res://assets/pistes/"
# Ordre des pistes officielles : leur environnement.
const ORDRE_ENVIRONNEMENTS := ["ete", "hiver", "desert"]

@onready var colonne: VBoxContainer = $Marge/Boite/Defilement/Colonne

var _case_endurance: CheckBox


func _ready() -> void:
	var premier := _bouton("Sol plat", _lancer_sol_plat)
	_case_endurance = CheckBox.new()
	_case_endurance.text = "Endurance (carburant, pneus, stands : pas de record)"
	_case_endurance.custom_minimum_size = Vector2(0, 40)
	colonne.add_child(_case_endurance)
	var officielles: Array = []
	var circuits: Array = []
	for cle in _cles_des_pistes():
		var entete := _entete(cle)
		(officielles if entete["environnement"] != "" else circuits).append(entete)
	officielles.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		var ia: int = ORDRE_ENVIRONNEMENTS.find(a["environnement"])
		var ib: int = ORDRE_ENVIRONNEMENTS.find(b["environnement"])
		return ia < ib if ia != ib else String(a["cle"]).naturalnocasecmp_to(b["cle"]) < 0)
	if not officielles.is_empty():
		_titre("Pistes officielles")
		for p in officielles:
			_ligne_piste(p["nom"], p["cle"])
	if not circuits.is_empty():
		_titre("Circuits GoofyTrack")
		for p in circuits:
			_ligne_piste(p["nom"], p["cle"])
	premier.grab_focus()


func _bouton(texte: String, action: Callable) -> Button:
	var bouton := Button.new()
	bouton.text = texte
	bouton.custom_minimum_size = Vector2(0, 44)
	bouton.pressed.connect(action)
	colonne.add_child(bouton)
	return bouton


# Une ligne par piste : le bouton de la piste et, à côté, « Revoir le record » si un record valide existe pour la
# version actuelle de la piste.
func _ligne_piste(nom: String, cle: String) -> void:
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", 8)
	colonne.add_child(ligne)
	var bouton := Button.new()
	bouton.text = nom
	bouton.custom_minimum_size = Vector2(0, 44)
	bouton.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bouton.pressed.connect(_lancer_circuit.bind(cle))
	ligne.add_child(bouton)
	if _a_un_record(cle):
		var revoir := Button.new()
		revoir.text = "Revoir le record"
		revoir.custom_minimum_size = Vector2(170, 44)
		revoir.pressed.connect(_lancer_circuit.bind(cle, "meilleure"))
		ligne.add_child(revoir)


# Vrai si meilleure.gtrp existe et vient de la version actuelle de la piste (même empreinte).
func _a_un_record(cle: String) -> bool:
	if not Stockage.existe(cle, "meilleure"):
		return false
	var simulation := SimulationStrox.new()
	if not simulation.charger_piste(FileAccess.get_file_as_bytes(DOSSIER_PISTES + cle + ".piste")):
		return false
	return not Stockage.valide(cle, "meilleure", simulation).is_empty()


# Un titre de section (pas focalisable : la navigation saute de bouton en bouton).
func _titre(texte: String) -> void:
	var titre := Label.new()
	titre.text = texte
	titre.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	titre.add_theme_font_size_override("font_size", 22)
	titre.add_theme_color_override("font_color", Color(0.75, 0.8, 0.9))
	colonne.add_child(titre)


func _cles_des_pistes() -> Array[String]:
	var cles: Array[String] = []
	for fichier in DirAccess.get_files_at(DOSSIER_PISTES):
		if fichier.ends_with(".piste"):
			cles.append(fichier.get_basename())
	cles.sort()
	return cles


# L'en-tête du fichier : « GTPISTE », version u16, nom, clé, auteur (chaînes : longueur u16 + UTF-8), puis, dès la
# version 2, l'environnement du terrain (vide pour un circuit qui a son décor). {cle, nom, environnement}.
func _entete(cle: String) -> Dictionary:
	var resultat := {"cle": cle, "nom": cle, "environnement": ""}
	var fichier := FileAccess.open(DOSSIER_PISTES + cle + ".piste", FileAccess.READ)
	if fichier == null:
		return resultat
	var entete := fichier.get_buffer(9)
	if entete.size() < 9 or entete.slice(0, 7).get_string_from_ascii() != "GTPISTE":
		return resultat
	var version := entete.decode_u16(7)
	var nom := fichier.get_buffer(fichier.get_16()).get_string_from_utf8()
	fichier.get_buffer(fichier.get_16())  # clé
	fichier.get_buffer(fichier.get_16())  # auteur
	if nom != "":
		resultat["nom"] = nom
	if version >= 2:
		resultat["environnement"] = fichier.get_buffer(fichier.get_16()).get_string_from_utf8()
	return resultat


func _lancer_sol_plat() -> void:
	get_tree().change_scene_to_file("res://scenes/principale.tscn")


func _lancer_circuit(cle: String, replay := "") -> void:
	var scene: Node = (load("res://scenes/circuit.tscn") as PackedScene).instantiate()
	scene.cle = cle
	scene.replay_initial = replay
	scene.endurance = replay == "" and _case_endurance.button_pressed
	var arbre := get_tree()
	var ancienne := arbre.current_scene
	arbre.root.add_child(scene)
	arbre.current_scene = scene
	ancienne.queue_free()
