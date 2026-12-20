// BEHOLD REALITY ITSELF

mod mental;
mod spacetime;
mod body_mind;

use crate::reality::spacetime::space::Region;

use crate::reality::spacetime::space::TwoDimensionalCoordinate;

// const's

pub const AREA_COUNT: usize = 4; // maximum allowed Destination (Region id)

// ---------------------------------------------------------------

pub struct World {

    areas: Vec<Region>,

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

            areas: Vec::new(),

        };


        for i in 0..AREA_COUNT {
            world_artifact.areas.push(
                Region::new(
                    TwoDimensionalCoordinate::new((10 + i) as isize, (10 + i) as isize),
                    50,
                )
            );
        }

        return world_artifact

    }

}