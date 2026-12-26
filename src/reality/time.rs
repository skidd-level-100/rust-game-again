// time more or less sets how space interacts each tick

/*
TODO:

    - create time (game rules)

*/
pub mod basic_rules;
pub mod space_mutation;

use basic_rules::{physically_possible};
use space_mutation::{apply_placement_from_inv};
use crate::reality::space::{Region, TwoDimensionalCoordinate, Direction, NpcOrObject};
use crate::reality::body_mind::Action;
use crate::reality::space::matter::ObjectType;
use crate::reality::space::items::{Item, ItemType};

use rustc_hash::FxHashMap as HashMap;


/*
Plan:

    Npc/object action proirity is based on sorted coordinates, the closer you are to 0,0 the sooner your action is applied to the world. 


*/
pub fn tick(mut region: Region) -> Region {
    todo!("time not implemented yet!");

    return region
}
