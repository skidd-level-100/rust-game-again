// things that have to do with placement in space

pub mod matter;
pub mod items;


use crate::reality::body_mind::{MultipleNpcs, NpcInPortal, Npc};

pub use crate::reality::{MAX_NPCS_PER_REGION, MAX_OBJECTS_PER_REGION, REGION_DIMENSIONS, TOTAL_SPACE_PER_REGION};
use crate::reality::space::matter::Object;

pub type MultipleObjects = Vec<Object>;
pub type TickingObjects = Vec<EntityId>; // keeps track of objects that need to tick often

pub type Destination = usize; // should hold the Region id; max valid value is crate::reality::AREA_COUNT - 1
pub type NpcPortalWait = Vec<NpcInPortal>;

pub struct TwoDimensionalCoordinate {
    pub x: usize,
    pub y: usize
}

impl TwoDimensionalCoordinate {
    // constructs a coordinate at the given x,y position
    pub fn new(x: usize, y: usize) -> TwoDimensionalCoordinate {
        TwoDimensionalCoordinate { x, y }
    }

    pub fn get_one_dimensional_coordinate(&self) -> usize {

        /*

        // dont know if I want enforcement logic here or elsewhere

        if self.x > REGION_DIMENSIONS - 1 {
            self.x = REGION_DIMENSIONS - 1
        }

        if self.y > REGION_DIMENSIONS - 1 {
            self.y = REGION_DIMENSIONS - 1
        }
        */
        self.x * REGION_DIMENSIONS + self.y // x is row y is collumn
    }
}

pub enum Direction {

    PosX,
    PosY,
    NegY,
    NegX,
    Still

}

// not a huge fan of this, but beats using lifetimes and a buncha references imo, ill just make a decent wrapper that uses this well(tm)
#[derive(Copy,Clone)]
#[derive(PartialEq)]
pub enum NpcOrObject {

    Blank,
    Object,
    Npc,

}

#[derive(Copy,Clone)]
pub struct EntityId {

    pub index: usize,
    pub r#type: NpcOrObject,

}
impl EntityId {
    pub fn new() -> EntityId {
        EntityId {
            index: 0, // where in the vector
            r#type: NpcOrObject::Blank, // which Vector? object or Npc
        }
    }
}

pub struct Region {

    // collision/interaction lookup table
    plane: [EntityId; TOTAL_SPACE_PER_REGION],
    
    //I might be able to avoid looping over the entire objects field. 
    fun_objects: TickingObjects,
    //Npcs
    npcs: MultipleNpcs,
    //all objects
    objects: MultipleObjects,

    // Thread input/output system
    npcs_output_portal: NpcPortalWait,
    npcs_input_next: MultipleNpcs,
    
}

impl Region {

    // creates a fresh, empty Region
    pub fn new() -> Region {

        let region_artifact = Region {
            plane: [EntityId::new(); TOTAL_SPACE_PER_REGION],
            objects: MultipleObjects::with_capacity(MAX_OBJECTS_PER_REGION),
            fun_objects: TickingObjects::with_capacity(MAX_OBJECTS_PER_REGION),
            npcs: MultipleNpcs::with_capacity(MAX_NPCS_PER_REGION),
            npcs_output_portal: NpcPortalWait::with_capacity(MAX_NPCS_PER_REGION), 
            npcs_input_next: MultipleNpcs::with_capacity(MAX_NPCS_PER_REGION/2),
        };

        return region_artifact;
    }

    // will check for Npcs in npcs_input_next and incarnate them into Self
    pub fn check_new_npcs(&mut self){
        todo!("can't add npcs yet!");
    }

    // scans for dead Objects/entitys and deletes them
    pub fn delete_dead(&mut self){
        todo!("nothing can die yet!");
    }

}

impl Region  // getters
{

    //unit testing
    pub fn get_entityid_at_2dim (&self, location: TwoDimensionalCoordinate) -> &EntityId {

        return &self.plane[location.get_one_dimensional_coordinate()];
        
    }
    //unit testing
    pub fn get_entityid_at_1dim (&self, cord: usize) -> &EntityId {

        return &self.plane[cord];
        
    }

}