/*

this file is for testing the behavior of physically_possible()

I dont pay as much attention to test code beacause its not runtime code so as long as it tests all the things i dont care. 

*/


use crate::reality::{MAX_COORDINATE_ALLOWED};
use crate::reality::time::basic_rules::{physically_possible, RegionMutation};

use crate::reality::space::matter::{Object, ObjectType};
use crate::reality::space::items::{ItemType, Inventory};
use crate::reality::space::{NpcOrObject};

use crate::reality::body_mind::Npc;
use crate::reality::body_mind::Action;

use crate::tests::constructors_for_tests::{get_test_set, GOOFY_LOCATIONS, GoofyThings};


#[test]
fn move_test() {

    let (mut test_world, obj_cord_pairs) = get_test_set();
    let selected_region = &mut test_world.areas[0];

    // loop every entry and check the move rule for each object type
    for (obj_type, coords) in obj_cord_pairs.iter() {

        let can_move = physically_possible(
            &selected_region,
            coords,
            Action::Move
        );

        match obj_type {
            ObjectType::Brick | ObjectType::Body => {
                assert_eq!(can_move, RegionMutation::Impossible, "shouldnt be able to move inside a solid {obj_type:?}");
            },
            ObjectType::Spike | ObjectType::MovingSpike | ObjectType::BlackHole | ObjectType::Container(_) | ObjectType::Portal(_) => {
                assert_eq!(can_move, RegionMutation::Interact, "interacting via moving into {obj_type:?} should be possible");
            },
            ObjectType::Gate => {
                assert_eq!(can_move, RegionMutation::Move, "moving into a {obj_type:?} should be possible (though you never actaully move into it, you just interact with it.)");
            }
        }
    }

    // Goofy things testing
    for (goofy_thing, coords) in GOOFY_LOCATIONS.iter() {
        let can_move = physically_possible(
            &selected_region,
            coords,
            Action::Move
        );

        /*

        I would use "_ =>" but if I add another goofy thing I would silently not check the new goofy thing.

        */

        match goofy_thing {
            GoofyThings::Npc | GoofyThings::OutOfBounds => assert_eq!(can_move, RegionMutation::Impossible, "you should not be able to move into {goofy_thing:?}"), 
            GoofyThings::EmptySpace => assert_eq!(can_move, RegionMutation::Move, "you should be able to move into an empty space")
        }
    }
}

#[test]
fn drop_test() {

    let (mut test_world, obj_cord_pairs) = get_test_set();
    let selected_region = &mut test_world.areas[0];

    // loop every entry and check the drop rule for each object type
    for (obj_type, coords) in obj_cord_pairs.iter() {

        let useless_inv = Inventory::new();
        let can_drop = physically_possible(
            &selected_region,
            coords,
            Action::Drop(useless_inv)
        );

        match obj_type {
            ObjectType::Container(_) | ObjectType::BlackHole => {
                assert_eq!(can_drop, RegionMutation::Drop, "you should be able to drop into a {obj_type:?}");
            },
            _ => {
                assert_eq!(can_drop, RegionMutation::Impossible, "you shoudnt be able to drop items into a {obj_type:?}");
            }
        }
    }


    // Goofy things testing
    for (goofy_thing, goofy_coords) in GOOFY_LOCATIONS.iter() {
        let empty_inv = Inventory::new();
        let can_drop = physically_possible(
            &selected_region,
            goofy_coords,
            Action::Drop(empty_inv)
        );

        /*

        I would use "_ =>" but if I add another goofy thing I would silently not check the new goofy thing.

        */

        match goofy_thing {
            GoofyThings::Npc | GoofyThings::OutOfBounds => assert_eq!(can_drop, RegionMutation::Impossible, "you should not be able to drop into {goofy_thing:?}"), 
            GoofyThings::EmptySpace => assert_eq!(can_drop, RegionMutation::Drop, "you should be able to drop into an empty space")
        }
    }

}

#[test]
fn use_sword_test() {

    let (mut test_world, obj_cord_pairs) = get_test_set();
    let selected_region = &mut test_world.areas[0];

    // loop every entry: sword on object should be possible for whackable types only
    for (obj_type, coords) in obj_cord_pairs.iter() {

        let can_whack = physically_possible(
            &selected_region,
            coords,
            Action::UseItem(ItemType::Sword)
        );

        match obj_type {
            ObjectType::Brick | ObjectType::Gate | ObjectType::Spike | ObjectType::Body | ObjectType::MovingSpike => {
                assert_eq!(can_whack, RegionMutation::Whack, "you should be able to whack a {obj_type:?} with a sword");
            },
            ObjectType::Container(_) | ObjectType::Portal(_) | ObjectType::BlackHole=> {
                assert_eq!(can_whack, RegionMutation::Impossible, "you should not be able to whack a {obj_type:?} with a sword");
            }
        }
    }


    // Goofy things testing
    for (goofy_thing, coords) in GOOFY_LOCATIONS.iter() {
        let can_whack = physically_possible(
            &selected_region,
            coords,
            Action::UseItem(ItemType::Sword)
        );

        /*

        I would use "_ =>" but if I add another goofy thing I would silently not check the new goofy thing.

        */

        match goofy_thing {
            GoofyThings::OutOfBounds | GoofyThings::EmptySpace => assert_eq!(can_whack, RegionMutation::Impossible, "you should not be able to whack {goofy_thing:?} with sword!"),
            GoofyThings::Npc => assert_eq!(can_whack, RegionMutation::Whack, "You should be able to hit an Npc with a Sword")
        }
    }
}

#[test]
fn use_node_test() {

    let (mut test_world, obj_cord_pairs) = get_test_set();
    let mut selected_region = &mut test_world.areas[0];

    let placeable_items = [ItemType::Gate, ItemType::Spike, ItemType::Brick]; // fragile testing but im lazy so like =p

    for item_type in placeable_items.iter() {
        for (obj_type, coords) in obj_cord_pairs.iter() {

            let can_place = physically_possible(
                &selected_region,
                coords,
                Action::UseItem(*item_type)
            );

            //honestly this is basically duplicate code but whatever
            let matches = match selected_region.get_pos_ro(coords) {
                None => panic!("during node test there was an unexpected None space"),
                Some(NpcOrObject::Npc(_)) => panic!("during node test there was an unexpected npc in space"),
                Some(NpcOrObject::Object(obj)) => {
                    match obj.get_object_itemtype() {
                        None => {
                        if (obj.r#type == ObjectType::BlackHole) {
                            RegionMutation::Place
                        } else {
                            RegionMutation::Impossible
                        }
                    }
                        Some(obj_type) => {
                            if (item_type == obj_type) {
                                RegionMutation::Place
                            } else {
                                RegionMutation::Impossible
                            }
                        }
                    }
                }
            };

            assert_eq!(can_place, matches, "place {item_type:?} at a {obj_type:?} node should be {matches:?}");

        }

        // Goofy things testing
        for (goofy_thing, coords) in GOOFY_LOCATIONS.iter() {
            let can_place = physically_possible(
                &selected_region,
                coords,
                Action::UseItem(*item_type)
            );

            /*

            I would use "_ =>" but if I add another goofy thing I would silently not check the new goofy thing.

            */

            match goofy_thing {
                GoofyThings::Npc | GoofyThings::OutOfBounds => assert_eq!(can_place, RegionMutation::Impossible, "you should not be able to place {item_type:?} into {goofy_thing:?}"), 
                GoofyThings::EmptySpace => assert_eq!(can_place, RegionMutation::Place, "you should be able to place {item_type:?} into empty space")
            }
        }
    }
}