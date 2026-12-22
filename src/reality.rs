// BEHOLD REALITY ITSELF

pub mod mental;
pub mod space;
pub mod time;
pub mod body_mind;

use crate::reality::space::{Region, RegionSettings, TwoDimensionalCoordinate};

// const's

pub const AREA_COUNT: usize = 32; // maximum allowed Destination (Region id)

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

            areas: Vec::with_capacity(AREA_COUNT),

        };


        for i in 0..AREA_COUNT {
            world_artifact.areas.push(
                Region::new(RegionSettings {
                    max_active_entitys: 2000,
                    bounds: TwoDimensionalCoordinate { x: 1000, y: 1000 },
                })
            );
        }

        return world_artifact

    }

}