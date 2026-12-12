class_name MiniaturesPistes
extends Node
## Vignettes des pistes : une vue du dessus de chaque piste (les pièces en blanc sur fond transparent, le départ en
## rouge), dessinée par Godot à partir de nos propres `.piste` (jamais d'une image du jeu d'origine).
##
## Chaque vignette est dessinée une fois, au premier affichage, par une caméra orthographique dans un SubViewport, puis
## gardée dans `user://miniatures/<clé>_<empreinte>.png` (l'empreinte est le MD5 du `.piste` : une piste modifiée est
## redessinée). Sans affichage (mode headless) rien n'est dessiné : `texture()` rend `null`.
##
## `texture(cle)` rend la vignette si elle est prête (mémoire ou cache disque), sinon `null` et la met en file ; le signal
## `prete(cle, texture)` annonce chaque vignette terminée. Les vignettes sont faites l'une après l'autre.

signal prete(cle: String, texture: Texture2D)

const DOSSIER_CACHE := "user://miniatures"
const TAILLE := 320
## Marge autour de la piste (part de sa plus grande dimension).
const MARGE := 0.06

var _memoire := {} # cle -> Texture2D
var _file: Array[String] = []
var _en_cours := false


func texture(cle: String) -> Texture2D:
	if _memoire.has(cle):
		return _memoire[cle]
	var chemin := _chemin_cache(cle)
	if FileAccess.file_exists(chemin):
		var image := Image.load_from_file(chemin)
		if image != null and not image.is_empty():
			_memoire[cle] = ImageTexture.create_from_image(image)
			return _memoire[cle]
	if DisplayServer.get_name() != "headless" and not _file.has(cle):
		_file.append(cle)
		if not _en_cours:
			_traiter.call_deferred()
	return null


func _chemin_cache(cle: String) -> String:
	var md5 := FileAccess.get_md5(CataloguePistes.DOSSIER + cle + ".piste")
	return DOSSIER_CACHE.path_join("%s_%s.png" % [cle, md5.left(12)])


func _traiter() -> void:
	_en_cours = true
	while not _file.is_empty():
		var cle: String = _file.pop_front()
		var image: Image = await _dessiner(cle)
		if image != null:
			DirAccess.make_dir_recursive_absolute(DOSSIER_CACHE)
			image.save_png(_chemin_cache(cle))
			_memoire[cle] = ImageTexture.create_from_image(image)
			prete.emit(cle, _memoire[cle])
		await get_tree().process_frame
	_en_cours = false


func _dessiner(cle: String) -> Image:
	var simulation := SimulationStrox.new()
	if not simulation.charger_piste(FileAccess.get_file_as_bytes(CataloguePistes.DOSSIER + cle + ".piste")):
		return null
	var fenetre := SubViewport.new()
	fenetre.size = Vector2i(TAILLE, TAILLE)
	fenetre.transparent_bg = true
	fenetre.own_world_3d = true
	fenetre.msaa_3d = Viewport.MSAA_4X
	fenetre.render_target_update_mode = SubViewport.UPDATE_ONCE
	add_child(fenetre)
	var blanc := StandardMaterial3D.new()
	blanc.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	blanc.albedo_color = Color(0.97, 0.98, 1.0)
	blanc.cull_mode = BaseMaterial3D.CULL_DISABLED
	# Les pièces : chaque glb est chargé une fois (comme `circuit.gd`), les maillages retrouvés par leur nom.
	var scenes := {}
	var maillages := {}
	var boite := AABB()
	var premiere := true
	for piece in simulation.pieces_affichage():
		var affichage: String = piece["affichage"]
		if not maillages.has(affichage):
			maillages[affichage] = _maillage(affichage, scenes)
		var maillage: Mesh = maillages[affichage]
		if maillage == null:
			continue
		var instance := MeshInstance3D.new()
		instance.mesh = maillage
		instance.material_override = blanc
		instance.transform = Transform3D(Basis(piece["rotation"]), piece["position"])
		instance.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		fenetre.add_child(instance)
		var zone := instance.transform * maillage.get_aabb()
		boite = zone if premiere else boite.merge(zone)
		premiere = false
	if premiere:
		fenetre.queue_free()
		_liberer(scenes)
		return null
	# Le départ, en rouge : un petit cube à la position de la voiture.
	var depart := MeshInstance3D.new()
	var cube := BoxMesh.new()
	var cote := maxf(boite.size.x, boite.size.z) * 0.035
	cube.size = Vector3(cote, 2.0, cote)
	depart.mesh = cube
	var rouge := StandardMaterial3D.new()
	rouge.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	rouge.albedo_color = Couleurs.ACCENT
	depart.material_override = rouge
	depart.position = simulation.position() + Vector3(0, boite.size.y + 20.0, 0)
	fenetre.add_child(depart)
	# Caméra orthographique au-dessus, le nord (−Z) vers le haut de l'image.
	var camera := Camera3D.new()
	camera.projection = Camera3D.PROJECTION_ORTHOGONAL
	camera.size = maxf(boite.size.x, boite.size.z) * (1.0 + 2.0 * MARGE)
	camera.near = 1.0
	camera.far = boite.size.y + 400.0
	fenetre.add_child(camera)
	var centre := boite.get_center()
	camera.transform = Transform3D(Basis.looking_at(Vector3.DOWN, Vector3(0, 0, -1)), Vector3(centre.x, boite.end.y + 100.0, centre.z))
	camera.current = true
	await RenderingServer.frame_post_draw
	await RenderingServer.frame_post_draw
	var image := fenetre.get_texture().get_image()
	fenetre.queue_free()
	_liberer(scenes)
	return image


func _liberer(scenes: Dictionary) -> void:
	for scene in scenes.values():
		if scene != null:
			scene.free()


func _maillage(affichage: String, scenes: Dictionary) -> Mesh:
	var parties := affichage.split("#")
	var chemin := "res://assets/" + parties[0]
	if not scenes.has(chemin):
		var paquet := load(chemin) as PackedScene if ResourceLoader.exists(chemin) else null
		scenes[chemin] = paquet.instantiate() if paquet != null else null
	var racine := scenes[chemin] as Node
	if racine == null or parties.size() < 2:
		return null
	var noeud := racine.find_child(parties[1], true, false) as MeshInstance3D
	return _sans_decor(noeud.mesh) if noeud != null else null


## Le maillage sans les surfaces d'herbe, de sable ou de gravier (matériaux colorés) : une route de circuit regroupe parfois
## tout ce qui se trouve au sol, et la vignette ne doit montrer que le ruban gris et blanc. Seulement pour un maillage de
## plus de quatre surfaces (les routes sans décor n'ont que deux ou trois matériaux, gardés tels quels).
static func _sans_decor(maillage: Mesh) -> Mesh:
	if maillage == null or maillage.get_surface_count() <= 4:
		return maillage
	var filtre := ArrayMesh.new()
	for i in maillage.get_surface_count():
		var materiau := maillage.surface_get_material(i) as BaseMaterial3D
		if materiau != null:
			var c := materiau.albedo_color
			var haut := maxf(c.r, maxf(c.g, c.b))
			var bas := minf(c.r, minf(c.g, c.b))
			if haut > 0.0 and (haut - bas) / haut > 0.12:
				continue
		filtre.add_surface_from_arrays(maillage.surface_get_primitive_type(i), maillage.surface_get_arrays(i))
	return filtre if filtre.get_surface_count() > 0 else maillage
