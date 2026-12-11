extends Control
# Menu de départ (provisoire, avant l'interface V3.0) : « Sol plat » et un bouton par circuit trouvé dans
# res://assets/pistes/. Navigation au clavier et à la manette (focus, ui_accept) ; Échap dans une course revient ici.

const DOSSIER_PISTES := "res://assets/pistes/"

@onready var colonne: VBoxContainer = $Centre/Colonne


func _ready() -> void:
	var premier := _bouton("Sol plat", _lancer_sol_plat)
	for cle in _cles_des_pistes():
		_bouton(_nom_de_piste(cle), _lancer_circuit.bind(cle))
	premier.grab_focus()


func _bouton(texte: String, action: Callable) -> Button:
	var bouton := Button.new()
	bouton.text = texte
	bouton.custom_minimum_size = Vector2(0, 44)
	bouton.pressed.connect(action)
	colonne.add_child(bouton)
	return bouton


func _cles_des_pistes() -> Array[String]:
	var cles: Array[String] = []
	for fichier in DirAccess.get_files_at(DOSSIER_PISTES):
		if fichier.ends_with(".piste"):
			cles.append(fichier.get_basename())
	cles.sort()
	return cles


# Le nom lu dans l'en-tête du fichier : « GTPISTE », version u16, puis le nom (longueur u16 + UTF-8).
func _nom_de_piste(cle: String) -> String:
	var fichier := FileAccess.open(DOSSIER_PISTES + cle + ".piste", FileAccess.READ)
	if fichier == null:
		return cle
	var entete := fichier.get_buffer(9)
	if entete.size() < 9 or entete.slice(0, 7).get_string_from_ascii() != "GTPISTE":
		return cle
	var longueur := fichier.get_16()
	var nom := fichier.get_buffer(longueur).get_string_from_utf8()
	return nom if nom != "" else cle


func _lancer_sol_plat() -> void:
	get_tree().change_scene_to_file("res://scenes/principale.tscn")


func _lancer_circuit(cle: String) -> void:
	var scene: Node = (load("res://scenes/circuit.tscn") as PackedScene).instantiate()
	scene.cle = cle
	var arbre := get_tree()
	var ancienne := arbre.current_scene
	arbre.root.add_child(scene)
	arbre.current_scene = scene
	ancienne.queue_free()
