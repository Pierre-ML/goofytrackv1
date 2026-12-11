extends AudioStreamPlayer
# Le son du moteur : la boucle de la carrosserie, dont la hauteur et le volume viennent de Strox (moteur_son()).

const FICHIERS := {
	"r26": "res://assets/audio/engine_r26.wav",
	"mp4_7a": "res://assets/audio/engine_mp4_7a.wav",
	"laguna": "res://assets/audio/engine_laguna.wav",
	"calibra": "res://assets/audio/engine_calibra.wav",
}
const FACTEUR_COUPURE := 0.1  # coupure d'allumage (passage de rapport) : le son retombe presque à zéro


func choisir(carrosserie: String) -> void:
	var chemin: String = FICHIERS.get(carrosserie, FICHIERS["r26"])
	var son := (load(chemin) as AudioStreamWAV).duplicate() as AudioStreamWAV
	# le .wav est joué en boucle sur toute sa durée
	var octets_par_echantillon := 2 if son.format == AudioStreamWAV.FORMAT_16_BITS else 1
	if son.stereo:
		octets_par_echantillon *= 2
	son.loop_mode = AudioStreamWAV.LOOP_FORWARD
	son.loop_begin = 0
	son.loop_end = son.data.size() / octets_par_echantillon
	stream = son
	if not playing:
		play()


# son : le dictionnaire de moteur_son() {hauteur, volume, coupure, ...}
func mettre_a_jour(son: Dictionary) -> void:
	pitch_scale = maxf(float(son.get("hauteur", 1.0)), 0.01)
	var volume := clampf(float(son.get("volume", 0.0)), 0.0, 2.0)
	if son.get("coupure", false):
		volume *= FACTEUR_COUPURE
	volume_db = linear_to_db(maxf(volume, 0.0001))


func mettre_en_pause(pause: bool) -> void:
	stream_paused = pause
