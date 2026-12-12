extends Control
# L'écran d'arrivée V3.0 (et de fin de replay) : le temps en grand, l'écart au record ou « Nouveau record » (record
# personnel en vert), les secteurs colorés comme le chrono, et les boutons Recommencer / Revoir le replay / Statistiques /
# Menu. Il n'affiche que ce qu'on lui donne (`montrer`) ; les signaux disent ce que le joueur demande.

signal recommencer_demande
signal revoir_demande
signal statistiques_demande
signal menu_demande

const Style := preload("res://ecrans/course/style.gd")
const Chrono := preload("res://scripts/course/chrono.gd")

var _surtitre: Label
var _temps: Label
var _detail: Label
var _badge: PanelContainer
var _badge_texte: Label
var _record: Label
var _secteurs: HBoxContainer
var _b_recommencer: BoutonGoofy
var _b_revoir: BoutonGoofy
var _b_stats: BoutonGoofy
var _b_menu: BoutonGoofy
var _cle_surtitre := ""


func _ready() -> void:
	name = "Resultats"
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	var voile := ColorRect.new()
	voile.color = Color(0.02, 0.024, 0.035, 0.6)
	voile.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	voile.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(voile)
	var carte := PanelContainer.new()
	var fond := Style.fond(Style.FOND_FORT, 6, Vector4(Style.px(36), Style.px(26), Style.px(36), Style.px(28)))
	fond.border_width_top = Style.px(4)
	fond.border_color = Couleurs.ACCENT
	Style.ombre(fond, 30)
	carte.add_theme_stylebox_override("panel", fond)
	carte.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	carte.grow_horizontal = Control.GROW_DIRECTION_BOTH
	carte.grow_vertical = Control.GROW_DIRECTION_BOTH
	carte.custom_minimum_size = Vector2(Style.px(620), 0)
	add_child(carte)
	var colonne := VBoxContainer.new()
	colonne.add_theme_constant_override("separation", Style.px(10))
	carte.add_child(colonne)
	_surtitre = Style.etiquette("", 18, Couleurs.TEXTE_ATTENUE, true, 600, 4.0)
	colonne.add_child(_surtitre)
	_temps = Style.etiquette("0:00.000", 84)
	colonne.add_child(_temps)
	_badge = PanelContainer.new()
	_badge.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	colonne.add_child(_badge)
	_badge_texte = Style.etiquette("", 20, Color("#0a0c11"), true, 700, 2.0)
	_badge.add_child(_badge_texte)
	_detail = Style.etiquette("", 20, Couleurs.TEXTE, true, 700, 1.0)
	colonne.add_child(_detail)
	_record = Style.etiquette("", 16, Couleurs.TEXTE_ATTENUE, false, 500)
	colonne.add_child(_record)
	_secteurs = HBoxContainer.new()
	_secteurs.add_theme_constant_override("separation", Style.px(4))
	_secteurs.alignment = BoxContainer.ALIGNMENT_CENTER
	colonne.add_child(_secteurs)
	var espace := Control.new()
	espace.custom_minimum_size = Vector2(0, Style.px(8))
	colonne.add_child(espace)
	var boutons := HBoxContainer.new()
	boutons.alignment = BoxContainer.ALIGNMENT_CENTER
	boutons.add_theme_constant_override("separation", Style.px(10))
	colonne.add_child(boutons)
	_b_recommencer = _bouton(boutons, "RESULTATS_RECOMMENCER", BoutonGoofy.Variante.PRINCIPAL, "replay", recommencer_demande)
	_b_revoir = _bouton(boutons, "RESULTATS_REVOIR", BoutonGoofy.Variante.SECONDAIRE, "eye", revoir_demande)
	_b_stats = _bouton(boutons, "RESULTATS_STATISTIQUES", BoutonGoofy.Variante.SECONDAIRE, "", statistiques_demande)
	_b_menu = _bouton(boutons, "RESULTATS_MENU", BoutonGoofy.Variante.SECONDAIRE, "back", menu_demande)
	visible = false


func _notification(quoi: int) -> void:
	if quoi == NOTIFICATION_TRANSLATION_CHANGED and _surtitre != null and _cle_surtitre != "":
		_surtitre.text = tr(_cle_surtitre).to_upper()


func _bouton(parent: Control, cle: String, variante: BoutonGoofy.Variante, icone: String, signal_: Signal) -> BoutonGoofy:
	var b := BoutonGoofy.new()
	b.variante = variante
	b.cle = cle
	b.icone_nom = icone
	b.pressed.connect(func() -> void: signal_.emit())
	parent.add_child(b)
	return b


# Montre l'écran. Données :
#   surtitre : clé (« RESULTATS_ARRIVEE », « RESULTATS_FIN_REPLAY ») ; temps : pas ; cle : clé de piste ;
#   nouveau_record : vrai pour un nouveau record ; ecart : pas (écart au record, ou 0) avec record : pas du record (-1 si aucun) ;
#   note : texte libre (course non comptée, replay indisponible) ou "" ; passages, ref_passages, arrivee, ref_arrivee :
#   les secteurs ; course : vrai en course ; revoir : le bouton « Revoir le replay » ; statistiques : le bouton « Statistiques » ;
#   texte_recommencer : clé du premier bouton.
func montrer(d: Dictionary) -> void:
	_cle_surtitre = d["surtitre"]
	_surtitre.text = tr(_cle_surtitre).to_upper()
	_temps.text = Style.temps(d["temps"])
	var record: int = d.get("record", -1)
	_badge.visible = false
	_detail.text = ""
	_record.text = ""
	if d.get("note", "") != "":
		_detail.text = d["note"]
		_detail.add_theme_color_override("font_color", Couleurs.ALERTE)
	elif d.get("nouveau_record", false):
		_badge.visible = true
		_badge.add_theme_stylebox_override("panel", Style.fond(Style.VERT, 2, Vector4(Style.px(14), Style.px(4), Style.px(14), Style.px(4))))
		_badge_texte.text = tr("RESULTATS_NOUVEAU_RECORD").to_upper()
		if record >= 0:
			_detail.text = Style.ecart(d["ecart"])
			_detail.add_theme_color_override("font_color", Couleurs.BON)
			_record.text = tr("RESULTATS_ANCIEN_RECORD") % Style.temps(record)
	elif record >= 0:
		_detail.text = tr("RESULTATS_ECART_RECORD") % Style.ecart(d["ecart"])
		_detail.add_theme_color_override("font_color", Couleurs.LENT)
		_record.text = tr("RESULTATS_RECORD") % Style.temps(record)
	_secteurs_afficher(d)
	_b_recommencer.cle = d.get("texte_recommencer", "RESULTATS_RECOMMENCER")
	_b_revoir.visible = d.get("revoir", false)
	_b_stats.cle = "RESULTATS_STATISTIQUES"
	_b_stats.visible = d.get("statistiques", false)
	visible = true
	_b_recommencer.grab_focus.call_deferred()


func _secteurs_afficher(d: Dictionary) -> void:
	for c in _secteurs.get_children():
		c.queue_free()
	if not d.has("passages"):
		return
	var cumul := Chrono.cumuls(d["passages"], d["arrivee"])
	var ref := Chrono.cumuls(d["ref_passages"], d["ref_arrivee"]) if d["ref_arrivee"] >= 0 else PackedInt32Array()
	var total := cumul.size()
	if total < 2:
		return
	var largeur := minf(Style.px(110), (Style.px(548) - (total - 1) * Style.px(4)) / total)
	for i in total:
		var s := Chrono.classer(d["cle"], i, cumul, ref, d.get("course", true))
		var c := Style.etiquette(s["texte"], 14, s["encre"], true, 700, 1.0)
		c.custom_minimum_size = Vector2(largeur, Style.px(30))
		c.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		c.clip_text = true
		c.add_theme_stylebox_override("normal", Style.fond(s["fond"], 2))
		_secteurs.add_child(c)


func cacher() -> void:
	visible = false


func premier_focus() -> Control:
	return _b_recommencer if visible else null
