extends Control
## Accueil (fiche 03 de docs/GODOT-INTERFACE.md, d'après `game/mod/apex-home.js` et `apex-theme.css`) : le logo et la version
## à gauche, la liste Jouer / Multijoueur / Garage / Boutique / Marché / Éditeur / Quitter, la colonne de droite (amis
## en ligne, tournoi), la barre du haut (profil, classements, pièces, amis, paramètres) et la barre du bas (ambiance,
## plein écran, patch notes, remerciements).
##
## Scène principale du projet : lancée directement, elle se fait ouvrir par `Ecrans` (comme `essai_ui.tscn`), après le
## lancement (`splash.tscn`, une fois par session ; GOOFY_SANS_SPLASH=1 le saute).
##
## Tout ce qui vient du serveur (profil, pièces, amis, tournoi) est un emplacement « hors ligne » : le compte et le serveur
## arrivent à l'étape 7. Garage, boutique, marché, multijoueur et éditeur (étapes 7 et 8) affichent « Bientôt ».
## Les mesures sont celles du CSS (écran de 1600 x 900) multipliées par `E` (écran de 1280 x 720).

const SPLASH := "res://ecrans/accueil/splash.tscn"
const PISTES := "res://ecrans/pistes/pistes.tscn"
const PARAMETRES := "res://ecrans/parametres/parametres.tscn"
const PATCH_NOTES := "res://ecrans/infos/patch_notes.tscn"
const REMERCIEMENTS := "res://ecrans/infos/remerciements.tscn"
## Version affichée (`package.json`, changée par `npm run version:set`).
const VERSION := "3.1"
const E := 0.8
const FICHIER_PREFERENCES := "user://accueil.cfg"
## Ambiances (heure du jour) : couleurs du haut et du bas du fond.
const AMBIANCES := [
	["ACC_AMBIANCE_JOUR", Color("#4b566b"), Color("#1a1f2a")],
	["ACC_AMBIANCE_DOREE", Color("#6d5846"), Color("#272120")],
	["ACC_AMBIANCE_CREPUSCULE", Color("#3d385c"), Color("#151522")],
	["ACC_AMBIANCE_COUVERT", Color("#525860"), Color("#21252b")],
]

static var _splash_vu := false

var bouton_jouer: Button
var boutons_liste: Array[Button] = []

var _fond: TextureRect
var _degrade: Gradient
var _ambiances: Onglets


func _ready() -> void:
	# Lancé directement (scène principale) : on se fait ouvrir par `Ecrans` pour avoir la pile, Échap, le focus...
	if get_parent() == get_tree().root:
		Ecrans.chemin_accueil = scene_file_path
		var depart := scene_file_path
		if not _splash_vu and OS.get_environment("GOOFY_SANS_SPLASH") == "":
			depart = SPLASH
		_splash_vu = true
		Ecrans.ouvrir.call_deferred(depart)
		queue_free()
		return
	_splash_vu = true
	if Ecrans.chemin_accueil == "":
		Ecrans.chemin_accueil = scene_file_path
	_construire()
	_appliquer_ambiance(_lire_ambiance())
	if OS.get_environment("GOOFY_OUVRIR") != "":
		_ouvrir_pour_capture.call_deferred()


func premier_focus() -> Control:
	return bouton_jouer


## Échap à l'accueil ne fait rien : on quitte par le bouton « Quitter ».
func gerer_retour() -> bool:
	return true


func _px(valeur: float) -> int:
	return int(round(valeur * E))


# --- Construction ---------------------------------------------------------------------------------------------------

func _construire() -> void:
	_degrade = Gradient.new()
	var texture := GradientTexture2D.new()
	texture.gradient = _degrade
	texture.fill_from = Vector2(0.5, 0)
	texture.fill_to = Vector2(0.5, 1)
	texture.width = 4
	texture.height = 256
	_fond = TextureRect.new()
	_fond.texture = texture
	_fond.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_fond.stretch_mode = TextureRect.STRETCH_SCALE
	_fond.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(_fond)

	_construire_gauche()
	_construire_droite()
	_construire_barre_haut()
	_construire_barre_bas()


func _construire_gauche() -> void:
	var gauche := VBoxContainer.new()
	gauche.position = Vector2(_px(64), _px(112))
	gauche.custom_minimum_size = Vector2(_px(560), 0)
	gauche.add_theme_constant_override("separation", 0)
	add_child(gauche)

	var logo := TextureRect.new()
	logo.texture = load("res://ui/icones/goofytrack-logo.svg")
	logo.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	logo.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT
	logo.custom_minimum_size = Vector2(_px(440), _px(440 * 511.0 / 2158.0))
	logo.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	gauche.add_child(logo)

	var version_cadre := PanelContainer.new()
	var s := StyleBoxFlat.new()
	s.bg_color = Couleurs.ACCENT
	s.set_corner_radius_all(Couleurs.RAYON_SM)
	s.content_margin_left = 9
	s.content_margin_right = 9
	s.content_margin_top = 3
	s.content_margin_bottom = 3
	version_cadre.add_theme_stylebox_override("panel", s)
	version_cadre.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	var version := Label.new()
	version.text = tr("ACC_VERSION").format({"v": VERSION})
	version.uppercase = true
	version.theme_type_variation = &"SurTitre"
	version.add_theme_font_size_override("font_size", 14)
	version.add_theme_color_override("font_color", Color.WHITE)
	version_cadre.add_child(version)
	var espace := Control.new()
	espace.custom_minimum_size = Vector2(0, _px(12))
	gauche.add_child(espace)
	gauche.add_child(version_cadre)
	var espace2 := Control.new()
	espace2.custom_minimum_size = Vector2(0, _px(22))
	gauche.add_child(espace2)

	bouton_jouer = _gros_bouton("JOUER", "res://ui/icones/play.svg", _ouvrir_pistes)
	gauche.add_child(bouton_jouer)
	var espace3 := Control.new()
	espace3.custom_minimum_size = Vector2(0, _px(12))
	gauche.add_child(espace3)

	var entrees := [
		["ACC_MULTIJOUEUR", "res://ecrans/accueil/icones/personnes.svg", _bientot, false],
		["ACC_GARAGE", "res://ecrans/accueil/icones/voiture.svg", _bientot, false],
		["ACC_BOUTIQUE", "res://ecrans/accueil/icones/boutique.svg", _bientot, false],
		["ACC_MARCHE", "res://ecrans/accueil/icones/marche.svg", _bientot, false],
		["ACC_EDITEUR", "res://ui/icones/pencil.svg", _bientot, false],
		["QUITTER", "res://ui/icones/quit-red.svg", _quitter, true],
	]
	for entree in entrees:
		var bouton := _rangee_liste(entree[0], entree[1], entree[2], entree[3])
		if entree[0] == "ACC_BOUTIQUE":
			bouton.get_node("Ligne/Libelle").add_theme_color_override("font_color", Couleurs.OR)
		gauche.add_child(bouton)
		boutons_liste.append(bouton)


## Le gros bouton rouge « Jouer ».
func _gros_bouton(cle: String, icone: String, action: Callable) -> Button:
	var bouton := Button.new()
	bouton.custom_minimum_size = Vector2(_px(560), _px(108))
	bouton.focus_mode = Control.FOCUS_ALL
	for etat in ["normal", "hover", "pressed", "focus"]:
		if etat == "focus":
			continue
		var s := StyleBoxFlat.new()
		s.bg_color = Color("#f0141e") if etat == "hover" else (Couleurs.ACCENT_APPUYE if etat == "pressed" else Couleurs.ACCENT)
		s.set_corner_radius_all(Couleurs.RAYON_MD)
		s.shadow_color = Color(0.878, 0.039, 0.078, 0.28)
		s.shadow_size = 22
		s.shadow_offset = Vector2(0, 8)
		bouton.add_theme_stylebox_override(etat, s)
	var ligne := HBoxContainer.new()
	ligne.name = "Ligne"
	ligne.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	ligne.offset_left = _px(30)
	ligne.add_theme_constant_override("separation", _px(18))
	ligne.alignment = BoxContainer.ALIGNMENT_BEGIN
	ligne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bouton.add_child(ligne)
	var pic := TextureRect.new()
	pic.texture = load(icone)
	pic.custom_minimum_size = Vector2(_px(40), _px(40))
	pic.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	pic.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	pic.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	pic.mouse_filter = Control.MOUSE_FILTER_IGNORE
	ligne.add_child(pic)
	var texte := Label.new()
	texte.name = "Libelle"
	texte.text = cle
	texte.uppercase = true
	texte.theme_type_variation = &"TitreEcran"
	texte.add_theme_font_size_override("font_size", _px(58))
	texte.add_theme_color_override("font_color", Color.WHITE)
	texte.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	texte.mouse_filter = Control.MOUSE_FILTER_IGNORE
	ligne.add_child(texte)
	bouton.pressed.connect(action)
	return bouton


## Une rangée de la liste : icône et nom en capitales condensées, filet en bas ; la rangée survolée ou choisie a un trait
## blanc à gauche (rouge pour « Quitter »).
func _rangee_liste(cle: String, icone: String, action: Callable, danger: bool) -> Button:
	var bouton := Button.new()
	bouton.custom_minimum_size = Vector2(_px(560), _px(66))
	bouton.focus_mode = Control.FOCUS_ALL
	for etat in ["normal", "hover", "pressed"]:
		var s := StyleBoxFlat.new()
		s.bg_color = Color(1, 1, 1, 0.0)
		s.border_width_bottom = 1
		s.border_color = Couleurs.LIGNE
		if etat != "normal":
			s.bg_color = Color(0.878, 0.039, 0.078, 0.16) if danger else Color(1, 1, 1, 0.08)
			s.border_width_left = 4
			s.border_color = Couleurs.ACCENT if danger else Couleurs.TEXTE
		bouton.add_theme_stylebox_override(etat, s)
	var ligne := HBoxContainer.new()
	ligne.name = "Ligne"
	ligne.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	ligne.offset_left = _px(24)
	ligne.add_theme_constant_override("separation", _px(18))
	ligne.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bouton.add_child(ligne)
	var pic := TextureRect.new()
	pic.texture = load(icone)
	pic.custom_minimum_size = Vector2(_px(28), _px(28))
	pic.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	pic.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	pic.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	pic.modulate = Couleurs.ACCENT_CLAIR if danger else Color(1, 1, 1, 0.85)
	pic.mouse_filter = Control.MOUSE_FILTER_IGNORE
	ligne.add_child(pic)
	var texte := Label.new()
	texte.name = "Libelle"
	texte.text = cle
	texte.uppercase = true
	texte.theme_type_variation = &"TitreEcran"
	texte.add_theme_font_size_override("font_size", _px(32))
	texte.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	texte.mouse_filter = Control.MOUSE_FILTER_IGNORE
	ligne.add_child(texte)
	bouton.pressed.connect(action)
	return bouton


func _construire_droite() -> void:
	var largeur := _px(460)
	var colonne := VBoxContainer.new()
	colonne.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT)
	colonne.offset_left = -_px(64) - largeur
	colonne.offset_right = -_px(48)
	colonne.offset_top = _px(112)
	colonne.add_theme_constant_override("separation", _px(14))
	add_child(colonne)
	colonne.add_child(_panneau("ACC_AMIS_EN_LIGNE", Couleurs.EN_LIGNE, "ACC_AMIS_HORS_LIGNE", "ACC_TOUS_MES_AMIS"))
	colonne.add_child(_panneau("ACC_TOURNOI", Couleurs.ACCENT, "ACC_TOURNOI_HORS_LIGNE", "ACC_VOIR_TOURNOIS"))


## Un panneau de la colonne de droite : titre avec repère de couleur, message « hors ligne », lien en bas.
func _panneau(titre_cle: String, couleur: Color, message_cle: String, lien_cle: String) -> PanelContainer:
	var panneau := PanelContainer.new()
	var s := StyleBoxFlat.new()
	s.bg_color = Color(0.039, 0.047, 0.067, 0.86)
	s.set_border_width_all(1)
	s.border_color = Color(1, 1, 1, 0.1)
	s.set_corner_radius_all(Couleurs.RAYON_MD)
	panneau.add_theme_stylebox_override("panel", s)
	var colonne := VBoxContainer.new()
	colonne.add_theme_constant_override("separation", 0)
	panneau.add_child(colonne)
	var tete := PanelContainer.new()
	var st := StyleBoxFlat.new()
	st.bg_color = Color(0, 0, 0, 0)
	st.border_width_bottom = 1
	st.border_color = Couleurs.LIGNE
	st.content_margin_left = 16
	st.content_margin_right = 16
	st.content_margin_top = 10
	st.content_margin_bottom = 10
	tete.add_theme_stylebox_override("panel", st)
	colonne.add_child(tete)
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", 9)
	tete.add_child(ligne)
	var repere := ColorRect.new()
	repere.color = couleur
	repere.custom_minimum_size = Vector2(4, 15)
	repere.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	ligne.add_child(repere)
	var titre := Label.new()
	titre.text = titre_cle
	titre.uppercase = true
	titre.theme_type_variation = &"Valeur"
	titre.add_theme_font_size_override("font_size", 16)
	ligne.add_child(titre)
	var marge := MarginContainer.new()
	marge.add_theme_constant_override("margin_left", 16)
	marge.add_theme_constant_override("margin_right", 16)
	marge.add_theme_constant_override("margin_top", 12)
	marge.add_theme_constant_override("margin_bottom", 4)
	colonne.add_child(marge)
	var message := Label.new()
	message.text = message_cle
	message.theme_type_variation = &"Secondaire"
	message.add_theme_font_size_override("font_size", 14)
	message.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	marge.add_child(message)
	var lien := BoutonGoofy.new()
	lien.cle = lien_cle
	lien.majuscules = false
	lien.variante = BoutonGoofy.Variante.TEXTE
	lien.alignment = HORIZONTAL_ALIGNMENT_LEFT
	lien.pressed.connect(_bientot)
	colonne.add_child(lien)
	return panneau


func _construire_barre_haut() -> void:
	var barre := _barre(true)
	var ligne := barre.get_child(0) as HBoxContainer
	# Profil : hors ligne, un avatar neutre, « Anonymous » et « Se connecter ».
	var profil := Button.new()
	profil.custom_minimum_size = Vector2(_px(262), _px(56))
	profil.pressed.connect(_bientot)
	var contenu := HBoxContainer.new()
	contenu.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	contenu.offset_left = 6
	contenu.add_theme_constant_override("separation", 10)
	contenu.mouse_filter = Control.MOUSE_FILTER_IGNORE
	profil.add_child(contenu)
	var avatar := PanelContainer.new()
	var sa := StyleBoxFlat.new()
	sa.bg_color = Couleurs.ENCRE_700
	sa.set_border_width_all(2)
	sa.border_color = Couleurs.ACCENT
	sa.set_corner_radius_all(Couleurs.RAYON_SM)
	avatar.add_theme_stylebox_override("panel", sa)
	avatar.custom_minimum_size = Vector2(_px(52), _px(52))
	avatar.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	avatar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var pic := TextureRect.new()
	pic.texture = load("res://ui/icones/user.svg")
	pic.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	pic.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	pic.modulate = Color(1, 1, 1, 0.6)
	pic.mouse_filter = Control.MOUSE_FILTER_IGNORE
	avatar.add_child(pic)
	contenu.add_child(avatar)
	var noms := VBoxContainer.new()
	noms.add_theme_constant_override("separation", -2)
	noms.alignment = BoxContainer.ALIGNMENT_CENTER
	noms.mouse_filter = Control.MOUSE_FILTER_IGNORE
	contenu.add_child(noms)
	var pseudo := Label.new()
	pseudo.text = "ANONYMOUS"
	pseudo.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	pseudo.theme_type_variation = &"Valeur"
	pseudo.add_theme_font_size_override("font_size", 20)
	pseudo.mouse_filter = Control.MOUSE_FILTER_IGNORE
	noms.add_child(pseudo)
	var etat := Label.new()
	etat.text = "ACC_SE_CONNECTER"
	etat.theme_type_variation = &"Secondaire"
	etat.add_theme_font_size_override("font_size", 13)
	etat.mouse_filter = Control.MOUSE_FILTER_IGNORE
	noms.add_child(etat)
	ligne.add_child(profil)
	var vide := Control.new()
	vide.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	ligne.add_child(vide)

	ligne.add_child(_bouton_barre("ACC_CLASSEMENTS", "res://ui/icones/trophy.svg", _bientot))
	var pieces := _bouton_barre("", "res://ui/icones/coin-gold.svg", _bientot)
	pieces.text = "– GC"
	pieces.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	pieces.add_theme_color_override("font_color", Couleurs.OR)
	ligne.add_child(pieces)
	var amis := _bouton_barre("ACC_AMIS", "res://ecrans/accueil/icones/personnes.svg", _bientot)
	ligne.add_child(amis)
	var reglages := _bouton_barre("ACC_PARAMETRES", "res://ui/icones/gear.svg", _ouvrir.bind(PARAMETRES))
	reglages.name = "BoutonParametres"
	ligne.add_child(reglages)


func _bouton_barre(cle: String, icone: String, action: Callable) -> BoutonGoofy:
	var bouton := BoutonGoofy.new()
	bouton.cle = cle
	bouton.majuscules = false
	bouton.variante = BoutonGoofy.Variante.SECONDAIRE
	bouton.icon = load(icone) as Texture2D if icone != "" else null
	bouton.custom_minimum_size = Vector2(0, _px(56))
	bouton.pressed.connect(action)
	return bouton


func _barre(en_haut: bool) -> PanelContainer:
	var barre := PanelContainer.new()
	barre.theme_type_variation = &"BarreHaut"
	var s: StyleBoxFlat = (get_theme_stylebox("panel", "BarreHaut") as StyleBoxFlat).duplicate()
	s.content_margin_left = _px(48)
	s.content_margin_right = _px(48)
	if en_haut:
		s.content_margin_top = _px(16)
		s.content_margin_bottom = _px(16)
		barre.set_anchors_and_offsets_preset(Control.PRESET_TOP_WIDE)
	else:
		s.content_margin_top = _px(14)
		s.content_margin_bottom = _px(14)
		s.border_width_bottom = 0
		s.border_width_top = 1
		s.bg_color = Color(0.027, 0.031, 0.043, 0.96)
		barre.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE)
		barre.grow_vertical = Control.GROW_DIRECTION_BEGIN
	barre.add_theme_stylebox_override("panel", s)
	var ligne := HBoxContainer.new()
	ligne.add_theme_constant_override("separation", 12)
	barre.add_child(ligne)
	add_child(barre)
	return barre


func _construire_barre_bas() -> void:
	var barre := _barre(false)
	var ligne := barre.get_child(0) as HBoxContainer
	ligne.add_theme_constant_override("separation", 14)
	var etiquette := Label.new()
	etiquette.text = "ACC_AMBIANCE"
	etiquette.uppercase = true
	etiquette.theme_type_variation = &"SurTitre"
	etiquette.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	ligne.add_child(etiquette)
	_ambiances = preload("res://ui/composants/onglets.tscn").instantiate()
	_ambiances.style = Onglets.Style.SEGMENT
	var cles := PackedStringArray()
	for a in AMBIANCES:
		cles.append(a[0])
	_ambiances.cles = cles
	_ambiances.index = _lire_ambiance()
	_ambiances.onglet_change.connect(_sur_ambiance)
	ligne.add_child(_ambiances)
	var plein_ecran := _bouton_barre("ACC_PLEIN_ECRAN", "res://ui/icones/window.svg", _plein_ecran)
	ligne.add_child(plein_ecran)
	var vide := Control.new()
	vide.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	ligne.add_child(vide)
	var notes := _bouton_barre("ACC_PATCH_NOTES", "", _ouvrir.bind(PATCH_NOTES))
	notes.icon = null
	notes.name = "BoutonPatchNotes"
	ligne.add_child(notes)
	var merci := _bouton_barre("ACC_REMERCIEMENTS", "res://ui/icones/flag.svg", _ouvrir.bind(REMERCIEMENTS))
	merci.name = "BoutonRemerciements"
	ligne.add_child(merci)


# --- Ambiance, actions ----------------------------------------------------------------------------------------------

func _lire_ambiance() -> int:
	var fichier := ConfigFile.new()
	if fichier.load(FICHIER_PREFERENCES) != OK:
		return 0
	return clampi(int(fichier.get_value("accueil", "ambiance", 0)), 0, AMBIANCES.size() - 1)


func _sur_ambiance(index: int) -> void:
	var fichier := ConfigFile.new()
	fichier.load(FICHIER_PREFERENCES)
	fichier.set_value("accueil", "ambiance", index)
	fichier.save(FICHIER_PREFERENCES)
	_appliquer_ambiance(index)


func _appliquer_ambiance(index: int) -> void:
	var ambiance: Array = AMBIANCES[clampi(index, 0, AMBIANCES.size() - 1)]
	_degrade.set_color(0, ambiance[1])
	_degrade.set_color(1, ambiance[2])


func _plein_ecran() -> void:
	var plein := DisplayServer.window_get_mode() == DisplayServer.WINDOW_MODE_FULLSCREEN
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED if plein else DisplayServer.WINDOW_MODE_FULLSCREEN)


func _ouvrir_pistes() -> void:
	Ecrans.ouvrir(PISTES)


## Ouvre un écran d'un autre lot s'il existe ; sinon « Bientôt ».
func _ouvrir(chemin: String) -> void:
	if ResourceLoader.exists(chemin):
		Ecrans.ouvrir(chemin)
	else:
		_bientot()


func _bientot() -> void:
	Ecrans.notifier("ACC_BIENTOT", Toast.Type.INFO, 2.0)


func _quitter() -> void:
	get_tree().quit()


## Pour les captures : GOOFY_OUVRIR=pistes ouvre la liste des pistes, GOOFY_OUVRIR=piste:<clé> la page d'une piste.
func _ouvrir_pour_capture() -> void:
	var demande := OS.get_environment("GOOFY_OUVRIR")
	if demande == "pistes":
		_ouvrir_pistes()
	elif demande.begins_with("piste:"):
		_ouvrir_pistes()
		Ecrans.ouvrir("res://ecrans/pistes/page_piste.tscn", {"cle": demande.substr(6)})
