#[derive(Clone, Copy)]
pub struct ShakerSpec {
    pub min_rpm: i64,
    pub max_rpm: i64,
}

#[derive(Clone, Copy)]
pub struct ScaraSpec {
    pub z_m: (f64, f64),
    pub shoulder_rad: (f64, f64),
    pub elbow_rad: (f64, f64),
    pub wrist_rad: (f64, f64),
    pub gripper_m: (f64, f64),
}

#[derive(Clone, Copy)]
pub struct GantrySpec {
    pub x_m: (f64, f64),
    pub y_m: (f64, f64),
    pub z_m: (f64, f64),
}

#[derive(Clone, Copy)]
pub struct PipettingSpec {
    pub plunger_ul_per_m: f64,
    pub plunger_max_m: f64,
    pub channel_count: i64,
}
#[derive(Clone, Copy)]
pub struct TipHandlingSpec {
    pub pickup_stroke_m: f64,
    pub eject_stroke_m: f64,
}

#[derive(Clone, Copy)]
pub struct ReaderSpec {
    pub drawer_open_m: f64,
    pub door_open_rad: Option<f64>,
}

#[derive(Clone, Copy)]
pub struct HotelSpec {
    pub slots: usize,
    pub door_open_m: f64,
}

pub enum Kind {
    Scara(ScaraSpec),
    Shaker(ShakerSpec),
    LiquidHandler(GantrySpec, PipettingSpec, TipHandlingSpec),
    PlateReader(ReaderSpec),
    PlateHotel(HotelSpec),
}

#[cfg_attr(feature = "python", pyo3::pyclass(eq, eq_int, from_py_object))]
#[derive(Clone, Copy, PartialEq, clap::ValueEnum)]
pub enum ModelIdentifier {
    PrecisePf400,
    QInstrumentsBioshake3000Elm,
    HamiltonStarlet,
    BeckmanCytoflex,
    PlateFridge,
}

impl ModelIdentifier {
    pub fn kind(self) -> Kind {
        match self {
            ModelIdentifier::PrecisePf400 => Kind::Scara(ScaraSpec {
                z_m: (0.0, 0.4),
                shoulder_rad: (-1.6231, 1.6231),
                elbow_rad: (0.2095, 6.0737),
                wrist_rad: (-16.7551, 16.7551),
                gripper_m: (0.0, 0.03),
            }),
            ModelIdentifier::QInstrumentsBioshake3000Elm => Kind::Shaker(ShakerSpec {
                min_rpm: 200,
                max_rpm: 3000,
            }),
            ModelIdentifier::PlateFridge => Kind::PlateHotel(HotelSpec {
                slots: 4,
                door_open_m: 0.2,
            }),
            ModelIdentifier::HamiltonStarlet => Kind::LiquidHandler(
                GantrySpec {
                    x_m: (-0.35, 0.35),
                    y_m: (-0.3345, 0.2660),
                    z_m: (0.20, 0.5347),
                },
                PipettingSpec {
                    channel_count: 8,
                    plunger_ul_per_m: 1000.0,
                    plunger_max_m: 0.06,
                },
                TipHandlingSpec {
                    pickup_stroke_m: 0.005,
                    eject_stroke_m: 0.010,
                },
            ),
            ModelIdentifier::BeckmanCytoflex => Kind::PlateReader(ReaderSpec {
                drawer_open_m: 0.16,
                door_open_rad: Some(100f64.to_radians()),
            }),
        }
    }
}
