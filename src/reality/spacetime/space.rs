// things that have to do with placement in space

use crate::reality::body_mind::{MultipleNpcs, NpcInPortal, Npc};

use crate::reality::spacetime::matter::MultipleObjects;

use std::collections::HashMap;

pub type DimensionalPlane = HashMap<TwoDimensionalCordinate, MultipleObjects>;
pub type Destination = usize; // should hold the Region id (placement in world vector)

pub type NpcPortalWait = Vec<NpcInPortal>;

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct TwoDimensionalCordinate {
    x: isize,
    y: isize
}

pub enum Direction {

    PlusX,
    PlusY,
    NegY,
    NegX,
    Still

}

pub struct Region {

    plane: DimensionalPlane, // holds MultipleObjects at TwoDimensionalCordinate 
    
    region_size: (usize, usize),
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