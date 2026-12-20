// things that have to do with placement in space

use crate::reality::body_mind::{MultipleNpcs, NpcInPortal, Npc};

pub use crate::reality::AREA_COUNT;
use crate::reality::spacetime::matter::Object;

use std::collections::HashMap;

pub type DimensionalPlane = HashMap<TwoDimensionalCoordinate, Object>;
pub type Destination = usize; // should hold the Region id; max valid value is crate::reality::AREA_COUNT - 1

pub type NpcPortalWait = Vec<NpcInPortal>;

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct TwoDimensionalCoordinate {
    x: isize,
    y: isize
}

pub enum Direction {

    PosX,
    PosY,
    NegY,
    NegX,
    Still

}

pub struct Region {

    plane: DimensionalPlane, // holds Object at TwoDimensionalCoordinate
    plane_dynamic: DimensionalPlane, // holds things like moving spikes. they need to get looped over but not the same as NPCs
    region_limit: TwoDimensionalCoordinate,
    
    max_npcs: usize,
    npcs: MultipleNpcs,
    npcs_output_portal: NpcPortalWait, // I hope to implement multithreading then these will come in handy.
    npcs_input_next: MultipleNpcs,
    
}

impl Region {

    pub fn check_new_npcs(&mut self){
        todo!("cant add npcs yet!");
    }

    pub fn delete_dead(&mut self){
        todo!("nothing can die yet!");
    }

}