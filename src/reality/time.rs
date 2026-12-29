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
    // collect the coordinates of every node
    let all_nodes_ro = region.get_all_nodes_ro();
    let mut tick_coords: Vec<TwoDimensionalCoordinate> = all_nodes_ro.keys().cloned().collect(); // snapshot all current object coords

    // sort: x matters more, y breaks ties
    tick_coords.sort_unstable_by_key(|c| c.pack_into_one_number()); 

    // main tick loop
    for node_cord in tick_coords {

        match region.get_pos_rw(&node_cord) {
            Some(NpcOrObject::Npc(npc)) => {
                todo!("tick Npcs")
            }
            Some(NpcOrObject::Object(obj)) => {
                todo!("tick Objects")
            }
            None => panic!("Bullshit happened! indexed a None for tick loop.")
        }

    }

    region
}
