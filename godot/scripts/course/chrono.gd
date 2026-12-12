extends RefCounted
# Le chrono et les secteurs. Un pas de Strox = 1 ms : le temps est un nombre de pas, jamais une durée mesurée.
# Un secteur par point de passage, plus le dernier jusqu'à l'arrivée (comme game/mod/apex-timer.js).

# Les meilleurs secteurs de la session (violet) : clé de piste -> [meilleure durée de chaque secteur, en pas].
static var meilleurs_secteurs := {}


# m:ss.mmm
static func formater(pas: int) -> String:
	@warning_ignore("integer_division")
	return "%d:%02d.%03d" % [pas / 60000, (pas / 1000) % 60, pas % 1000]


# Un écart en pas : « +0.214 » ou « -0.120 » (secondes, au millième).
static func ecart(pas: int) -> String:
	@warning_ignore("integer_division")
	return "%s%d.%03d" % ["-" if pas < 0 else "+", absi(pas) / 1000, absi(pas) % 1000]


# Les temps cumulés de chaque secteur fini : les points de passage franchis, puis l'arrivée si elle l'est.
static func cumuls(passages: PackedInt32Array, arrivee: int) -> PackedInt32Array:
	var resultat := passages.duplicate()
	if arrivee >= 0:
		resultat.append(arrivee)
	return resultat


# La durée du secteur i d'après les temps cumulés.
static func duree(cumul: PackedInt32Array, i: int) -> int:
	return cumul[i] - (cumul[i - 1] if i > 0 else 0)


# Note la durée d'un secteur dans les meilleurs de la session.
static func noter_secteur(cle: String, i: int, duree_pas: int) -> void:
	var meilleurs: Array = meilleurs_secteurs.get(cle, [])
	while meilleurs.size() <= i:
		meilleurs.append(-1)
	if meilleurs[i] < 0 or duree_pas < meilleurs[i]:
		meilleurs[i] = duree_pas
	meilleurs_secteurs[cle] = meilleurs


static func meilleur_secteur(cle: String, i: int) -> int:
	var meilleurs: Array = meilleurs_secteurs.get(cle, [])
	return meilleurs[i] if i < meilleurs.size() else -1


# Le secteur i d'une course finie (ou en cours) comparé à la référence : {fond, encre, texte}. `cumul` et `ref` sont les
# temps cumulés (Chrono.cumuls) ; `course` : vrai si c'est une vraie course (le violet n'existe qu'en course).
static func classer(cle: String, i: int, cumul: PackedInt32Array, ref: PackedInt32Array, course: bool) -> Dictionary:
	var texte := "S%d" % (i + 1)
	if i >= cumul.size():
		return {"fond": Color(1, 1, 1, 0.08), "encre": Color(0.953, 0.961, 0.973, 0.62), "texte": texte}
	var d := duree(cumul, i)
	if i >= ref.size():
		return {"fond": Color(1, 1, 1, 0.16), "encre": Color("#f3f5f8"), "texte": "%s %s" % [texte, formater(d).trim_prefix("0:")]}
	var diff := d - duree(ref, i)
	var meilleur := meilleur_secteur(cle, i)
	var ecart_texte := "%s %s" % [texte, ecart(diff).replace("-", "−")]
	if course and diff <= 0 and meilleur >= 0 and d <= meilleur:
		return {"fond": Color("#9b5cff"), "encre": Color.WHITE, "texte": ecart_texte}
	if diff <= 0:
		return {"fond": Color("#2bb673"), "encre": Color("#0a0c11"), "texte": ecart_texte}
	return {"fond": Color("#f7c21a"), "encre": Color("#0a0c11"), "texte": ecart_texte}
