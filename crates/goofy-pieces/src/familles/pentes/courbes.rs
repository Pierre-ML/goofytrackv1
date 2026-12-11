//! Profil courbe de la pente raide 88 (quart de cercle), mesuré au rayon sur la pièce d'origine.
//!
//! - 88 : quart de cercle de rayon 20 m centré en (z = 10 ; h = 20), 31 segments d'angle égal.

/// Quart de cercle de 88 : 31 segments, de (-10 ; 20) à (10 ; 0).
pub fn quart_de_cercle(segments: usize) -> Vec<[f64; 2]> {
    // cercle mesuré : centre (9,99994 ; 19,99996), rayon 19,99974 (le sommet de départ reste à (-10 ; 20))
    let mut v: Vec<[f64; 2]> = (0..=segments)
        .map(|j| {
            let phi = std::f64::consts::FRAC_PI_2 * j as f64 / segments as f64;
            [9.999_94 - 19.999_74 * phi.cos(), 19.999_96 - 19.999_74 * phi.sin()]
        })
        .collect();
    v[0] = [-10.0, 20.0];
    // premier segment mesuré à la pente -38,967 (il compte beaucoup : la pente est raide)
    v[1][0] = -10.0 + (20.0 - v[1][1]) / 38.967;
    v[segments] = [10.0, 0.0];
    v
}
