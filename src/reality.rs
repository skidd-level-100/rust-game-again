// BEHOLD REALITY ITSELF

mod mental;
mod spacetime;
mod body_mind;

use crate::reality::spacetime::space::Region;

// const's

pub const AREA_COUNT: usize = 10; // maximum allowed Destination (Region id)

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