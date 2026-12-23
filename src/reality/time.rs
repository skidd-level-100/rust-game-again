// time more or less sets how space interacts each tick

/*
TODO:

    - create time (game rules)

*/
mod basic_rules;

use basic_rules::{can_move, can_use_item};
use crate::reality::space::{Region, TwoDimensionalCoordinate, Direction, NpcOrObject}; // in this world time cant exist without space but space can exist without time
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

fn physically_possible (region: &Region, to: &TwoDimensionalCoordinate, act: Action ) -> bool {
    
    let region_bounds = region.settings.get_bounds();

    // 1. check the destination is within region bounds
    if (to.x >= region_bounds.x || to.y >= region_bounds.y) {
        return false; // out of bounds, move not possible
    }

    let check_space = region.get_pos_ro(to);

    // this is going to be ugly.
    match act {

        Action::Move => can_move(check_space),
        Action::UseItem(item_type) => can_use_item(check_space, &item_type),
        _ => todo!("havent implemented physics!"),
    }

}