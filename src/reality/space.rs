// things that have to do with placement in space

pub mod matter;
pub mod items;

use rustc_hash::FxHashMap as HashMap;
use std::hash::{Hash, Hasher};

use crate::reality::MAX_COORDINATE_ALLOWED;
use crate::reality::body_mind::Npc;
use crate::reality::space::matter::Object;

pub type StillObjects = HashMap<TwoDimensionalCoordinate, Object>;
pub type ActiveEntitys = HashMap<TwoDimensionalCoordinate, NpcOrObject>;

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

    // loop over these every tick
    active_entitys: ActiveEntitys,
    //only activated by active entities
    still_objects: StillObjects,

    //limits / generation trends (WIP)
    settings: RegionSettings,

    // Thread input/output system
    npcs_output_portal: NpcPortalWait,
    npcs_input_next: MultipleNpcs,
    
}

impl Region {

    // creates a fresh, empty Region
    pub fn new(settings: RegionSettings) -> Region {

        let region_artifact = Region {

            active_entitys: ActiveEntitys::with_capacity_and_hasher(settings.max_active_entitys, Default::default()),
            still_objects: StillObjects::default(),
            settings: settings.clone(),
            npcs_output_portal: NpcPortalWait::with_capacity(settings.max_active_entitys), 
            npcs_input_next: MultipleNpcs::with_capacity(settings.max_active_entitys / 2),
        };

        return region_artifact
    }

    // will check for Npcs in npcs_input_next and incarnate them into self.active_entitys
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

    pub max_active_entitys: usize, // once reached portal input is blocked
    bounds: TwoDimensionalCoordinate, // cant get past these coords

}

//getters
impl RegionSettings {

    pub fn new(bounds: TwoDimensionalCoordinate, max_active_entitys: usize) -> RegionSettings {

        if ( bounds.x > MAX_COORDINATE_ALLOWED || bounds.y > MAX_COORDINATE_ALLOWED){
            panic!("Region is WAY to big in order for hashing to work fast max area is {}, but you may increase this.", MAX_COORDINATE_ALLOWED);
        }

        return RegionSettings {
            max_active_entitys: max_active_entitys,
            bounds: bounds,
        }
    }

    pub fn get_bounds(&self) -> &TwoDimensionalCoordinate {
        return &self.bounds
    }

}