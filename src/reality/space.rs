// things that have to do with placement in space

pub(crate) mod matter;
pub(crate) mod items;

use rustc_hash::FxHashMap as HashMap;
use std::hash::{Hash, Hasher};

use crate::reality::{MAX_COORDINATE_ALLOWED, MAX_AREA_IN_REGION};
use crate::reality::body_mind::Npc;
use crate::reality::space::matter::Object;

pub(crate) type AllNodes = HashMap<TwoDimensionalCoordinate, NpcOrObject>;

pub(crate) type Destination = usize; // should hold the Region id; max valid value is crate::reality::REGION_COUNT - 1

pub(crate) struct NpcInPortal{dest: Destination, npc: Npc} // for portals later
pub(crate) type NpcPortalWait = Vec<NpcInPortal>;
pub(crate) type MultipleNpcs = Vec<Npc>;

#[derive(Clone)]
#[derive(Debug)] // for tests output
#[derive(PartialEq, Eq)] // for hashtable
pub(crate) struct TwoDimensionalCoordinate {
    pub(crate) x: usize,
    pub(crate) y: usize
}

impl TwoDimensionalCoordinate {

    //coord bumpers
    pub(crate) fn pretend_shift(&self, dir: &Direction) -> TwoDimensionalCoordinate {

        let mut self_clone = self.clone();
        self_clone.shift(dir);
        self_clone

    }

    pub(crate) fn shift(&mut self, dir: &Direction) {

        match dir {
            Direction::PosX => self.x += 1,
            Direction::PosY => self.y += 1,
            Direction::NegX => self.x = self.x.saturating_sub(1),
            Direction::NegY => self.y = self.y.saturating_sub(1),
            Direction::Still => {},
        }

    }

    // OOB check
    pub(crate) fn in_bounds(&self, bounds: &TwoDimensionalCoordinate) -> bool {
        self.x < bounds.x && self.y < bounds.y
    }

    pub(crate) fn pack_into_one_number(&self) -> usize {
        ((self.x << 16) | self.y)
    }
}

// packed coordinate hashing, one hash only
impl Hash for TwoDimensionalCoordinate {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // Pack x into the high bits, y into the low bits and then hash it
        self.pack_into_one_number().hash(state);
    }
}

#[derive(Clone)]
pub(crate) enum Direction {

    PosX,
    PosY,
    NegY,
    NegX,
    Still

}

pub(crate) enum NpcOrObject {
    Object(Box<Object>),
    Npc(Box<Npc>),

}

pub(crate) struct Region {

    // loop over these every tick >=
    all_nodes: AllNodes,

    //limits / generation trends (WIP)
    pub(crate) settings: RegionSettings,

    // Thread input/output system
    npcs_output_portal: NpcPortalWait,
    npcs_input_next: MultipleNpcs,
    
}

impl Region {

    // creates a fresh, empty Region
    pub(crate) fn new(settings: RegionSettings) -> Region {

        let bounds = settings.get_bounds(); 
        let region_area = bounds.x * bounds.y;

        

        Region {

            all_nodes: AllNodes::with_capacity_and_hasher(region_area, Default::default()),
            settings: settings.clone(),
            npcs_output_portal: NpcPortalWait::with_capacity(region_area), 
            npcs_input_next: MultipleNpcs::with_capacity(region_area / 2),
        }
    }

    //getters 

    pub(crate) fn get_all_nodes_ro(&self) -> &AllNodes {
        &self.all_nodes
    }
    // lets you read a space in all_nodes
    pub(crate) fn get_pos_ro(&self, coords: &TwoDimensionalCoordinate) -> Option<&NpcOrObject> {
        self.all_nodes.get(coords)
    }

    // lets you read/write a space in all_nodes
    pub(crate) fn get_pos_rw(&mut self, coords: &TwoDimensionalCoordinate) -> Option<&mut NpcOrObject> {
        self.all_nodes.get_mut(coords)
    }

    pub(crate) fn steal_node(&mut self, coords: &TwoDimensionalCoordinate) -> Option<NpcOrObject> {
        self.all_nodes.remove(coords)
    }
    // moves a node, use time::basic_rules::physically_possible() before calling this or risk breakage.
    pub(crate) fn move_node_unsafe(&mut self, from: &TwoDimensionalCoordinate, to: &TwoDimensionalCoordinate) -> bool // should never return false unless your a retard
    {

        // take the node out of the source slot
        let node = match self.all_nodes.remove(from) {
            Some(node) => node,
            None => return false, // nothing there to move
        };

        // place the node in the destination slot
        self.all_nodes.insert(to.clone(), node);
        true
    }

    //if werks return true
    pub(crate) fn set_node(&mut self, location: &TwoDimensionalCoordinate, node: NpcOrObject) -> bool {
        
        // ensure placement on None otherwise dont place and return false.
        match self.get_pos_ro(location) {
            None => {

                // 1. check the destination is within region bounds
                if (! location.in_bounds(self.settings.get_bounds())) {
                    return false; // out of bounds, move not possible
                }

                self.all_nodes.insert(location.clone(), node);
                true
            },
            _ => false
        }
    }

    // will check for Npcs in npcs_input_next and incarnate them into self.all_nodes
    pub(crate) fn check_portal_input(&mut self){
        todo!("haven't implemented portal input system!");
    }

    // scans for dead Objects/entitys and deletes them
    pub(crate) fn delete_dead(&mut self){
        todo!("nothing can die yet!");
    }

}

#[derive(Clone)]
pub(crate) struct RegionSettings {

    bounds: TwoDimensionalCoordinate, // cant get past these coords
    npc_count: usize,
    object_count: usize,

}

//getters
impl RegionSettings {

    pub(crate) fn new(bounds: TwoDimensionalCoordinate) -> RegionSettings {

        if ( bounds.x > MAX_COORDINATE_ALLOWED || bounds.y > MAX_COORDINATE_ALLOWED){
            panic!("Region is to big in order for hashing to work fast.");
        }

        RegionSettings {
            bounds,
            npc_count: 0,
            object_count: 0,
        }
    }

    pub(crate) fn get_bounds(&self) -> &TwoDimensionalCoordinate {
        &self.bounds
    }

    pub(crate) fn add_object_count(&mut self, count: usize) {
        self.object_count += count;
    }

    pub(crate) fn get_object_count(&self) -> &usize {
        &self.object_count
    }

    pub(crate) fn add_npc_count(&mut self, count: usize) {
        self.npc_count += count;
    }

    pub(crate) fn get_npc_count(&self) -> &usize {
        &self.npc_count
    }

}