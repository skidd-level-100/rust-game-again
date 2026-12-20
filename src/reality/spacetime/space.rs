// things that have to do with placement in space

use crate::reality::body_mind::{MultipleNpcs, NpcInPortal, Npc};

pub use crate::reality::AREA_COUNT;
use crate::reality::spacetime::matter::Object;

use std::collections::HashMap;

pub type DimensionalPlane = HashMap<TwoDimensionalCoordinate, Object>;
pub type DimensionalPlaneNpcs = HashMap<TwoDimensionalCoordinate, Npc>;
pub type Destination = usize; // should hold the Region id; max valid value is crate::reality::AREA_COUNT - 1

pub type NpcPortalWait = Vec<NpcInPortal>;

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct TwoDimensionalCoordinate {
    x: isize,
    y: isize
}

impl TwoDimensionalCoordinate {
    // constructs a coordinate at the given x,y position
    pub fn new(x: isize, y: isize) -> TwoDimensionalCoordinate {
        TwoDimensionalCoordinate { x, y }
    }
}

pub enum Direction {

    PosX,
    PosY,
    NegY,
    NegX,
    Still

}

pub struct Region {

    // so basically the plane holds stand still objects that dont need physics loops because the moving objects just check if they make contact with one of these, not the other whay around.
    plane: DimensionalPlane, 
    // holds things like moving spikes. they need to get looped over but not the same priority as NPCs
    plane_dynamic: DimensionalPlane,
    region_limit: TwoDimensionalCoordinate,
    
    max_npcs: usize,
    // holds Npcs they get the first action/physics loop.
    npcs: DimensionalPlaneNpcs,
    npcs_output_portal: NpcPortalWait, // I hope to implement multithreading then these will come in handy.
    npcs_input_next: MultipleNpcs,
    
}

impl Region {

    // creates a fresh, empty Region
    pub fn new(region_limit: TwoDimensionalCoordinate, max_npcs: usize) -> Region {
        Region {
            plane: HashMap::new(),
            plane_dynamic: HashMap::new(),
            region_limit: region_limit,
            max_npcs: max_npcs,
            npcs: HashMap::new(),
            npcs_output_portal: Vec::new(),
            npcs_input_next: Vec::new(),
        }
    }

    pub fn check_new_npcs(&mut self){
        todo!("cant add npcs yet!");
    }

    pub fn delete_dead(&mut self){
        todo!("nothing can die yet!");
    }

}