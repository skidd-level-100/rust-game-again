// things that have to do with placement in space

pub mod matter;
pub mod items;

use rustc_hash::FxHashMap as HashMap;
use std::hash::{Hash, Hasher};

use crate::reality::{MAX_COORDINATE_ALLOWED, MAX_AREA_IN_REGION};
use crate::reality::body_mind::Npc;
use crate::reality::space::matter::Object;
use crate::reality::time::basic_rules::physically_possible;

pub type AllNodes = HashMap<TwoDimensionalCoordinate, NpcOrObject>;

pub type Destination = usize; // should hold the Region id; max valid value is crate::reality::AREA_COUNT - 1

pub struct NpcInPortal{dest: Destination, npc: Npc} // for portals later
pub type NpcPortalWait = Vec<NpcInPortal>;
pub type MultipleNpcs = Vec<Npc>;

#[derive(Clone)]
#[derive(PartialEq, Eq)] // for hashtable
pub struct TwoDimensionalCoordinate {
    pub x: usize,
    pub y: usize
}

impl TwoDimensionalCoordinate {
    pub fn pretend_shift(&self, dir: Direction) -> TwoDimensionalCoordinate {

        let mut shifted_coord = self.clone();

        match dir {
            Direction::PosX => shifted_coord.x += 1,
            Direction::PosY => shifted_coord.y += 1,
            Direction::NegX => shifted_coord.x = shifted_coord.x.saturating_sub(1),
            Direction::NegY => shifted_coord.y = shifted_coord.y.saturating_sub(1),
            Direction::Still => {},
        }

        return shifted_coord

    }

    pub fn shift(&mut self, dir: Direction) {

        match dir {
            Direction::PosX => self.x += 1,
            Direction::PosY => self.y += 1,
            Direction::NegX => self.x = self.x.saturating_sub(1),
            Direction::NegY => self.y = self.y.saturating_sub(1),
            Direction::Still => {},
        }

    }

}

// according to my LLM default rust hash iterates over every value and calls a hash on it, this clever workaround combines the numbers and then only hashes one.
impl Hash for TwoDimensionalCoordinate {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // Pack x into the high bits, y into the low bits
        let combined = (self.x << 16) | self.y; //TODO actaully learn WTF is going on here, currently the LLM is doing *most* of the heavy lifting.
        combined.hash(state);
    }
}

pub enum Direction {

    PosX,
    PosY,
    NegY,
    NegX,
    Still

}

pub enum NpcOrObject {

    Object(Object),
    Npc(Npc),

}

pub struct Region {

    // loop over these every tick >=
    all_nodes: AllNodes,

    //limits / generation trends (WIP)
    pub settings: RegionSettings,

    // Thread input/output system
    npcs_output_portal: NpcPortalWait,
    npcs_input_next: MultipleNpcs,
    
}

impl Region {

    // creates a fresh, empty Region
    pub fn new(settings: RegionSettings) -> Region {

        let bounds = settings.get_bounds(); 
        let region_area = bounds.x * bounds.y;

        let region_artifact = Region {

            all_nodes: AllNodes::with_capacity_and_hasher(region_area, Default::default()),
            settings: settings.clone(),
            npcs_output_portal: NpcPortalWait::with_capacity(region_area), 
            npcs_input_next: MultipleNpcs::with_capacity(region_area / 2),
        };

        return region_artifact
    }

    // lets you read a space in all_nodes
    pub fn get_pos_ro(&self, coords: &TwoDimensionalCoordinate) -> Option<&NpcOrObject> {
        return self.all_nodes.get(&coords);
    }

    // lets you read/write a space in all_nodes
    pub fn get_pos_rw(&mut self, coords: &TwoDimensionalCoordinate) -> Option<&mut NpcOrObject> {
        return self.all_nodes.get_mut(&coords);
    }

    //if werks return true
    pub fn set_node(&mut self, location: &TwoDimensionalCoordinate, node: NpcOrObject) -> bool {
        
        // technically yhe code in apply_placement already checks that its in a None but it seemed dumb to leave a pub function that can break stuff.
        // ensure placement on None otherwise dont place and return false.
        match self.get_pos_ro(location) {
            None => {

                let region_bounds = self.settings.get_bounds();

                // 1. check the destination is within region bounds
                if (location.x >= region_bounds.x || location.y >= region_bounds.y) {
                    return false; // out of bounds, move not possible
                }

                self.all_nodes.insert(location.clone(), node);
                return true
            },
            _ => return false
        };
    }

    // will check for Npcs in npcs_input_next and incarnate them into self.all_nodes
    pub fn check_portal_input(&mut self){
        todo!("haven't implemented portal input system!");
    }

    // scans for dead Objects/entitys and deletes them
    pub fn delete_dead(&mut self){
        todo!("nothing can die yet!");
    }

}

#[derive(Clone)]
pub struct RegionSettings {

    bounds: TwoDimensionalCoordinate, // cant get past these coords
    npc_count: usize,
    object_count: usize,

}

//getters
impl RegionSettings {

    pub fn new(bounds: TwoDimensionalCoordinate) -> RegionSettings {

        if ( bounds.x > MAX_COORDINATE_ALLOWED || bounds.y > MAX_COORDINATE_ALLOWED){
            panic!("Region is WAY to big in order for hashing to work fast max area is {}, but you may increase this.", MAX_COORDINATE_ALLOWED);
        }

        return RegionSettings {
            bounds: bounds,
            npc_count: 0,
            object_count: 0,
        }
    }

    pub fn get_bounds(&self) -> &TwoDimensionalCoordinate {
        return &self.bounds
    }

    pub fn add_object_count(&mut self, count: usize) {
        self.object_count += count;
    }

    pub fn get_object_count(&self) -> &usize {
        return &self.object_count;
    }

    pub fn add_npc_count(&mut self, count: usize) {
        self.npc_count += count;
    }

    pub fn get_npc_count(&self) -> &usize {
        return &self.npc_count;
    }

}