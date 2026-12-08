//! The places of apex-town.js: the colours of the ordinary houses, the landmarks of each town, said by hand
//! (the map gives footprints, not looks).

use super::maths::Col;
use super::palette as c;

/// A tower: round or square shaft, then a pointed roof, a flat top or a spire of its own.
#[derive(Clone, Default)]
pub struct Tower {
    pub round: bool,
    /// where it stands on a building's footprint (`ends`, `front`, `west` or `centre`)
    pub at: &'static str,
    pub radius: f64,
    pub height: f64,
    /// height of the pointed roof (0: none)
    pub roof: f64,
    pub wall: Col,
    pub top: Col,
    pub spire: Option<Spire>,
    pub flat_top: Option<Col>,
    pub turn: f64,
}

#[derive(Clone, Default)]
pub struct Spire {
    pub radius: f64,
    pub height: f64,
    /// 0: eight
    pub sides: usize,
    pub wall: Col,
}

/// A spire rising from the roof of a building.
#[derive(Clone, Default)]
pub struct Fleche {
    pub radius: f64,
    pub height: f64,
    pub wall: Col,
}

/// A gate: two piers and a lintel across the road.
#[derive(Clone, Default)]
pub struct Arch {
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    pub wall: Col,
}

/// How a building looks. Zero stands for "not said" where the JavaScript tests `o.x || default`.
#[derive(Clone, Default)]
pub struct Opts {
    pub height: f64,
    pub wall: Col,
    pub tiles: Col,
    pub rise: f64,
    pub ridge: f64,
    pub windows: bool,
    pub bay: f64,
    pub storey: f64,
    pub window_height: f64,
    pub window_width: f64,
    pub glass: Option<Col>,
    pub flat_roof: bool,
    pub lid: Option<Col>,
    pub glazed: bool,
    pub towers: Option<Tower>,
    pub fleche: Option<Fleche>,
    /// a tower or a gate the map has as a footprint (or a point) of its own: built in place of a house
    pub tower: Option<Tower>,
    pub arch: Option<Arch>,
}

/// The detailed fronts (the towns whose style has `rich`).
pub struct Rich {
    pub near: f64,
    pub far: f64,
    pub stone: [Col; 4],
    pub stone_share: f64,
    pub glazed: f64,
    pub plain_area: f64,
    pub trees: usize,
    pub lamps: usize,
}

pub struct Style {
    pub seed: f64,
    pub walls: Vec<Col>,
    pub tiles: Vec<Col>,
    pub floors: f64,
    pub steep: f64,
    pub detail: f64,
    pub hills: f64,
    /// the landmark whose footprint stands on a rock (Montbéliard's castle)
    pub rock: Option<&'static str>,
    pub rich: Option<Rich>,
    pub wild: bool,
    pub mountains: bool,
    /// what stands on the footprints the map names, in the order of the JavaScript object
    pub landmarks: Vec<(&'static str, Opts)>,
}

fn tower(round: bool, at: &'static str, radius: f64, height: f64, roof: f64, wall: Col, top: Col) -> Tower {
    Tower { round, at, radius, height, roof, wall, top, ..Default::default() }
}

/// The style of a town by the name in its json (Montbéliard's for any other).
pub fn style_of(name: &str) -> Style {
    match name {
        "strasbourg" => strasbourg(),
        "dijon" => dijon(),
        "spa" => spa(),
        "forest" => forest(),
        _ => montbeliard(),
    }
}

fn montbeliard() -> Style {
    Style {
        seed: 1397.0, // the county passes to the house of Württemberg
        // fronts of the old town: lime-washed in warm and pale colours, as in the towns of the Rhine
        walls: vec![
            [0.80, 0.66, 0.42],
            [0.84, 0.75, 0.52],
            [0.80, 0.60, 0.52],
            [0.74, 0.52, 0.42],
            [0.66, 0.74, 0.62],
            [0.62, 0.72, 0.80],
            [0.85, 0.81, 0.72],
            [0.78, 0.71, 0.60],
            [0.82, 0.56, 0.36],
            [0.72, 0.65, 0.76],
            [0.86, 0.78, 0.58],
            [0.76, 0.76, 0.72],
        ],
        tiles: vec![[0.52, 0.27, 0.19], [0.47, 0.24, 0.18], [0.57, 0.31, 0.21], [0.44, 0.25, 0.20]],
        floors: 0.0,
        steep: 0.24,
        detail: 95.0,
        hills: 1.0,
        rock: Some("chateau"),
        rich: None,
        wild: false,
        mountains: false,
        landmarks: vec![
            (
                "chateau",
                Opts {
                    height: 15.0,
                    wall: c::CASTLE,
                    tiles: c::CASTLE_ROOF,
                    rise: 6.0,
                    ridge: 0.3,
                    windows: true,
                    bay: 4.0,
                    towers: Some(tower(true, "ends", 6.5, 27.0, 12.0, c::CASTLE, c::CASTLE_ROOF)),
                    ..Default::default()
                },
            ),
            (
                "temple",
                Opts {
                    height: 14.0,
                    wall: c::STONE,
                    tiles: [0.47, 0.24, 0.18],
                    rise: 7.0,
                    ridge: 0.25,
                    windows: true,
                    bay: 4.5,
                    storey: 14.0,
                    window_height: 7.0,
                    window_width: 1.6,
                    ..Default::default()
                },
            ),
            ("mairie", Opts { height: 12.0, wall: c::PINK_STONE, tiles: c::SLATE, rise: 4.0, windows: true, ..Default::default() }),
            ("halles", Opts { height: 9.0, wall: [0.85, 0.81, 0.72], tiles: [0.52, 0.27, 0.19], rise: 7.0, ridge: 0.3, windows: true, bay: 3.4, ..Default::default() }),
            (
                "eglise",
                Opts {
                    height: 17.0,
                    wall: c::STONE,
                    tiles: c::SLATE,
                    rise: 6.0,
                    ridge: 0.25,
                    windows: true,
                    bay: 5.0,
                    storey: 17.0,
                    window_height: 8.0,
                    window_width: 1.7,
                    towers: Some(tower(false, "front", 4.2, 30.0, 11.0, c::STONE, c::SLATE)),
                    ..Default::default()
                },
            ),
            (
                "templeGeorges",
                Opts { height: 11.0, wall: c::STONE, tiles: [0.57, 0.31, 0.21], rise: 5.0, windows: true, bay: 4.0, storey: 11.0, window_height: 5.0, ..Default::default() },
            ),
        ],
    }
}

fn strasbourg() -> Style {
    let tower_of_bridge = Opts { height: 22.0, wall: c::VOSGES, tiles: [0.38, 0.23, 0.18], rise: 9.0, ridge: 0.1, ..Default::default() };
    let palace = Opts {
        height: 19.0,
        wall: c::PALE_STONE,
        tiles: c::SLATE,
        rise: 5.0,
        windows: true,
        bay: 4.0,
        storey: 6.0,
        window_height: 3.2,
        window_width: 1.5,
        ..Default::default()
    };
    let with = |height: f64| Opts { height, ..palace.clone() };
    Style {
        seed: 1439.0, // the cathedral's spire is finished
        // Alsace: white, cream and ochre fronts, some pink and pale green, under steep brown roofs
        walls: vec![
            [0.86, 0.84, 0.78],
            [0.84, 0.78, 0.62],
            [0.80, 0.66, 0.46],
            [0.78, 0.60, 0.50],
            [0.70, 0.74, 0.62],
            [0.82, 0.80, 0.70],
            [0.76, 0.56, 0.42],
            [0.86, 0.82, 0.66],
            [0.72, 0.70, 0.66],
            [0.80, 0.72, 0.60],
        ],
        tiles: vec![[0.42, 0.25, 0.19], [0.38, 0.23, 0.18], [0.47, 0.28, 0.20], [0.35, 0.24, 0.20]],
        floors: 1.0,
        steep: 0.36,
        detail: 70.0,
        hills: 0.25,
        rock: None,
        rich: None,
        wild: false,
        mountains: false,
        landmarks: vec![
            // Notre-Dame: pink sandstone of the Vosges, one spire only, 142 m, on the north side of the west front
            (
                "cathedrale",
                Opts {
                    height: 32.0,
                    wall: c::VOSGES,
                    tiles: c::COPPER,
                    rise: 12.0,
                    ridge: 0.2,
                    windows: true,
                    bay: 7.0,
                    storey: 32.0,
                    window_height: 16.0,
                    window_width: 2.4,
                    towers: Some(Tower {
                        spire: Some(Spire { radius: 6.5, height: 76.0, sides: 8, wall: c::VOSGES }),
                        flat_top: Some(c::VOSGES),
                        ..tower(false, "west", 8.0, 66.0, 0.0, c::VOSGES, [0.0; 3])
                    }),
                    ..Default::default()
                },
            ),
            (
                "saintPaul",
                Opts {
                    height: 22.0,
                    wall: c::PINK_STONE,
                    tiles: c::SLATE,
                    rise: 8.0,
                    ridge: 0.22,
                    windows: true,
                    bay: 6.0,
                    storey: 22.0,
                    window_height: 11.0,
                    window_width: 2.0,
                    towers: Some(tower(false, "front", 4.6, 46.0, 30.0, c::PINK_STONE, c::SLATE)),
                    ..Default::default()
                },
            ),
            (
                "saintThomas",
                Opts {
                    height: 18.0,
                    wall: c::PINK_STONE,
                    tiles: [0.38, 0.23, 0.18],
                    rise: 9.0,
                    ridge: 0.25,
                    windows: true,
                    bay: 6.0,
                    storey: 18.0,
                    window_height: 9.0,
                    window_width: 1.8,
                    towers: Some(tower(false, "west", 6.0, 34.0, 8.0, c::PINK_STONE, c::SLATE)),
                    ..Default::default()
                },
            ),
            (
                "saintPierre",
                Opts {
                    height: 15.0,
                    wall: c::PINK_STONE,
                    tiles: [0.42, 0.25, 0.19],
                    rise: 8.0,
                    ridge: 0.25,
                    windows: true,
                    bay: 5.0,
                    storey: 15.0,
                    window_height: 7.0,
                    towers: Some(tower(false, "west", 4.0, 30.0, 14.0, c::PINK_STONE, c::SLATE)),
                    ..Default::default()
                },
            ),
            ("rohan", Opts { wall: [0.86, 0.78, 0.62], ..palace.clone() }),
            ("opera", with(20.0)),
            ("mairie", with(14.0)),
            ("aubette", with(15.0)),
            ("palaisRhin", Opts { height: 22.0, towers: Some(tower(true, "centre", 11.0, 30.0, 12.0, c::PALE_STONE, c::SLATE)), ..palace.clone() }),
            ("bnu", Opts { height: 21.0, towers: Some(tower(true, "centre", 9.0, 28.0, 9.0, c::PALE_STONE, c::COPPER)), ..palace.clone() }),
            ("tns", with(20.0)),
            ("justice", with(20.0)),
            ("universite", with(20.0)),
            ("douane", Opts { height: 13.0, wall: [0.84, 0.78, 0.62], tiles: [0.42, 0.25, 0.19], rise: 9.0, ridge: 0.2, windows: true, ..Default::default() }),
            // the towers of the Ponts Couverts
            ("tour1", tower_of_bridge.clone()),
            ("tour2", tower_of_bridge.clone()),
            ("tour3", tower_of_bridge.clone()),
            ("tour4", tower_of_bridge),
        ],
    }
}

fn dijon() -> Style {
    let stone = Opts {
        height: 17.0,
        wall: c::PALE_STONE,
        tiles: c::SLATE,
        rise: 5.0,
        windows: true,
        bay: 4.0,
        storey: 5.5,
        window_height: 3.0,
        window_width: 1.4,
        ..Default::default()
    };
    let church = Opts {
        height: 20.0,
        wall: c::PALE_STONE,
        rise: 9.0,
        ridge: 0.22,
        windows: true,
        bay: 6.0,
        storey: 20.0,
        window_height: 10.0,
        window_width: 2.0,
        ..Default::default()
    };
    Style {
        seed: 1364.0, // Philip the Bold becomes duke of Burgundy
        // Burgundy limestone: creams and warm greys, a few ochres
        walls: vec![
            [0.86, 0.80, 0.68],
            [0.82, 0.76, 0.64],
            [0.88, 0.84, 0.74],
            [0.78, 0.72, 0.62],
            [0.84, 0.74, 0.58],
            [0.80, 0.78, 0.72],
            [0.86, 0.78, 0.66],
            [0.76, 0.70, 0.60],
        ],
        tiles: vec![[0.50, 0.28, 0.20], [0.44, 0.27, 0.21], [0.36, 0.30, 0.28], [0.54, 0.32, 0.22]],
        floors: 1.0,
        steep: 0.30,
        detail: 70.0,
        hills: 0.6,
        rock: None,
        // detailed fronts: windows with sills and shutters, shops and awnings on the street, string courses and cornices,
        // stone buildings under slate mansards with dormers and balconies, chimneys, plane trees and lamps along the road
        rich: Some(Rich {
            near: 140.0, // full detail within `near` metres of the road, windows only up to `far`
            far: 330.0,
            stone: [[0.88, 0.84, 0.74], [0.84, 0.80, 0.70], [0.90, 0.86, 0.77], [0.86, 0.81, 0.69]], // the limestone fronts
            stone_share: 0.65, // share of the buildings of four floors or more built in stone under a mansard
            glazed: 0.015,     // share of the houses under glazed tiles
            plain_area: 5000.0, // footprints larger than this are schools, halls and shops: flat roofs
            trees: 5,          // along the road: a plane tree every 5 cross-sections a side, a lamp every 10
            lamps: 10,
        }),
        wild: false,
        mountains: false,
        landmarks: vec![
            ("palais", Opts { height: 18.0, ..stone.clone() }),
            // the dukes' tower, over the palace
            ("tourPhilippe", Opts { tower: Some(Tower { flat_top: Some(c::PALE_STONE), ..tower(false, "", 5.5, 46.0, 0.0, c::PALE_STONE, [0.0; 3]) }), ..Default::default() }),
            // Saint-Bénigne: glazed roof, a 93 m spire over the crossing
            (
                "cathedrale",
                Opts {
                    height: 24.0,
                    glazed: true,
                    towers: Some(tower(false, "front", 5.0, 42.0, 16.0, c::PALE_STONE, c::GLAZED[0])),
                    fleche: Some(Fleche { radius: 3.0, height: 93.0, wall: c::SLATE }),
                    ..church.clone()
                },
            ),
            ("notreDame", Opts { tiles: c::SLATE, towers: Some(tower(false, "centre", 4.0, 40.0, 14.0, c::PALE_STONE, c::SLATE)), ..church.clone() }),
            ("saintMichel", Opts { tiles: c::SLATE, towers: Some(tower(false, "front", 5.0, 44.0, 7.0, c::PALE_STONE, c::COPPER)), ..church.clone() }),
            (
                "saintPhilibert",
                Opts { height: 15.0, tiles: c::SLATE, towers: Some(tower(false, "centre", 3.4, 28.0, 22.0, c::PALE_STONE, c::PALE_STONE)), ..church.clone() },
            ),
            (
                "halles",
                Opts {
                    height: 10.0,
                    wall: c::IRON,
                    tiles: c::SLATE,
                    rise: 4.0,
                    ridge: 0.5,
                    windows: true,
                    bay: 3.0,
                    storey: 10.0,
                    window_height: 6.0,
                    window_width: 2.0,
                    glass: Some(c::GLASS),
                    ..Default::default()
                },
            ),
            ("theatre", stone.clone()),
            ("prefecture", stone.clone()),
            ("poste", Opts { height: 20.0, ..stone.clone() }),
            // the gate on Place Darcy
            ("porteGuillaume", Opts { arch: Some(Arch { width: 12.0, depth: 5.0, height: 13.0, wall: c::PALE_STONE }), ..Default::default() }),
        ],
    }
}

fn spa() -> Style {
    let pits = Opts {
        height: 12.0,
        wall: c::WHITE,
        flat_roof: true,
        windows: true,
        bay: 6.0,
        storey: 4.0,
        window_height: 2.4,
        window_width: 4.5,
        glass: Some(c::GLASS),
        ..Default::default()
    };
    Style {
        seed: 1921.0, // the first race on the triangle Francorchamps - Malmedy - Stavelot
        // the Ardennes: grey stone and white render under slate
        walls: vec![[0.80, 0.80, 0.78], [0.66, 0.64, 0.60], [0.74, 0.72, 0.68], [0.84, 0.83, 0.80], [0.60, 0.58, 0.55]],
        tiles: vec![c::SLATE, [0.34, 0.35, 0.38], [0.27, 0.29, 0.33], [0.36, 0.33, 0.33]],
        floors: 0.0,
        steep: 0.30,
        detail: 140.0,
        hills: 1.0,
        rock: None,
        rich: None,
        wild: false,
        mountains: false,
        landmarks: vec![
            ("pitsF1", Opts { height: 14.0, ..pits.clone() }),
            ("pitsEndurance", pits),
            ("hotelSource", Opts { height: 13.0, wall: [0.84, 0.83, 0.80], tiles: c::SLATE, rise: 4.0, windows: true, ..Default::default() }),
        ],
    }
}

fn forest() -> Style {
    let pits = Opts {
        height: 9.0,
        wall: c::WHITE,
        flat_roof: true,
        windows: true,
        bay: 6.0,
        storey: 4.5,
        window_height: 2.6,
        window_width: 4.5,
        glass: Some(c::GLASS),
        ..Default::default()
    };
    Style {
        seed: 1922.0, // Monza's autodrome is built in the royal park, in a hundred days
        walls: vec![[0.86, 0.86, 0.86], [0.78, 0.80, 0.82], [0.70, 0.72, 0.75]],
        tiles: vec![c::SLATE, [0.34, 0.35, 0.38]],
        floors: 0.0,
        steep: 0.30,
        detail: 140.0,
        hills: 1.0,
        rock: None,
        rich: None,
        wild: true,      // no town: meadows up to the road, the forest behind the barriers
        mountains: true, // a range of high mountains all round, beyond the circuit's own land
        landmarks: vec![
            // the garages' fronts are dressed by the pit lane's own scenery (see the pit lane below)
            ("pits", Opts { windows: false, ..pits.clone() }),
            ("tower", Opts { height: 30.0, bay: 3.0, storey: 3.4, window_height: 2.4, window_width: 2.4, ..pits }),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_town_has_its_style() {
        assert_eq!(style_of("dijon").seed, 1364.0);
        assert_eq!(style_of("spa").landmarks.len(), 3);
        assert!(style_of("forest").wild && style_of("forest").mountains);
        assert_eq!(style_of("anything else").seed, 1397.0);
        assert!(style_of("dijon").rich.is_some() && style_of("strasbourg").rich.is_none());
    }
}
