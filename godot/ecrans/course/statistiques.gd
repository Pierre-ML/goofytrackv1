extends Control
# Les statistiques du replay V3.0 (docs/interface/09-replay-statistiques.png) : une fenêtre sombre « STATISTIQUES » avec la
# courbe de vitesse (km/h) en fonction du temps sur un quadrillage bleu nuit, bleue jusqu'à l'instant lu et sombre
# ensuite, la valeur à cet instant à gauche, « Fermer » et « Autres stats » (le résumé : vitesse max et moyenne, distance,
# temps par secteur). Les calculs viennent de scripts/course/stats_replay.gd.

signal fermee

const Style := preload("res://ecrans/course/style.gd")
const Chrono := preload("res://scripts/course/chrono.gd")
const PAS_ECHANTILLON := 100

var _stats := {}
var _page := 0  # 0 : la courbe, 1 : le résumé
var _titre: Label
var _sous_titre: Label
var _graphe: Control
var _legende: Label
var _resume: VBoxContainer
var _corps_graphe: Control
var _autres: BoutonGoofy
var _fermer: BoutonGoofy
var _nom := ""
var _calcul: Label


# La courbe : fond bleu nuit, quadrillage, courbe bleue jusqu'au temps courant puis sombre.
class Graphe extends Control:
	var vitesses := PackedFloat32Array()
	var courant := 0  # pas courant
	var police: Font
	const MARGE_G := 30.0
	const MARGE_B := 16.0

	func _draw() -> void:
		draw_rect(Rect2(Vector2.ZERO, size), Color("#1a2160"))
		if vitesses.size() < 2:
			return
		var vmax := 25.0
		for v in vitesses:
			vmax = maxf(vmax, v)
		vmax = ceilf(vmax / 25.0) * 25.0
		var zone := Rect2(MARGE_G, 4.0, size.x - MARGE_G - 4.0, size.y - MARGE_B - 4.0)
		var grille := Color(0.17, 0.22, 0.55, 0.8)
		var texte := Color(0.9, 0.93, 1.0)
		var taille := 11
		var y := 0.0
		while y <= vmax:
			var py := zone.end.y - zone.size.y * y / vmax
			draw_line(Vector2(zone.position.x, py), Vector2(zone.end.x, py), grille, 1.0)
			draw_string(police, Vector2(2, py + 4), str(int(y)), HORIZONTAL_ALIGNMENT_LEFT, MARGE_G - 4.0, taille, texte)
			y += 25.0
		var secondes := (vitesses.size() - 1) / 10.0
		var pas_x := 1.0 if secondes <= 40.0 else (5.0 if secondes <= 200.0 else 10.0)
		var s := 0.0
		while s <= secondes:
			var px := zone.position.x + zone.size.x * s / secondes
			draw_line(Vector2(px, zone.position.y), Vector2(px, zone.end.y), grille, 1.0)
			draw_string(police, Vector2(px - 6, size.y - 3), str(int(s)), HORIZONTAL_ALIGNMENT_LEFT, -1, taille, texte)
			s += pas_x
		var limite := courant / float(PAS_ECHANTILLON)
		var points_vifs := PackedVector2Array()
		var points_sombres := PackedVector2Array()
		for i in vitesses.size():
			var p := Vector2(zone.position.x + zone.size.x * i / (vitesses.size() - 1), zone.end.y - zone.size.y * vitesses[i] / vmax)
			if i <= limite:
				points_vifs.append(p)
			if i >= floorf(limite):
				points_sombres.append(p)
		if points_sombres.size() >= 2:
			draw_polyline(points_sombres, Color(0.05, 0.06, 0.1), 1.5, true)
		if points_vifs.size() >= 2:
			draw_polyline(points_vifs, Color("#4aa3ff"), 1.8, true)


func _ready() -> void:
	name = "Statistiques"
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	var voile := ColorRect.new()
	voile.color = Color(0.02, 0.024, 0.035, 0.45)
	voile.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	voile.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(voile)
	var fenetre := PanelContainer.new()
	fenetre.add_theme_stylebox_override("panel", Style.ombre(Style.fond(Color(0.027, 0.031, 0.043, 0.98), 4, Vector4(0, Style.px(18), 0, Style.px(10))), 30))
	fenetre.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	fenetre.grow_horizontal = Control.GROW_DIRECTION_BOTH
	fenetre.grow_vertical = Control.GROW_DIRECTION_BOTH
	fenetre.custom_minimum_size = Vector2(Style.px(900), Style.px(640))
	add_child(fenetre)
	var colonne := VBoxContainer.new()
	colonne.add_theme_constant_override("separation", Style.px(6))
	fenetre.add_child(colonne)
	_titre = Style.etiquette(tr("STATS_TITRE").to_upper(), 24, Couleurs.TEXTE, true, 700, 2.0)
	colonne.add_child(_titre)
	_sous_titre = Style.etiquette(tr("STATS_VITESSE"), 16, Couleurs.TEXTE_ATTENUE, false, 600)
	colonne.add_child(_sous_titre)
	var corps := Control.new()
	corps.size_flags_vertical = Control.SIZE_EXPAND_FILL
	corps.clip_contents = true
	colonne.add_child(corps)
	_corps_graphe = HBoxContainer.new()
	_corps_graphe.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	corps.add_child(_corps_graphe)
	var gauche := PanelContainer.new()
	gauche.custom_minimum_size = Vector2(Style.px(145), 0)
	gauche.add_theme_stylebox_override("panel", Style.fond(Color(0.027, 0.031, 0.043), 0, Vector4(Style.px(10), Style.px(8), Style.px(8), Style.px(8))))
	_corps_graphe.add_child(gauche)
	_legende = Style.etiquette("", 14, Color("#4aa3ff"), false, 500)
	_legende.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	_legende.vertical_alignment = VERTICAL_ALIGNMENT_TOP
	gauche.add_child(_legende)
	_graphe = Graphe.new()
	_graphe.police = Style.police(true, 600)
	_graphe.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_corps_graphe.add_child(_graphe)
	_resume = VBoxContainer.new()
	_resume.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_resume.add_theme_constant_override("separation", Style.px(8))
	_resume.visible = false
	corps.add_child(_resume)
	_calcul = Style.etiquette(tr("STATS_CALCUL"), 20, Couleurs.TEXTE_ATTENUE, false, 500)
	_calcul.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	corps.add_child(_calcul)
	var bas := HBoxContainer.new()
	bas.add_theme_constant_override("separation", Style.px(10))
	var marge := MarginContainer.new()
	marge.add_theme_constant_override("margin_left", Style.px(10))
	marge.add_theme_constant_override("margin_right", Style.px(10))
	marge.add_child(bas)
	colonne.add_child(marge)
	_fermer = BoutonGoofy.new()
	_fermer.cle = "STATS_FERMER"
	_fermer.icone_nom = "close"
	_fermer.pressed.connect(fermer)
	bas.add_child(_fermer)
	var espace := Control.new()
	espace.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bas.add_child(espace)
	_autres = BoutonGoofy.new()
	_autres.cle = "STATS_AUTRES"
	_autres.icone_nom = "arrow"
	_autres.pressed.connect(_changer_page)
	bas.add_child(_autres)
	visible = false


func _notification(quoi: int) -> void:
	if quoi == NOTIFICATION_TRANSLATION_CHANGED and _titre != null:
		_titre.text = tr("STATS_TITRE").to_upper()
		_calcul.text = tr("STATS_CALCUL")
		_page_afficher()


# Ouvre la fenêtre, en attente du calcul (`fournir` donne les statistiques quand elles sont prêtes).
func ouvrir(nom: String) -> void:
	_nom = nom
	_stats = {}
	_page = 0
	_calcul.visible = true
	_corps_graphe.visible = false
	_resume.visible = false
	visible = true
	_fermer.grab_focus.call_deferred()


func fournir(stats: Dictionary) -> void:
	_stats = stats
	_calcul.visible = false
	(_graphe as Graphe).vitesses = stats.get("vitesses", PackedFloat32Array())
	_page_afficher()


func est_ouvert() -> bool:
	return visible


# Le temps courant du replay (pas) : la courbe vive s'arrête là et la légende donne la vitesse à cet instant.
func suivre(pas: int) -> void:
	if not visible or _stats.is_empty() or _page != 0:
		return
	var g := _graphe as Graphe
	if g.courant != pas:
		g.courant = pas
		g.queue_redraw()
		var i := clampi(pas / PAS_ECHANTILLON, 0, g.vitesses.size() - 1)
		_legende.text = "%s\n%s km/h" % [_nom, ("%.2f" % g.vitesses[i]) if g.vitesses.size() > 0 else "0"]


func _changer_page() -> void:
	_page = 1 - _page
	_page_afficher()


func _page_afficher() -> void:
	if _stats.is_empty() or _graphe == null:
		return
	_corps_graphe.visible = _page == 0
	_resume.visible = _page == 1
	_sous_titre.text = tr("STATS_VITESSE") if _page == 0 else tr("STATS_RESUME")
	_autres.cle = "STATS_AUTRES" if _page == 0 else "STATS_COURBE"
	if _page == 0:
		_graphe.queue_redraw()
		return
	for c in _resume.get_children():
		c.queue_free()
	_ligne_resume(tr("STATS_VMAX"), "%.1f km/h" % _stats["vmax"])
	_ligne_resume(tr("STATS_VMOY"), "%.1f km/h" % _stats["vmoy"])
	_ligne_resume(tr("STATS_DISTANCE"), "%.2f km" % (_stats["distance"] / 1000.0))
	_ligne_resume(tr("STATS_TEMPS"), Chrono.formater(_stats["arrivee"]))
	var secteurs: PackedInt32Array = _stats["secteurs"]
	for i in secteurs.size():
		_ligne_resume("S%d" % (i + 1), Chrono.formater(secteurs[i]))


func _ligne_resume(nom: String, valeur: String) -> void:
	var ligne := HBoxContainer.new()
	var marge := MarginContainer.new()
	marge.add_theme_constant_override("margin_left", Style.px(40))
	marge.add_theme_constant_override("margin_right", Style.px(40))
	marge.add_child(ligne)
	var a := Style.etiquette(nom, 20, Couleurs.TEXTE_ATTENUE, false, 500)
	a.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	a.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	ligne.add_child(a)
	ligne.add_child(Style.etiquette(valeur, 24, Couleurs.TEXTE))
	_resume.add_child(marge)


func fermer() -> void:
	visible = false
	fermee.emit()


func premier_focus() -> Control:
	return _fermer if visible else null
