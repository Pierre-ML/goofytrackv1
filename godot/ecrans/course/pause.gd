extends Control
# Le menu de pause V3.0 (docs/interface/07-pause.png) : un voile sombre, « EN PAUSE » en grand au centre, la barre
# d'outils segmentée en haut à gauche (Reprendre, Recommencer, Paramètres, Quitter) et la carte de la piste dessous.
# Le chrono reste visible : le voile est posé derrière le HUD. Navigable au clavier et à la manette (focus).
# Les signaux disent ce que le joueur demande ; circuit.gd agit.

signal reprendre_demande
signal recommencer_demande
signal parametres_demande
signal quitter_demande

const Style := preload("res://ecrans/course/style.gd")
const CHEMIN_PARAMETRES := "res://ecrans/parametres/parametres.tscn"

var _nom: Label
var _record: Label
var _premier: BoutonGoofy
var _parametres: BoutonGoofy


func _ready() -> void:
	name = "Pause"
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	var voile := ColorRect.new()
	voile.color = Color(0.02, 0.024, 0.035, 0.78)
	voile.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	voile.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(voile)
	var titre := Style.etiquette(tr("PAUSE_TITRE").to_upper(), 64, Couleurs.TEXTE, true, 700, 15.0)
	titre.name = "Titre"
	titre.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	titre.grow_horizontal = Control.GROW_DIRECTION_BOTH
	titre.grow_vertical = Control.GROW_DIRECTION_BOTH
	titre.offset_top = -Style.px(120)
	add_child(titre)
	var haut := VBoxContainer.new()
	haut.position = Vector2(Style.px(16), Style.px(16))
	haut.add_theme_constant_override("separation", Style.px(8))
	add_child(haut)
	var barre := PanelContainer.new()
	barre.add_theme_stylebox_override("panel", Style.fond(Style.FOND_BARRE, 4, Vector4(Style.px(4), Style.px(4), Style.px(4), Style.px(4))))
	haut.add_child(barre)
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", Style.px(4))
	barre.add_child(ligne)
	_premier = _bouton(ligne, "PAUSE_REPRENDRE", "play", reprendre_demande)
	_bouton(ligne, "PAUSE_RECOMMENCER", "replay", recommencer_demande)
	_parametres = _bouton(ligne, "PAUSE_PARAMETRES", "gear", parametres_demande)
	_bouton(ligne, "PAUSE_QUITTER", "back", quitter_demande)
	var carte := PanelContainer.new()
	carte.add_theme_stylebox_override("panel", Style.fond(Style.FOND_FORT, 4, Vector4(Style.px(16), Style.px(10), Style.px(16), Style.px(10))))
	carte.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	haut.add_child(carte)
	var colonne := VBoxContainer.new()
	colonne.add_theme_constant_override("separation", 0)
	carte.add_child(colonne)
	_nom = Style.etiquette("", 22, Couleurs.TEXTE)
	_nom.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	colonne.add_child(_nom)
	_record = Style.etiquette("", 14, Couleurs.TEXTE_ATTENUE, false, 500)
	_record.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	colonne.add_child(_record)
	_parametres.disabled = not ResourceLoader.exists(CHEMIN_PARAMETRES)
	visible = false


func _notification(quoi: int) -> void:
	if quoi == NOTIFICATION_TRANSLATION_CHANGED and has_node("Titre"):
		$Titre.text = tr("PAUSE_TITRE").to_upper()


func _bouton(parent: Control, cle: String, icone: String, signal_: Signal) -> BoutonGoofy:
	var b := BoutonGoofy.new()
	b.variante = BoutonGoofy.Variante.TEXTE
	b.cle = cle
	b.icone_nom = icone
	b.pressed.connect(func() -> void: signal_.emit())
	parent.add_child(b)
	return b


# La carte de la piste : son nom et le record (texte déjà prêt, ou "" pour « Pas de record »).
func configurer(nom_piste: String, record: String) -> void:
	_nom.text = nom_piste
	_record.text = tr("PAUSE_RECORD") % record if record != "" else tr("PAUSE_PAS_DE_RECORD")


func ouvrir() -> void:
	visible = true
	_premier.grab_focus.call_deferred()


func fermer() -> void:
	visible = false


func premier_focus() -> Control:
	return _premier if visible else null
