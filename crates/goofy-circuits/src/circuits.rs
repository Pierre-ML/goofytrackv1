//! The circuits built from real places (or drawn): where each one is and how its lap is found
//! (tools/circuits.js). `osm`, `heights` and `circuit` take one of these keys.

#[derive(Clone)]
/// One circuit. Fields that are `None` take the road builder's default.
pub struct Cfg {
    pub key: &'static str,
    /// prefix of the model's meshes (and of the part names declared by patch_bundle.js)
    pub mesh: &'static str,
    /// the four track part ids: road, start, checkpoint, finish
    pub ids: [u32; 4],
    /// longitude and latitude of the map's origin; everything is in metres from it (x east, z south)
    pub origin: [f64; 2],
    pub lon_metres: Option<f64>,
    /// the lap may use pedestrian streets and bus lanes too
    pub walk: bool,
    /// a lap on the streets: the points it goes through in turn, and where its start line is
    pub via: Option<&'static [[f64; 2]]>,
    pub start: Option<[f64; 2]>,
    /// instead of `via`: a surveyed racing line (a file of assets/maps) and where its start line is
    pub line: Option<&'static str>,
    pub start_lon_lat: Option<[f64; 2]>,
    /// how far from the lap the map is kept, in metres (everything when absent)
    pub reach: Option<f64>,
    /// forests are kept apart from the parks, to be planted as forests
    pub woods: bool,
    /// names on the map -> the name the town's scenery knows them by
    pub landmarks: &'static [(&'static str, &'static str)],
    /// width of the rivers and canals mapped as lines, by name
    pub water_widths: &'static [(&'static str, f64)],
    // road builder settings
    pub smoothing: Option<f64>,
    pub min_radius: Option<f64>,
    pub gates: Option<&'static [[f64; 2]]>,
    pub max_grade: Option<f64>,
    pub height_scale: Option<f64>,
    pub facets: Option<[usize; 2]>,
    pub road_half: Option<f64>,
    pub height_passes: Option<usize>,
    /// the land of a circuit drawn by hand: `hills`
    pub terrain_hills: Option<f64>,
    /// id of the same road with its pit lane open (endurance races)
    pub open_road: Option<u32>,
    /// a stunt track (make_stunt): the map tools do not apply to it
    pub stunt: bool,
}

const NONE: Cfg = Cfg {
    key: "",
    mesh: "",
    ids: [0; 4],
    origin: [0.0, 0.0],
    lon_metres: None,
    walk: false,
    via: None,
    start: None,
    line: None,
    start_lon_lat: None,
    reach: None,
    woods: false,
    landmarks: &[],
    water_widths: &[],
    smoothing: None,
    min_radius: None,
    gates: None,
    max_grade: None,
    height_scale: None,
    facets: None,
    road_half: None,
    height_passes: None,
    terrain_hills: None,
    open_road: None,
    stunt: false,
};

pub const CIRCUITS: &[Cfg] = &[
    Cfg {
        key: "montbeliard",
        mesh: "Montbeliard",
        ids: [244, 245, 246, 247],
        origin: [6.7990, 47.5100],
        lon_metres: Some(75300.0),
        // the boulevards round the old town; the start line on Avenue des Alliés, in front of the station
        via: Some(&[[58.0, -210.0], [-316.0, -34.0], [-320.0, 184.0], [239.0, 83.0]]),
        start: Some([150.0, -40.0]),
        water_widths: &[("L'Allan", 30.0), ("Canal du Rhône au Rhin - Branche Sud", 18.0), ("La Lizaine", 7.0)],
        landmarks: &[
            ("Château des Ducs de Wurtemberg", "chateau"),
            ("Temple Saint-Martin", "temple"),
            ("Halles de Montbéliard", "halles"),
            ("Hôtel de Ville de Montbéliard", "mairie"),
            ("Église Saint-Maimbœuf", "eglise"),
            ("Temple Saint-Georges", "templeGeorges"),
            ("Montbéliard", "gare"),
        ],
        ..NONE
    },
    Cfg {
        key: "strasbourg",
        mesh: "Strasbourg",
        ids: [248, 249, 250, 251],
        origin: [7.7480, 48.5820],
        walk: true,
        facets: Some([1, 1]),
        via: Some(&[[-345.0, -414.0], [305.0, -539.0], [753.0, -400.0], [560.0, 37.0], [40.0, 380.0], [-700.0, 60.0]]),
        start: Some([0.0, -480.0]),
        water_widths: &[
            ("L'Ill", 32.0),
            ("L'Ill Canalisé", 22.0),
            ("Fossé du Faux-Rempart", 22.0),
            ("Zornmühlkanal", 9.0),
            ("Düntzmühlkanal", 9.0),
            ("Spitzmühlkanal", 9.0),
            ("L'Aar", 20.0),
            ("Canal de Dérivation", 16.0),
        ],
        reach: Some(520.0),
        landmarks: &[
            ("Cathédrale Notre-Dame", "cathedrale"),
            ("Palais Rohan", "rohan"),
            ("Palais du Rhin", "palaisRhin"),
            ("Opéra du Rhin", "opera"),
            ("Église Saint-Paul", "saintPaul"),
            ("Église protestante Saint-Thomas", "saintThomas"),
            ("Hôtel de Ville", "mairie"),
            ("Barrage Vauban", "vauban"),
            ("Bibliothèque Nationale Universitaire de Strasbourg", "bnu"),
            ("Théâtre National de Strasbourg", "tns"),
            ("Palais de Justice", "justice"),
            ("Palais Universitaire", "universite"),
            ("Ancienne douane", "douane"),
            ("Aubette", "aubette"),
            ("Église protestante Saint-Pierre-le-Jeune", "saintPierre"),
            ("Hans von Altheimturm", "tour1"),
            ("Tour des Français", "tour2"),
            ("Tour du Bourreau", "tour3"),
            ("Heinrichsturm", "tour4"),
        ],
        ..NONE
    },
    Cfg {
        key: "dijon",
        mesh: "Dijon",
        ids: [252, 253, 254, 255],
        origin: [5.0415, 47.3220],
        walk: true,
        facets: Some([1, 1]),
        via: Some(&[[263.0, -517.0], [655.0, -127.0], [510.0, 308.0], [-224.0, 571.0], [-640.0, 150.0], [-368.0, -294.0], [-148.0, -393.0]]),
        start: Some([-192.0, -381.0]),
        water_widths: &[("L'Ouche", 16.0), ("Canal de Bourgogne", 18.0)],
        reach: Some(520.0),
        landmarks: &[
            ("Palais des Ducs et États de Bourgogne", "palais"),
            ("Cathédrale Saint-Bénigne", "cathedrale"),
            ("Église Notre-Dame", "notreDame"),
            ("Église Saint-Michel", "saintMichel"),
            ("Halles Centrales", "halles"),
            ("Théâtre Municipal", "theatre"),
            ("Église Saint-Philibert", "saintPhilibert"),
            ("Préfecture de la Côte-d’Or", "prefecture"),
            ("Hôtel des Postes", "poste"),
            ("Porte Guillaume", "porteGuillaume"),
            ("Tour Philippe Le Bon", "tourPhilippe"),
        ],
        ..NONE
    },
    Cfg {
        key: "spa",
        mesh: "Spa",
        ids: [236, 237, 238, 239],
        origin: [5.9690, 50.4370],
        woods: true,
        line: Some("spa_gps.json"),
        start_lon_lat: Some([5.96510, 50.44420]),
        smoothing: Some(6.0),
        min_radius: Some(19.0),
        reach: Some(900.0),
        facets: Some([4, 2]),
        landmarks: &[("Stand F1", "pitsF1"), ("Stand Endurance", "pitsEndurance"), ("Hôtel de la Source", "hotelSource")],
        ..NONE
    },
    // not a place on a map either: a Grand Prix circuit drawn by hand in a forest (`forest` writes its line, gravel
    // traps, grid and surroundings in the files the map tools would have made)
    Cfg {
        key: "forest",
        mesh: "Forest",
        ids: [228, 229, 230, 231],
        origin: [0.0, 0.0],
        line: Some("forest_line.json"),
        start_lon_lat: Some([0.0, 0.0]),
        road_half: Some(9.0), // 18 m of asphalt, room to overtake
        smoothing: Some(2.0),
        min_radius: Some(18.0),
        facets: Some([1, 1]),
        height_passes: Some(1), // its heights are drawn already: hardly smoothed
        max_grade: Some(0.11),
        // on straights, away from the gravel: one before each spin, one after each hairpin of the mountain, the last
        // one just past the bridge
        gates: Some(&[[0.216, 0.228], [0.425, 0.46], [0.565, 0.60], [0.721, 0.728], [0.858, 0.868]]),
        terrain_hills: Some(70.0),
        open_road: Some(227), // the road without the wall that closes the pit lane (endurance tournaments)
        ..NONE
    },
    // not a place on a map: a stunt track drawn by `stunt` (loop, jumps, wall ride, corkscrew)
    Cfg { key: "coaster", mesh: "Coaster", ids: [232, 233, 234, 235], stunt: true, ..NONE },
];

pub fn get(key: &str) -> Option<&'static Cfg> {
    CIRCUITS.iter().find(|c| c.key == key)
}

pub fn keys() -> Vec<&'static str> {
    CIRCUITS.iter().map(|c| c.key).collect()
}
