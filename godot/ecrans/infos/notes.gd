class_name Notes
extends RefCounted
## Patch notes : lecture de `res://ecrans/infos/patchnotes.md` (copie de docs/PATCHNOTES.md, voir godot/README.md,
## « Patch notes ») et mémoire de la dernière version lue (pastille « nouveau » de l'accueil).
##
## API : Notes.charger() -> Array[Dictionary] { version, titre, date, lignes } (la plus récente d'abord),
##       Notes.derniere_version() -> String, Notes.non_lu() -> bool, Notes.marquer_lu().

const FICHIER_NOTES := "res://ecrans/infos/patchnotes.md"
const FICHIER_CONFIG := "user://parametres.cfg"
const SECTIONS_CACHEES := ["Outils", "Comment c'est fait"]
const MOIS := ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"]


static func charger() -> Array[Dictionary]:
	var versions: Array[Dictionary] = []
	var fichier := FileAccess.open(FICHIER_NOTES, FileAccess.READ)
	if fichier == null:
		return versions
	var texte := fichier.get_as_text()
	var commentaires := RegEx.create_from_string("(?s)<!--.*?-->")
	texte = commentaires.sub(texte, "", true)
	var entete := RegEx.create_from_string("^## V?([\\d.]+)\\s*:\\s*(.*)$")
	var date_re := RegEx.create_from_string("^_([^_]+)_\\s*$")
	for ligne in texte.split("\n"):
		ligne = ligne.strip_edges(false, true)
		var m := entete.search(ligne)
		if m != null:
			versions.append({"version": m.get_string(1), "titre": m.get_string(2), "date": "", "lignes": PackedStringArray()})
			continue
		if versions.is_empty():
			continue
		var v: Dictionary = versions.back()
		var d := date_re.search(ligne)
		if d != null and v["date"] == "" and _vide(v["lignes"]):
			v["date"] = d.get_string(1)
		else:
			var corps: PackedStringArray = v["lignes"]
			corps.append(ligne)
			v["lignes"] = corps
	return versions


static func _vide(lignes: PackedStringArray) -> bool:
	for l in lignes:
		if l.strip_edges() != "":
			return false
	return true


## « 8 décembre 2026 » -> « 8/12/26 » (le texte d'origine si le format est inconnu).
static func date_courte(date: String) -> String:
	var p := date.split(" ")
	if p.size() == 3 and MOIS.has(p[1].to_lower()):
		return "%s/%d/%s" % [p[0], MOIS.find(p[1].to_lower()) + 1, p[2].substr(2)]
	return date


static func derniere_version() -> String:
	var v := charger()
	return String(v[0]["version"]) if not v.is_empty() else ""


static func non_lu() -> bool:
	var derniere := derniere_version()
	if derniere == "":
		return false
	var config := ConfigFile.new()
	config.load(FICHIER_CONFIG)
	return String(config.get_value("infos", "patchnotes_vu", "")) != derniere


static func marquer_lu() -> void:
	var config := ConfigFile.new()
	config.load(FICHIER_CONFIG)
	config.set_value("infos", "patchnotes_vu", derniere_version())
	config.save(FICHIER_CONFIG)
