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

pub fn tick(region: &mut Region) {
    // collect the coordinates of every node
    let all_nodes_ro = region.get_all_nodes_ro();
    let mut tick_coords: Vec<TwoDimensionalCoordinate> = all_nodes_ro.keys().cloned().collect(); // snapshot all current object coords

    // sort: x matters more, y breaks ties
    tick_coords.sort_unstable_by_key(|c| c.pack_into_one_number()); 

    // main tick loop
    for node_coord in tick_coords {

        match region.get_pos_rw(&node_coord) {
            Some(NpcOrObject::Npc(npc)) => {
                todo!("tick Npcs")
            }
            Some(NpcOrObject::Object(obj)) => {
                if (obj.skip_tick) {continue};

                match obj.r#type {
                    ObjectType::MovingSpike => {
                        let wants_move_to = node_coord.pretend_shift(&obj.facing);  // clone location and shift it in direction
                        move_node_safe(region, &node_coord, &wants_move_to);
                    },
                    _ => todo!("tick Objects")
                }

            }
            None => panic!("Bullshit happened! indexed a None for tick loop.")
        }

    }

}

pub fn move_node_safe(region: &mut Region, from: &TwoDimensionalCoordinate, to: &TwoDimensionalCoordinate ){

    let can = physically_possible 
    (
        &region, //read from this space
        &to,
        Action::Move
    );

    if (!can) {return};

    region.move_node_unsafe(from, to);
}