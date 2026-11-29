#[derive(Clone, Copy)]
pub struct ShakerSpec {
    pub min_rpm: i64,
    pub max_rpm: i64,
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

pub enum Kind {
    Pf400,
    Shaker(ShakerSpec),
    Starlet(PipettingSpec, TipHandlingSpec),
}

#[cfg_attr(feature = "python", pyo3::pyclass(eq, eq_int, from_py_object))]
#[derive(Clone, Copy, PartialEq, clap::ValueEnum)]
pub enum ModelIdentifier {
    PrecisePf400,
    QInstrumentsBioshake3000Elm,
    HamiltonStarlet,
}

impl ModelIdentifier {
    pub fn kind(self) -> Kind {
        match self {
            ModelIdentifier::PrecisePf400 => Kind::Pf400,
            ModelIdentifier::QInstrumentsBioshake3000Elm => Kind::Shaker(ShakerSpec {
                min_rpm: 200,
                max_rpm: 3000,
            }),

            ModelIdentifier::HamiltonStarlet => Kind::Starlet(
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
        }
    }
}
