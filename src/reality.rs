// BEHOLD REALITY ITSELF

pub mod mental;
pub mod space;
pub mod time;
pub mod body_mind;

use crate::reality::space::{Region, RegionSettings, TwoDimensionalCoordinate};

// const's

pub const REGION_COUNT: usize = 32; // maximum allowed Destination (Region id)

pub const MAX_COORDINATE_ALLOWED: usize = 1024; // max coord allowed for Region axi (because hashing) and make sure it stays a power of 2 and below 65535.
pub const MAX_AREA_IN_REGION: usize = MAX_COORDINATE_ALLOWED * MAX_COORDINATE_ALLOWED;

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

        for i in 0..REGION_COUNT {
            world_artifact.areas.push(
                Region::new(
                    RegionSettings::new(TwoDimensionalCoordinate{x:MAX_COORDINATE_ALLOWED,y:MAX_COORDINATE_ALLOWED})
                )
            );
        }

        return world_artifact

    }

}