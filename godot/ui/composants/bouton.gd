class_name BoutonGoofy
extends Button
## Bouton de l'interface GoofyTrack : variante de style, icône du mod, texte traduit en capitales.
##
## Propriétés (aussi réglables dans l'éditeur) :
##   cle        clé de traduction du texte (textes.csv) ; vide = on met `text` soi-même, sans capitales ni traduction
##   variante   SECONDAIRE (défaut), PRINCIPAL (rouge), DANGER, ICONE (carré, icône seule), TEXTE (pilule sans bord),
##              BASCULE (devient blanc quand il est enfoncé : `toggle_mode`), ONGLET, SEGMENT, NAVIGATION
##   icone_nom  nom d'un fichier de `res://ui/icones/` sans « .svg » (back, play, gear, close, trophy...)
##   majuscules le texte traduit est mis en capitales (comme le CSS du mod)
##   info_cle   clé de traduction de l'infobulle
## Le style vient du thème (`theme.tres`, variations BoutonPrincipal, BoutonDanger...). Le bouton prend le focus au
## clavier et à la manette ; `pressed` est le signal habituel.

enum Variante { SECONDAIRE, PRINCIPAL, DANGER, ICONE, TEXTE, BASCULE, ONGLET, SEGMENT, NAVIGATION }

const VARIATIONS := {
	Variante.SECONDAIRE: "",
	Variante.PRINCIPAL: "BoutonPrincipal",
	Variante.DANGER: "BoutonDanger",
	Variante.ICONE: "BoutonIcone",
	Variante.TEXTE: "BoutonTexte",
	Variante.BASCULE: "BoutonBascule",
	Variante.ONGLET: "BoutonOnglet",
	Variante.SEGMENT: "BoutonSegment",
	Variante.NAVIGATION: "BoutonNavigation",
}

@export var cle := "":
	set(valeur):
		cle = valeur
		_actualiser()
@export var variante: Variante = Variante.SECONDAIRE:
	set(valeur):
		variante = valeur
		_actualiser()
@export var icone_nom := "":
	set(valeur):
		icone_nom = valeur
		_actualiser()
@export var majuscules := true:
	set(valeur):
		majuscules = valeur
		_actualiser()
@export var info_cle := "":
	set(valeur):
		info_cle = valeur
		_actualiser()


func _ready() -> void:
	_actualiser()


func _notification(quoi: int) -> void:
	if quoi == NOTIFICATION_TRANSLATION_CHANGED:
		_actualiser()


func _actualiser() -> void:
	theme_type_variation = StringName(VARIATIONS[variante])
	if variante == Variante.BASCULE or variante == Variante.ONGLET or variante == Variante.SEGMENT:
		toggle_mode = true
	if variante == Variante.NAVIGATION:
		alignment = HORIZONTAL_ALIGNMENT_LEFT
	if cle != "":
		# Le texte est fabriqué ici (capitales) : Godot ne doit pas essayer de le retraduire.
		auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		var traduit := tr(cle)
		text = traduit.to_upper() if majuscules and variante != Variante.TEXTE and variante != Variante.NAVIGATION else traduit
	if icone_nom != "":
		var chemin := "res://ui/icones/%s.svg" % icone_nom
		if ResourceLoader.exists(chemin):
			icon = load(chemin)
			expand_icon = false
	if info_cle != "":
		tooltip_text = tr(info_cle)
