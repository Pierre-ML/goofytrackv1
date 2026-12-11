class_name Capture
extends RefCounted
# Capture automatique pour la vérification visuelle (GOOFY_CAPTURE=1) : la voiture accélère toute seule,
# braque un peu à droite, et la caméra change toutes les 60 images.
#
#   GOOFY_CAPTURE=1 godot --path godot --write-movie <dossier>/capture.png --fixed-fps 60 --quit-after 240

const IMAGES_PAR_VUE := 60


static func actif() -> bool:
	return OS.get_environment("GOOFY_CAPTURE") == "1"


# image : numéro de l'image affichée (0, 1, 2...) -> commandes {haut, droite, bas, gauche}
static func commandes(image: int) -> Dictionary:
	return {"haut": true, "droite": image >= 90 and image < 150, "bas": false, "gauche": false}


static func vue(image: int) -> int:
	return (image / IMAGES_PAR_VUE) % 4
