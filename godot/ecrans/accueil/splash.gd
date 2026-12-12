extends Control
## Écran de lancement (fiche 01) : « GoofyGames présente », une barre qui se remplit, puis l'accueil. Court (environ
## 1,8 s) ; une touche, un clic ou A le passe. GOOFY_SANS_SPLASH=1 l'enlève (tests, captures).

const ACCUEIL := "res://ecrans/accueil/accueil.tscn"
const DUREE := 1.8

var _fini := false
var _barre: ProgressBar


func _ready() -> void:
	var fond := ColorRect.new()
	fond.color = Couleurs.ENCRE_950
	fond.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(fond)

	var centre := VBoxContainer.new()
	centre.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	centre.grow_horizontal = Control.GROW_DIRECTION_BOTH
	centre.grow_vertical = Control.GROW_DIRECTION_BOTH
	centre.alignment = BoxContainer.ALIGNMENT_CENTER
	centre.add_theme_constant_override("separation", 14)
	add_child(centre)
	var nom := HBoxContainer.new()
	nom.alignment = BoxContainer.ALIGNMENT_CENTER
	nom.add_theme_constant_override("separation", 0)
	centre.add_child(nom)
	for morceau in [["Goofy", Couleurs.TEXTE], ["Games", Couleurs.ACCENT]]:
		var etiquette := Label.new()
		etiquette.text = morceau[0]
		etiquette.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
		etiquette.theme_type_variation = &"TitreEcran"
		etiquette.add_theme_font_size_override("font_size", 92)
		etiquette.add_theme_color_override("font_color", morceau[1])
		nom.add_child(etiquette)
	var filet := ColorRect.new()
	filet.color = Couleurs.ACCENT
	filet.custom_minimum_size = Vector2(240, 2)
	filet.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	centre.add_child(filet)
	var presente := Label.new()
	presente.text = "ACC_SPLASH_PRESENTE"
	presente.uppercase = true
	presente.theme_type_variation = &"SurTitre"
	presente.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	centre.add_child(presente)

	_barre = ProgressBar.new()
	_barre.show_percentage = false
	_barre.custom_minimum_size = Vector2(340, 6)
	_barre.set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM)
	_barre.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_barre.offset_top = -96
	_barre.offset_bottom = -90
	add_child(_barre)

	modulate.a = 0.0
	var tween := create_tween()
	tween.tween_property(self, "modulate:a", 1.0, 0.25)
	tween.parallel().tween_property(_barre, "value", 100.0, DUREE)
	tween.tween_callback(_terminer)


func gerer_retour() -> bool:
	return true # pas de retour depuis le lancement


func _input(evenement: InputEvent) -> void:
	if evenement is InputEventKey and evenement.pressed and not evenement.echo \
			or evenement is InputEventMouseButton and evenement.pressed \
			or evenement is InputEventJoypadButton and evenement.pressed:
		get_viewport().set_input_as_handled()
		_terminer()


func _terminer() -> void:
	if _fini:
		return
	_fini = true
	Ecrans.remplacer(ACCUEIL)
