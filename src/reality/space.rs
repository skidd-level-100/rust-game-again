// things that have to do with placement in space

pub mod matter;
pub mod items;

use std::collections::HashMap;

use crate::reality::body_mind::Npc;
use crate::reality::space::matter::Object;

pub type StillObjects = HashMap<TwoDimensionalCoordinate, Object>;
pub type ActiveEntitys = HashMap<TwoDimensionalCoordinate, NpcOrObject>;

pub type Destination = usize; // should hold the Region id; max valid value is crate::reality::AREA_COUNT - 1

pub struct NpcInPortal{dest: Destination, npc: Npc} // for portals later
pub type NpcPortalWait = Vec<NpcInPortal>;
pub type MultipleNpcs = Vec<Npc>;

#[derive(Clone)]
#[derive(Hash, PartialEq, Eq)] // for hashtable
pub struct TwoDimensionalCoordinate {
    pub x: usize,
    pub y: usize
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

            active_entitys: ActiveEntitys::with_capacity(settings.max_active_entitys),
            still_objects: StillObjects::new(),
            settings: settings.clone(),
            npcs_output_portal: NpcPortalWait::with_capacity(settings.max_active_entitys), 
            npcs_input_next: MultipleNpcs::with_capacity(settings.max_active_entitys / 2),
        };

        return region_artifact;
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
    pub bounds: TwoDimensionalCoordinate, // cant get past these coords

}