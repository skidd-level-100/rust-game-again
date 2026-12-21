// BEHOLD REALITY ITSELF

pub mod mental;
pub mod spacetime;
pub mod body_mind;

use crate::reality::spacetime::space::Region;

use crate::reality::spacetime::space::TwoDimensionalCoordinate;

// const's

pub const AREA_COUNT: usize = 4; // maximum allowed Destination (Region id)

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

        let max_entitys_per_region = 50;
        let max_objects_per_region = max_entitys_per_region * 1000;

        let mut world_artifact = World {

            areas: Vec::with_capacity(AREA_COUNT),

        };


        for i in 0..AREA_COUNT {
            world_artifact.areas.push(
                Region::new(
                    TwoDimensionalCoordinate::new(10 + i , 10 + i),
                    max_entitys_per_region,
                    max_objects_per_region,
                )
            );
        }

        return world_artifact

    }

}