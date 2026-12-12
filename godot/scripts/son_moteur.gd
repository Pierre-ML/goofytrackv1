extends AudioStreamPlayer
# Le son du moteur : la boucle de la carrosserie, dont la hauteur et le volume viennent de Strox (moteur_son()).
# La boîte de vitesses de Strox (comme game/mod/apex-gearbox.js) fait monter le régime dans un rapport, le fait retomber à
# chaque passage et coupe l'allumage quelques centièmes de seconde (clé « coupure ») : la hauteur et le volume reçus
# suivent déjà tout cela, ce script ne les lisse pas. Il retient le rapport (clé « rapport ») et compte les passages.

const FICHIERS := {
	"r26": "res://assets/audio/engine_r26.wav",
	"mp4_7a": "res://assets/audio/engine_mp4_7a.wav",
	"laguna": "res://assets/audio/engine_laguna.wav",
	"calibra": "res://assets/audio/engine_calibra.wav",
}
const FACTEUR_COUPURE := 0.1  # coupure d'allumage (passage de rapport) : le son retombe presque à zéro

var rapport_actuel := 0  # le rapport de la dernière mise à jour (0 point mort, -1 marche arrière)
var passages_de_rapport := 0  # nombre de changements de rapport entendus depuis le début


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
	var rapport := int(son.get("rapport", 0))
	if rapport != rapport_actuel:
		if rapport_actuel != 0 and rapport != 0:
			passages_de_rapport += 1
		rapport_actuel = rapport
	pitch_scale = maxf(float(son.get("hauteur", 1.0)), 0.01)
	var volume := clampf(float(son.get("volume", 0.0)), 0.0, 2.0)
	if son.get("coupure", false):
		volume *= FACTEUR_COUPURE
	volume_db = linear_to_db(maxf(volume, 0.0001))


func mettre_en_pause(pause: bool) -> void:
	stream_paused = pause
