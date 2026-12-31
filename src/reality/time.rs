// time more or less sets how space interacts each tick

/*
TODO:

    - create time (game rules)

*/
pub mod basic_rules;
pub mod space_mutation;

use basic_rules::{physically_possible};
use space_mutation::{tick_moving_spike};
use crate::reality::space::{Region, TwoDimensionalCoordinate, Direction, NpcOrObject};
use crate::reality::body_mind::Action;
use crate::reality::space::matter::ObjectType;
use crate::reality::space::items::{Item, ItemType};

use rustc_hash::FxHashMap as HashMap;

pub fn tick(region: &mut Region) {
    let mut tick_coords: Vec<TwoDimensionalCoordinate> =
        region.get_all_nodes_ro().keys().cloned().collect();

    // README rule: closer to (0,0) Y is tie breaker
    tick_coords.sort_unstable_by_key(|c| c.pack_into_one_number()); 


    for node_coord in tick_coords {

        // take ownership: the node leaves the map, region's borrow ends
        let node = match region.steal_node(&node_coord) {
            Some(node) => node,
            None => panic!("Bullshit happened! indexed a None in tick loop.")
        };

        // ALL per-node logic lives in this separate function
        tick_one_node(region, node, &node_coord);
    }
}

pub fn tick_one_node(
    region: &mut Region,
    mut node: NpcOrObject,      // OWNED, so nothing here borrows region's slots
    coord: &TwoDimensionalCoordinate,
) {
    match node {

        NpcOrObject::Npc(npc) => {
            todo!("tick Npcs");
            region.set_node(coord, NpcOrObject::Npc(npc));
        }

        NpcOrObject::Object(mut obj) => {

            if (obj.skip_tick) {
                region.set_node(coord, NpcOrObject::Object(obj)); // put back, untouched costs 2 hashes (ew)
                return;
            }

            let place_here = match obj.r#type {
                ObjectType::MovingSpike => tick_moving_spike(region, &mut obj, coord),
                _ => todo!("tick Objects")
            };

            // put the mutated node back at its original slot
            region.set_node(&place_here, NpcOrObject::Object(obj));
        }
    }
}