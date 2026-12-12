class_name ClassementServeur
extends Node
## Classement d'une piste lu sur le serveur GoofyTrack, en LECTURE SEULE : une seule requête, `GET /leaderboard`
## (`serveur/src/records/mod.rs`) ; rien n'est jamais écrit sur le serveur d'ici.
##
## `charger(cle)` répond par le signal `termine(resultat)` avec `resultat` :
##   {etat: "ok", total: int, entrees: Array[Dictionary]}   `entrees` : {rang, pseudo, pays, pas, date, manette}
##   {etat: "chargement"}  pas utilisé en retour ; l'écran l'affiche entre la demande et la réponse
##   {etat: "hors_ligne"}  serveur injoignable, trop lent ou réponse illisible
##   {etat: "sans_identifiant"}  la piste n'a pas d'identifiant sur le serveur (pistes officielles, voir CataloguePistes)
##   {etat: "desactive"}  variable d'environnement GOOFY_HORS_LIGNE=1 (tests, captures : aucune requête)

signal termine(resultat: Dictionary)

## Adresse du serveur de production (`DEFAULT_SERVER_URL` de `crates/goofy-build/src/config.rs`, avec la barre finale).
## La variable d'environnement GOOFY_SERVEUR la remplace (serveur local : `http://127.0.0.1:3000/`).
const ADRESSE_SERVEUR := "https://goofytrack.onrender.com/"
## Délai maximal de la requête, en secondes (le serveur gratuit peut mettre longtemps à se réveiller : on n'attend pas).
const DELAI := 8.0
## Nombre de temps demandés (le serveur en rend 100 au plus).
const NOMBRE := 20
## Une réponse est gardée 60 s (revenir sur la page de la piste ne refait pas la requête).
const DUREE_MEMOIRE := 60.0

static var _memoire := {} # cle -> {heure: float, resultat: Dictionary}

var _requete: HTTPRequest
var _cle := ""


static func adresse() -> String:
	var env := OS.get_environment("GOOFY_SERVEUR")
	var adresse_brute := env if env != "" else ADRESSE_SERVEUR
	return adresse_brute if adresse_brute.ends_with("/") else adresse_brute + "/"


func charger(cle: String) -> void:
	_cle = cle
	if OS.get_environment("GOOFY_HORS_LIGNE") != "":
		_finir({"etat": "desactive"})
		return
	var identifiant := CataloguePistes.identifiant_serveur(cle)
	if identifiant == "":
		_finir({"etat": "sans_identifiant"})
		return
	var memorise: Dictionary = _memoire.get(cle, {})
	if not memorise.is_empty() and Time.get_ticks_msec() / 1000.0 - float(memorise["heure"]) < DUREE_MEMOIRE:
		_finir(memorise["resultat"])
		return
	if _requete == null:
		_requete = HTTPRequest.new()
		_requete.timeout = DELAI
		_requete.request_completed.connect(_sur_reponse)
		add_child(_requete)
	_requete.cancel_request()
	# GET uniquement, sans corps ni identifiant de joueur : `userTokenHash` n'est pas envoyé.
	var url := "%sleaderboard?trackId=%s&skip=0&amount=%d" % [adresse(), identifiant.uri_encode(), NOMBRE]
	if _requete.request(url, PackedStringArray(), HTTPClient.METHOD_GET) != OK:
		_finir({"etat": "hors_ligne"})


func _sur_reponse(resultat: int, code: int, _entetes: PackedStringArray, corps: PackedByteArray) -> void:
	if resultat != HTTPRequest.RESULT_SUCCESS or code != 200:
		_finir({"etat": "hors_ligne"})
		return
	var reponse := analyser(corps.get_string_from_utf8())
	if reponse.is_empty():
		_finir({"etat": "hors_ligne"})
		return
	_memoire[_cle] = {"heure": Time.get_ticks_msec() / 1000.0, "resultat": reponse}
	_finir(reponse)


## Lit la réponse JSON du serveur : `{etat: "ok", total, entrees}` ou `{}` si elle n'a pas la forme attendue.
static func analyser(texte: String) -> Dictionary:
	var lecteur := JSON.new()
	if lecteur.parse(texte) != OK:
		return {}
	var json: Variant = lecteur.data
	if not (json is Dictionary) or not (json.get("entries") is Array):
		return {}
	var entrees: Array[Dictionary] = []
	var rang := 0
	for brute in json["entries"]:
		if not (brute is Dictionary):
			continue
		rang += 1
		var pas := int(brute.get("frames", 0))
		if pas <= 0:
			continue
		var pays: Variant = brute.get("countryCode")
		entrees.append({
			"rang": rang,
			"pseudo": String(brute.get("nickname", "")).left(32),
			"pays": String(pays).to_upper() if pays is String else "",
			"pas": pas,
			"date": _date(brute.get("time")),
			"manette": brute.get("input") == "pad",
		})
	return {"etat": "ok", "total": int(json.get("total", entrees.size())), "entrees": entrees}


## « 2026-12-08T10:00:00.000Z » -> « 08/12/26 » (comme les classements du jeu actuel).
static func _date(valeur: Variant) -> String:
	if not (valeur is String) or String(valeur).length() < 10:
		return ""
	var texte: String = valeur
	return "%s/%s/%s" % [texte.substr(8, 2), texte.substr(5, 2), texte.substr(2, 2)]


func _finir(resultat: Dictionary) -> void:
	# Toujours après la fin de l'appel : l'écran a le temps de se brancher sur le signal.
	termine.emit.call_deferred(resultat)
