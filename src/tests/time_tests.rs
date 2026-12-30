use crate::tests::constructors_for_tests::{get_test_set, GOOFY_LOCATIONS, GoofyThings};

use crate::reality::{MAX_COORDINATE_ALLOWED};
use crate::reality::time::tick;

use crate::reality::space::matter::{Object, ObjectType};
use crate::reality::space::items::{ItemType, Inventory, Item};
use crate::reality::space::{NpcOrObject, TwoDimensionalCoordinate, Region, RegionSettings, Direction};

use crate::reality::body_mind::Npc;
use crate::reality::body_mind::Action;

fn plop_and_tick_movingspike(facing_in: Direction) {

    let (mut test_world, obj_cord_pairs) = get_test_set();

    let new_moving_spike = NpcOrObject::Object(
        Box::new(
            Object::new_moving_spike(facing_in.clone())
        )
    );

    let starting_spot = TwoDimensionalCoordinate{x:69, y:420};
    let should_end_spot = starting_spot.pretend_shift(&facing_in);

    test_world.areas[1].set_node(&starting_spot, new_moving_spike);
    tick(&mut test_world.areas[1]);
    
    let should_be_movingspike = test_world.areas[1].get_pos_ro(&should_end_spot);

    match should_be_movingspike {
        Some(NpcOrObject::Object(obj)) => {

            assert_eq!(obj.r#type, ObjectType::MovingSpike, "Object was at location but was a {0:?} not a moving spike", obj.r#type)

        },
        _ => {panic!("was not object at expected location")}
    }
}

#[test]
fn moving_spike_tick_move_test() {
    // yea my tests are not optimized, deal with it.
    plop_and_tick_movingspike(Direction::PosX);
    plop_and_tick_movingspike(Direction::NegX);
    plop_and_tick_movingspike(Direction::PosY);
    plop_and_tick_movingspike(Direction::NegY);

}