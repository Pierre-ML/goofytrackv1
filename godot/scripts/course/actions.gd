extends RefCounted
# Les actions de la course ajoutées en code (les touches de la conduite sont dans project.godot) :
# fantôme (G), fantôme solide (O), revoir le replay (V / X de la manette), vitesses du replay (1, 2, 3).
# Touches physiques : elles marchent de la même façon en AZERTY.

const TOUCHES := {
	"fantome": [KEY_G],
	"solide": [KEY_O],
	"revoir": [KEY_V],
	"vitesse_demi": [KEY_1, KEY_KP_1],
	"vitesse_normale": [KEY_2, KEY_KP_2],
	"vitesse_double": [KEY_3, KEY_KP_3],
}
const BOUTONS_MANETTE := {"revoir": [JOY_BUTTON_X]}


static func enregistrer() -> void:
	for nom in TOUCHES:
		if InputMap.has_action(nom):
			continue
		InputMap.add_action(nom, 0.5)
		for touche in TOUCHES[nom]:
			var evenement := InputEventKey.new()
			evenement.physical_keycode = touche
			InputMap.action_add_event(nom, evenement)
		for bouton in BOUTONS_MANETTE.get(nom, []):
			var evenement := InputEventJoypadButton.new()
			evenement.button_index = bouton
			InputMap.action_add_event(nom, evenement)
