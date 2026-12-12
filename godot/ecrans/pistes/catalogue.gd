class_name CataloguePistes
extends RefCounted
## Les pistes du jeu : les fichiers `res://assets/pistes/*.piste` (circuits du mod et pistes officielles), leur en-tête
## (nom, auteur, environnement), le record personnel local et l'identifiant de piste du serveur de classements.
##
## Format de l'en-tête (voir `strox/godot`) : « GTPISTE », version u16, puis des chaînes (longueur u16 + UTF-8) : nom,
## clé, auteur et, dès la version 2, l'environnement du terrain (vide pour un circuit qui a son propre décor).

const Stockage := preload("res://scripts/course/stockage.gd")

const DOSSIER := "res://assets/pistes/"
## Ordre des circuits du mod (comme la liste V3.0) ; ceux qui n'y sont pas viennent après, par nom.
const ORDRE_CIRCUITS := ["killer_loop", "monaco", "montbeliard", "spa", "forest", "strasbourg", "dijon", "coaster"]
## Ordre des sections des pistes officielles : leur environnement.
const ORDRE_ENVIRONNEMENTS := ["ete", "hiver", "desert"]

## Identifiant de piste du serveur de classements (`trackId`) des circuits du mod : le hachage de leur fichier `.track`
## d'origine (`TrackData.getId()` du jeu actuel), tel que `serveur/data/mod_tracks.json` et
## `crates/goofy-build/src/tracks.rs` (`MOD_TRACKS`) le donnent. Le circuit de Godot est généré depuis ce même `.track` :
## c'est la même piste, donc le même classement. À mettre à jour si le `.track` d'un circuit change.
## Les 17 pistes officielles n'y sont pas : leur identifiant est celui du jeu d'origine (`game/base/`), qu'on ne lit pas
## et qu'on ne sait pas recalculer ici ; elles n'ont donc que le classement local.
const IDENTIFIANTS_SERVEUR := {
	"killer_loop": "dd4d3636b347118d57dcb7ea309bb553c4c1e35bf6252d4d77ad705c2cb6fec2",
	"monaco": "f7c06cd5a3cd6133f682373295f63549f1192bf96431b9b75a8f952501c7ed2b",
	"montbeliard": "5f3f1ddf7c32af2473c88a27b4cb6beae2c359d0c4ecb859d72e78a25b99aea4",
	"spa": "09126ab4ef902c5c8d3d3449f5129129c6b51d8946f630f5f876407781f18a4b",
	"forest": "c096c62c6e0d265dd1cab23e73d67bfc21b27887429b4240ffccfbb2599aaa44",
	"strasbourg": "4fde45a313188e998567244241cee164c7bd7b0f2fe130006c8d831eac9e4c18",
	"dijon": "4dc7f1c12726ce23fe8a4d1f6faa61424af357b6c2f06a5e883a3fa37333b892",
	"coaster": "88589f0152bf10a5822db52936fcf286c246c08828709a49f0061bf3e2fdb6df",
}

# Record local par piste : cle -> {date: modification du fichier, pas: temps en pas (ms), 0 si aucun record valide}.
static var _records := {}


## Toutes les pistes : des `{cle, nom, auteur, environnement, officielle}`, circuits du mod d'abord (ordre V3.0) puis
## pistes officielles par environnement (été, hiver, désert) et numéro.
static func lister() -> Array[Dictionary]:
	var circuits: Array[Dictionary] = []
	var officielles: Array[Dictionary] = []
	for fichier in DirAccess.get_files_at(DOSSIER):
		if not fichier.ends_with(".piste"):
			continue
		var infos := entete(fichier.get_basename())
		(officielles if infos["officielle"] else circuits).append(infos)
	circuits.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		var ia := ORDRE_CIRCUITS.find(a["cle"])
		var ib := ORDRE_CIRCUITS.find(b["cle"])
		if ia < 0:
			ia = 1000
		if ib < 0:
			ib = 1000
		return ia < ib if ia != ib else String(a["nom"]).naturalnocasecmp_to(b["nom"]) < 0)
	officielles.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		var ia := ORDRE_ENVIRONNEMENTS.find(a["environnement"])
		var ib := ORDRE_ENVIRONNEMENTS.find(b["environnement"])
		return ia < ib if ia != ib else String(a["cle"]).naturalnocasecmp_to(b["cle"]) < 0)
	return circuits + officielles


## L'en-tête d'une piste : `{cle, nom, auteur, environnement, officielle}` (valeurs par défaut si illisible).
static func entete(cle: String) -> Dictionary:
	var resultat := {"cle": cle, "nom": cle, "auteur": "", "environnement": "", "officielle": false}
	var fichier := FileAccess.open(DOSSIER + cle + ".piste", FileAccess.READ)
	if fichier == null:
		return resultat
	var debut := fichier.get_buffer(9)
	if debut.size() < 9 or debut.slice(0, 7).get_string_from_ascii() != "GTPISTE":
		return resultat
	var version := debut.decode_u16(7)
	var nom := fichier.get_buffer(fichier.get_16()).get_string_from_utf8()
	fichier.get_buffer(fichier.get_16()) # clé
	var auteur := fichier.get_buffer(fichier.get_16()).get_string_from_utf8()
	if nom != "":
		resultat["nom"] = nom
	resultat["auteur"] = auteur
	if version >= 2:
		resultat["environnement"] = fichier.get_buffer(fichier.get_16()).get_string_from_utf8()
	resultat["officielle"] = resultat["environnement"] != ""
	return resultat


## Nom de l'environnement (clé de traduction) d'une piste officielle ; vide pour un circuit.
static func cle_environnement(environnement: String) -> String:
	match environnement:
		"ete":
			return "PISTES_ETE"
		"hiver":
			return "PISTES_HIVER"
		"desert":
			return "PISTES_DESERT"
	return ""


## Le temps du record personnel local, en pas (= millisecondes), 0 s'il n'y en a pas de valide pour la version actuelle
## de la piste (replay `meilleure.gtrp`, empreinte comparée par `replay_infos`). Gardé en mémoire tant que le fichier
## du replay ne change pas.
static func record_local(cle: String) -> int:
	return int(_replay_valide(cle, "meilleure").get("pas_arrivee", 0))


## Le replay valide `meilleure` ou `derniere` : `{octets, pas_arrivee, passages}` ou `{}`.
static func replay_valide(cle: String, nom: String) -> Dictionary:
	return _replay_valide(cle, nom)


static func _replay_valide(cle: String, nom: String) -> Dictionary:
	if not Stockage.existe(cle, nom):
		_records.erase(cle + "/" + nom)
		return {}
	var date := FileAccess.get_modified_time(Stockage.chemin(cle, nom))
	var memoire: Dictionary = _records.get(cle + "/" + nom, {})
	if not memoire.is_empty() and memoire["date"] == date:
		return memoire["replay"]
	var simulation := SimulationStrox.new()
	var replay := {}
	if simulation.charger_piste(FileAccess.get_file_as_bytes(DOSSIER + cle + ".piste")):
		replay = Stockage.valide(cle, nom, simulation)
	_records[cle + "/" + nom] = {"date": date, "replay": replay}
	return replay


## Identifiant de piste du serveur de classements, « » si la piste n'en a pas (pistes officielles).
static func identifiant_serveur(cle: String) -> String:
	return IDENTIFIANTS_SERVEUR.get(cle, "")


## Temps en pas (ms) au format du classement : « 01:06.793 ».
static func formater_temps(pas: int) -> String:
	if pas <= 0:
		return "--:--.---"
	return "%02d:%02d.%03d" % [pas / 60000, (pas / 1000) % 60, pas % 1000]
