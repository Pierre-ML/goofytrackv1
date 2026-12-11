extends Camera3D
# Les quatre vues du mod (game/mod/apex-spectate.js) : Poursuite, Large, Embarquée, TV.
# Le lissage dépend du temps d'image : il ne touche que l'affichage, jamais la simulation.

enum Vue { POURSUITE, LARGE, EMBARQUEE, TV }

const NOMS := ["Poursuite", "Large", "Embarquée", "TV"]
# distance derrière la voiture et hauteur au-dessus d'elle (mètres), comme VIEWS du mod
const DERRIERE := [6.4, 14.0]
const HAUTEUR := [2.2, 5.5]
const REGARD_HAUT := 0.9  # la caméra regarde 0,9 m au-dessus du centre de la voiture
const TV_DEVANT := 48.0  # TV_AHEAD : le point fixe est devant la voiture...
const TV_COTE := 12.0  # ... sur le côté de la route (un côté puis l'autre)...
const TV_HAUT := 4.5  # ... en hauteur
const TV_PORTEE := 75.0  # au-delà, la caméra TV passe au point suivant
const TV_REGARD_HAUT := 0.6
const SAUT := 30.0  # un saut de plus de 30 m en une image (réapparition) : la caméra n'y glisse pas
const LISSAGE_CAP := 5.0  # ease(dt, 5) : le cap de la voiture
const LISSAGE_POSITION := 10.0  # ease(dt, 10) : la position de la caméra
# Embarquée : le mod prend la caméra du cockpit du modèle ; ici un point fixe dans le repère de la voiture
const COCKPIT := Vector3(0.0, 0.72, 0.1)

var vue: int = Vue.POURSUITE
var _oeil := Vector3.ZERO
var _cap := 0.0
var _tv := Vector3.ZERO
var _tv_valide := false
var _tv_cote := 1.0
var _derniere := Vector3.ZERO
var _initialisee := false


func _ready() -> void:
	fov = 70.0
	near = 0.05
	far = 4000.0
	current = true


func nom_vue() -> String:
	return NOMS[vue]


func vue_suivante() -> void:
	definir_vue((vue + 1) % NOMS.size())


func definir_vue(nouvelle: int) -> void:
	vue = nouvelle
	_tv_valide = false
	_initialisee = false  # la nouvelle vue se place d'un coup


# Placement de la caméra pour l'image affichée (delta : temps d'image, affichage seulement).
func suivre(position_voiture: Vector3, rotation_voiture: Quaternion, delta: float) -> void:
	var avant := rotation_voiture * Vector3(0, 0, 1)  # l'avant de la voiture est +Z local
	var saut := not _initialisee or _derniere.distance_to(position_voiture) > SAUT
	_derniere = position_voiture
	_initialisee = true
	var cap := atan2(avant.x, avant.z)
	_cap = cap if saut else _melanger_angle(_cap, cap, _facilite(delta, LISSAGE_CAP))

	if vue == Vue.EMBARQUEE:
		global_position = position_voiture + rotation_voiture * COCKPIT
		global_basis = Basis(rotation_voiture) * Basis(Vector3.UP, PI)  # la caméra regarde vers -Z : on la tourne vers +Z
		return

	if vue == Vue.TV:
		if saut or not _tv_valide or _tv.distance_to(position_voiture) > TV_PORTEE:
			_tv_cote = -_tv_cote
			var h := Vector2(avant.x, avant.z).length()
			var cote := Vector3(avant.z / h, 0, -avant.x / h) if h > 1e-3 else Vector3.RIGHT
			var devant := TV_DEVANT * (0.4 if saut else 1.0)
			_tv = position_voiture + avant * devant + cote * TV_COTE * _tv_cote + Vector3(0, TV_HAUT, 0)
			_tv_valide = true
		global_position = _tv
		look_at(position_voiture + Vector3(0, TV_REGARD_HAUT, 0), Vector3.UP)
		return

	var derriere: float = DERRIERE[vue]
	var haut: float = HAUTEUR[vue]
	var voulu := position_voiture + Vector3(-sin(_cap) * derriere, haut, -cos(_cap) * derriere)
	_oeil = voulu if saut else _oeil.lerp(voulu, _facilite(delta, LISSAGE_POSITION))
	global_position = _oeil
	look_at(position_voiture + Vector3(0, REGARD_HAUT, 0), Vector3.UP)


func _facilite(delta: float, vitesse: float) -> float:
	return 1.0 - exp(-delta * vitesse)


func _melanger_angle(a: float, b: float, k: float) -> float:
	return a + atan2(sin(b - a), cos(b - a)) * k
