// things that have to do with placement in space

use crate::reality::body_mind::{MultipleNpcs, NpcInPortal, Npc};

pub use crate::reality::AREA_COUNT;
use crate::reality::spacetime::matter::Object;


pub type MultipleObjects = Vec<Object>;
pub type TwoDimensionalLookupTable = Vec<Vec<EntityId>>; // used for physics checking / pathfinding mesh
pub type TickingObjects = Vec<EntityId>; // dont want to loop over every still Object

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
}

pub enum Direction {

    PosX,
    PosY,
    NegY,
    NegX,
    Still

}

// not a huge fan of this, but beats using lifetimes and &'s imo
#[derive(PartialEq)]
pub enum EntityOrObject {

    Blank,
    Object,
    Npc,

}

pub struct EntityId {

    pub index: usize,
    pub r#type: EntityOrObject,

}

pub struct Region {

    // collusion/interaction lookup table
    plane: TwoDimensionalLookupTable,
    
    //bricks, doors anything that does not move and therefore does not need to be looped over
    objects: MultipleObjects,
    // objects that need to be updated on the next tick. (container that are crafting/moving spikes)
    fun_objects: TickingObjects,
    //Npcs
    npcs: MultipleNpcs,

    bounds: TwoDimensionalCoordinate,

    npcs_output_portal: NpcPortalWait, // I hope to implement multithreading then these will come in handy.
    npcs_input_next: MultipleNpcs,
    
}

impl Region {

    // creates a fresh, empty Region
    pub fn new(bounds: TwoDimensionalCoordinate, max_npcs: usize, max_objects: usize) -> Region {
        // rows = outer count, cols = inner count
        let rows = bounds.x;   // number of outer rows
        let cols = bounds.y;   // number of inner columns per row

        // build the lookup plane: rows × cols, every cell blank
        let mut plane = TwoDimensionalLookupTable::with_capacity(rows);
        plane.resize_with(rows, || {
            let mut row = Vec::with_capacity(cols);
            row.resize_with(cols,
                || EntityId { index: 0, r#type: EntityOrObject::Blank } // fn() -> EntityId { EntityId { index: 0, r#type: EntityOrObject::Blank }
            );
            row
        });

        let region_artifact = Region {
            plane,
            objects: MultipleObjects::with_capacity(max_objects),
            fun_objects: TickingObjects::with_capacity(max_objects),
            bounds,
            npcs: MultipleNpcs::with_capacity(max_npcs),
            npcs_output_portal: NpcPortalWait::new(),
            npcs_input_next: MultipleNpcs::new(),
        };

        return region_artifact;
    }

    pub fn check_new_npcs(&mut self){
        todo!("cant add npcs yet!");
    }

    pub fn delete_dead(&mut self){
        todo!("nothing can die yet!");
    }

}

impl Region  // getters
{

    pub fn lookup_table_get (&self, location: TwoDimensionalCoordinate) -> &EntityId {

        return &self.plane[location.x][location.y];

    }

    pub fn get_bounds(&self) -> &TwoDimensionalCoordinate {
        return &self.bounds
    }

}