extends Node
## Autoload « Langue » : langue de l'interface (français par défaut, anglais).
##
## Les textes sont dans `traductions/textes.csv` (clés en MAJUSCULES_SNAKE, colonnes fr et en), chargé par Godot
## (`internationalization/locale/translations` de project.godot) ; on les lit avec `tr("CLE")`.
## Le choix est mémorisé dans `user://parametres.cfg` (section [interface], clé langue) sans toucher aux autres sections.
##
## API :
##   Langue.LANGUES                 -> ["fr", "en"]
##   Langue.courante() -> String    -> « fr » ou « en »
##   Langue.changer(code, memoriser := true) -> applique, mémorise (sauf memoriser = false), émet langue_changee
##   Langue.nom(code) -> String     -> « Français », « English » (jamais traduits)
##   signal langue_changee(code)
## Les nœuds qui affichent un texte traduit se mettent à jour seuls (NOTIFICATION_TRANSLATION_CHANGED) ; ceux qui
## fabriquent leur texte (majuscules, valeurs) écoutent cette notification et le recalculent.

signal langue_changee(code: String)

const LANGUES: Array[String] = ["fr", "en"]
const DEFAUT := "fr"
const FICHIER := "user://parametres.cfg"
const SECTION := "interface"

var _courante := DEFAUT


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	var config := ConfigFile.new()
	var code := DEFAUT
	if config.load(FICHIER) == OK:
		code = String(config.get_value(SECTION, "langue", DEFAUT))
	if not LANGUES.has(code):
		code = DEFAUT
	_courante = code
	TranslationServer.set_locale(code)


func courante() -> String:
	return _courante


func changer(code: String, memoriser: bool = true) -> void:
	if not LANGUES.has(code) or code == _courante:
		return
	_courante = code
	TranslationServer.set_locale(code)
	if memoriser:
		var config := ConfigFile.new()
		config.load(FICHIER) # absent la première fois : on crée le fichier
		config.set_value(SECTION, "langue", code)
		config.save(FICHIER)
	langue_changee.emit(code)


func nom(code: String) -> String:
	match code:
		"fr": return "Français"
		"en": return "English"
	return code
