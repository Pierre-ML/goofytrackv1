class_name AideCapture
extends RefCounted
## Aide aux captures Movie Maker des écrans de ce lot. Une scène lancée directement (`godot res://ecrans/.../x.tscn`)
## se fait ouvrir par `Ecrans` (pile, Échap, focus). Variables : GOOFY_ECHELLE (échelle de l'interface), GOOFY_LANGUE=fr|en,
## GOOFY_PAD=1 (mode manette), GOOFY_SECTION=n (écran des paramètres : section affichée).


## À appeler au début de `_ready()` : vrai si l'écran s'est fait rouvrir par `Ecrans` (il faut alors sortir).
static func relancer_par_ecrans(ecran: Node) -> bool:
	if ecran.get_parent() == ecran.get_tree().root:
		ecran.get_node("/root/Ecrans").ouvrir.call_deferred(ecran.scene_file_path)
		ecran.queue_free()
		return true
	return false


## À appeler à la fin de `_ready()` : applique les variables d'environnement de capture.
static func appliquer(ecran: Node) -> void:
	if OS.get_environment("GOOFY_ECHELLE") != "":
		ecran.get_window().content_scale_factor = float(OS.get_environment("GOOFY_ECHELLE"))
	if OS.get_environment("GOOFY_LANGUE") != "":
		ecran.get_node("/root/Langue").changer(OS.get_environment("GOOFY_LANGUE"), false)
	if OS.get_environment("GOOFY_PAD") != "":
		var p := ecran.get_node("/root/Peripherique")
		p.mode = p.Mode.MANETTE
		p.souris_en_dernier = false
