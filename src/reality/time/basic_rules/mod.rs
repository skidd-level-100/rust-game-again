mod large_questions;
mod small_questions;

use crate::reality::space::{Region, TwoDimensionalCoordinate}; // in this world time cant exist without space but space can exist without time
use crate::reality::space::items::ItemType;
use crate::reality::body_mind::Action;

use large_questions::{
    can_move,
    can_container,
    can_use_item,
};

// is this action at this coordinate possible?
pub fn physically_possible (region: &Region, to: &TwoDimensionalCoordinate, act: Action ) -> bool {
    
    // check the destination is within region bounds.
    if (! to.in_bounds(region.settings.get_bounds())) {
        return false; // out of bounds, move not possible
    }

    let check_space = region.get_pos_ro(to);

    match act {

        Action::Move => can_move(check_space),
        Action::UseItem(item_type) => can_use_item(check_space, &item_type),
        Action::Drop(_) => can_container(check_space),
    }

}