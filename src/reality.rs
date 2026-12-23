// BEHOLD REALITY ITSELF

pub mod mental;
pub mod space;
pub mod time;
pub mod body_mind;

use crate::reality::space::{Region, RegionSettings, TwoDimensionalCoordinate};

// const's

pub const REGION_COUNT: usize = 32; // maximum allowed Destination (Region id)

pub const MAX_COORDINATE_ALLOWED: usize = 65536; // max coord allowed for Region axi (because hashing) and make sure it stays a power of 2.

// ---------------------------------------------------------------

pub struct World {

    pub areas: Vec<Region>,

}


impl World {

    pub fn check_portal_output(&mut self){
        todo!("haven't implemented portal output system!");
    }

}

impl World {

    pub fn new() -> World {

        let mut world_artifact = World {

            areas: Vec::with_capacity(REGION_COUNT),

        };


        let max_active_entitys = 2000;

        for i in 0..REGION_COUNT {
            world_artifact.areas.push(
                Region::new(
                    RegionSettings::new(TwoDimensionalCoordinate{x:1000,y:1000}, max_active_entitys)
                )
            );
        }

        return world_artifact

    }

}