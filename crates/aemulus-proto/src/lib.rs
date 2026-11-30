#![allow(non_camel_case_types, clippy::all)]

pub mod sim {
    pub mod v1 {
        include!("gen/aemulus/sim/v1/aemulus.sim.v1.rs");
    }
}

pub mod sila2 {
    pub mod org {
        pub mod silastandard {
            include!("gen/sila2/org/silastandard/sila2.org.silastandard.rs");
            pub mod core {
                pub mod silaservice {
                    pub mod v1 {
                        include!(
                            "gen/sila2/org/silastandard/core/silaservice/v1/sila2.org.silastandard.core.silaservice.v1.rs"
                        );
                    }
                }
            }
        }
    }
    pub mod dev {
        pub mod arturgalstyan {
            pub mod storage {
                pub mod platehotel {
                    pub mod v1 {
                        include!(
                            "gen/sila2/dev/arturgalstyan/storage/platehotel/v1/sila2.dev.arturgalstyan.storage.platehotel.v1.rs"
                        );
                    }
                }
            }

            pub mod robots {
                pub mod pf400 {
                    pub mod v1 {
                        include!(
                            "gen/sila2/dev/arturgalstyan/robots/pf400/v1/sila2.dev.arturgalstyan.robots.pf400.v1.rs"
                        );
                    }
                }
            }
            pub mod liquidhandlers {
                pub mod pipetting {
                    pub mod v1 {
                        include!(
                            "gen/sila2/dev/arturgalstyan/liquidhandlers/pipetting/v1/sila2.dev.arturgalstyan.liquidhandlers.pipetting.v1.rs"
                        );
                    }
                }
                pub mod tiphandling {
                    pub mod v1 {
                        include!(
                            "gen/sila2/dev/arturgalstyan/liquidhandlers/tiphandling/v1/sila2.dev.arturgalstyan.liquidhandlers.tiphandling.v1.rs"
                        );
                    }
                }
                pub mod starlet {
                    pub mod v1 {
                        include!(
                            "gen/sila2/dev/arturgalstyan/liquidhandlers/starlet/v1/sila2.dev.arturgalstyan.liquidhandlers.starlet.v1.rs"
                        );
                    }
                }
            }

            pub mod readers {
                pub mod platereader {
                    pub mod v1 {
                        include!(
                            "gen/sila2/dev/arturgalstyan/readers/platereader/v1/sila2.dev.arturgalstyan.readers.platereader.v1.rs"
                        );
                    }
                }
            }

            pub mod shakers {
                pub mod shakercontroller {
                    pub mod v1 {
                        include!(
                            "gen/sila2/dev/arturgalstyan/shakers/shakercontroller/v1/sila2.dev.arturgalstyan.shakers.shakercontroller.v1.rs"
                        );
                    }
                }
            }
        }
    }
}

/// The feature definitions (FDL XML) as text, for `SiLAService.GetFeatureDefinition`.
pub mod features {
    pub const SILA_SERVICE: &str = include_str!("gen/features/SiLAService-v1_0.sila.xml");
    pub const PF400: &str = include_str!("gen/features/Pf400-v1_0.sila.xml");
    pub const SHAKER_CONTROLLER: &str = include_str!("gen/features/ShakerController-v1_0.sila.xml");
    pub const PIPETTING: &str = include_str!("gen/features/Pipetting-v1_0.sila.xml");
    pub const STARLET: &str = include_str!("gen/features/Starlet-v1_0.sila.xml");
    pub const PLATE_READER: &str = include_str!("gen/features/PlateReader-v1_0.sila.xml");
    pub const TIP_HANDLING: &str = include_str!("gen/features/TipHandling-v1_0.sila.xml");
    pub const PLATE_HOTEL: &str = include_str!("gen/features/PlateHotel-v1_0.sila.xml");
}
