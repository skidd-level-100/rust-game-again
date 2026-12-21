// BEHOLD REALITY ITSELF

pub mod mental;
pub mod spacetime;
pub mod body_mind;

use crate::reality::spacetime::space::Region;

use crate::reality::spacetime::space::TwoDimensionalCoordinate;

// const's

pub const AREA_COUNT: usize = 32; // maximum allowed Destination (Region id)
pub const MAX_NPCS_PER_REGION: usize = 2000;
pub const MAX_OBJECTS_PER_REGION: usize = 7000;
pub const REGION_DIMESIONS: usize = 100;
pub const TOTAL_SPACE_PER_REGION: usize = REGION_DIMESIONS * REGION_DIMESIONS;

// ---------------------------------------------------------------

pub struct World {

    pub areas: Vec<Region>,

}


impl World {

    pub fn check_portal_output(&mut self){
        todo!("haven't implemented portal output system!");
    }
    
    pub fn check_portal_input(&mut self){
        todo!("haven't implemented portal input system!");
    }

}

impl World {

    pub fn get_test_world() -> World {

        let mut world_artifact = World {

            areas: Vec::with_capacity(AREA_COUNT),

        };


        for i in 0..AREA_COUNT {
            world_artifact.areas.push(
                Region::new()
            );
        }

        return world_artifact

    }

}