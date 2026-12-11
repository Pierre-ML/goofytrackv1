shader_type spatial;
// Sol à quadrillage : traits d'un mètre et de dix mètres, grands carreaux de dix mètres en damier léger.
// Calculé sur la position monde : le plan suit la voiture sans que le quadrillage ne bouge.

uniform vec3 couleur_sol : source_color = vec3(0.30, 0.34, 0.30);
uniform vec3 couleur_trait : source_color = vec3(0.85, 0.85, 0.8);

varying vec3 pos_monde;

void vertex() {
	pos_monde = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

// 1 sur un trait de la grille de pas donné, estompé quand les traits se resserrent sous le pixel
float trait(vec2 p, float pas, float epaisseur) {
	vec2 q = p / pas;
	vec2 largeur = fwidth(q);
	vec2 d = abs(fract(q - 0.5) - 0.5) / max(largeur, vec2(1e-5));
	float t = 1.0 - clamp(min(d.x, d.y) - epaisseur, 0.0, 1.0);
	return t * (1.0 - smoothstep(0.25, 0.6, max(largeur.x, largeur.y)));
}

void fragment() {
	vec2 p = pos_monde.xz;
	vec2 c = floor(p / 10.0);
	float damier = mod(c.x + c.y, 2.0);
	vec3 base = couleur_sol * (0.9 + 0.2 * damier);
	float t = max(trait(p, 1.0, 0.5) * 0.25, trait(p, 10.0, 0.9) * 0.8);
	ALBEDO = mix(base, couleur_trait, t);
	ROUGHNESS = 0.95;
	SPECULAR = 0.1;
}
