// time more or less sets how space interacts each tick

/*
TODO:

    - create time (game rules)

*/


use crate::reality::space::{Region, TwoDimensionalCoordinate, Direction}; // in this world time cant exist without space but space can exist without time
use crate::reality::body_mind::Action;

use rustc_hash::FxHashMap as HashMap;


/*
Plan:

    Npc/object action proirity is based on sorted coordinates, the closer you are to 0,0 the sooner your action is applied to the world. 


*/
pub fn tick(mut region: Region) -> Region {
    todo!("time not implemented yet!");

    return region
}

fn physically_possible (region: &Region, from: &TwoDimensionalCoordinate, in_direction: Direction, act: Action ) -> bool {
    
    let region_bounds = region.settings.get_bounds();

    let to = from.pretend_shift(in_direction);

    // 1. check the destination is within region bounds
    if (to.x > region_bounds.x || to.y > region_bounds.y) {
        return false; // out of bounds, move not possible
    }

    let operate_on = region.get_pos_ro(to);

    // this is going to be ugly.
    match act {
        _ => todo!(),
    }

    todo!("havent implemented physics!")

}   
