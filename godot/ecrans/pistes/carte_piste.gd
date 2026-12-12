class_name CartePiste
extends Button
## Une piste dans la liste : vignette (vue du dessus), nom en capitales et record personnel (« PAS DE RECORD » sinon).
## Bouton focalisable (clavier, manette) ; `pressed` ouvre la page de la piste.

const LARGEUR := 194
const HAUT_VIGNETTE := 118
const HAUT_PIED := 50

var infos: Dictionary
var _vignette: TextureRect
var _record: Label


func configurer(entete: Dictionary) -> void:
	infos = entete
	custom_minimum_size = Vector2(LARGEUR, HAUT_VIGNETTE + HAUT_PIED)
	focus_mode = Control.FOCUS_ALL
	text = ""
	clip_contents = true
	for etat in ["normal", "hover", "pressed", "disabled"]:
		add_theme_stylebox_override(etat, _style(etat))

	var colonne := VBoxContainer.new()
	colonne.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	colonne.add_theme_constant_override("separation", 0)
	colonne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(colonne)

	var haut := Control.new()
	haut.custom_minimum_size = Vector2(0, HAUT_VIGNETTE)
	haut.mouse_filter = Control.MOUSE_FILTER_IGNORE
	colonne.add_child(haut)
	_vignette = TextureRect.new()
	_vignette.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_vignette.offset_left = 10
	_vignette.offset_top = 8
	_vignette.offset_right = -10
	_vignette.offset_bottom = -4
	_vignette.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_vignette.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	_vignette.mouse_filter = Control.MOUSE_FILTER_IGNORE
	haut.add_child(_vignette)
	if infos.get("officielle", false):
		var arbre := TextureRect.new()
		arbre.texture = load("res://ecrans/accueil/icones/arbre.svg")
		arbre.custom_minimum_size = Vector2(14, 14)
		arbre.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		arbre.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		arbre.modulate = Color(1, 1, 1, 0.45)
		arbre.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT)
		arbre.offset_left = -26
		arbre.offset_top = 8
		arbre.offset_right = -10
		arbre.offset_bottom = 22
		arbre.mouse_filter = Control.MOUSE_FILTER_IGNORE
		haut.add_child(arbre)

	var pied := PanelContainer.new()
	pied.custom_minimum_size = Vector2(0, HAUT_PIED)
	pied.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var fond := StyleBoxFlat.new()
	fond.bg_color = Color(1, 1, 1, 0.05)
	fond.content_margin_left = 10
	fond.content_margin_right = 10
	fond.content_margin_top = 5
	fond.content_margin_bottom = 5
	pied.add_theme_stylebox_override("panel", fond)
	colonne.add_child(pied)
	var textes := VBoxContainer.new()
	textes.add_theme_constant_override("separation", 0)
	textes.mouse_filter = Control.MOUSE_FILTER_IGNORE
	pied.add_child(textes)
	var nom := Label.new()
	nom.text = String(infos["nom"]).to_upper()
	nom.theme_type_variation = &"Valeur"
	nom.add_theme_font_size_override("font_size", 19)
	nom.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	nom.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	nom.mouse_filter = Control.MOUSE_FILTER_IGNORE
	textes.add_child(nom)
	_record = Label.new()
	_record.add_theme_font_size_override("font_size", 14)
	_record.mouse_filter = Control.MOUSE_FILTER_IGNORE
	textes.add_child(_record)
	actualiser_record()


func definir_vignette(texture: Texture2D) -> void:
	if _vignette != null:
		_vignette.texture = texture


## Relit le record personnel local (après une course).
func actualiser_record() -> void:
	var pas := CataloguePistes.record_local(infos["cle"])
	_record.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED if pas > 0 else Node.AUTO_TRANSLATE_MODE_INHERIT
	if pas > 0:
		_record.text = CataloguePistes.formater_temps(pas)
		_record.theme_type_variation = &"RecordPerso"
	else:
		_record.text = "PISTES_PAS_DE_RECORD"
		_record.theme_type_variation = &"Secondaire"
		_record.uppercase = true
	_record.add_theme_font_size_override("font_size", 14)


static func _style(etat: String) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = Couleurs.ENCRE_900
	style.set_border_width_all(1)
	style.border_color = Couleurs.LIGNE
	style.set_corner_radius_all(Couleurs.RAYON_SM)
	if etat == "hover" or etat == "pressed":
		style.bg_color = Couleurs.ENCRE_800
		style.border_color = Couleurs.LIGNE_FORTE
	return style
