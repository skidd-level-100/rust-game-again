/*

WARNING BIG UGLY TEST CODE AHEAD

I dont pay as much attention to test code beacause its not runtime code so as long as it tests all the things i dont care. 

though its ugly enough that later i might split it into multiple files.

*/


use crate::reality::{World, MAX_COORDINATE_ALLOWED};
use crate::reality::time::basic_rules::{physically_possible};

use crate::reality::space::matter::{Object, ObjectType};
use crate::reality::space::items::{ItemType, Inventory};
use crate::reality::space::{TwoDimensionalCoordinate, NpcOrObject, Direction};

use crate::reality::body_mind::Npc;
use crate::reality::body_mind::Action;

const NPC_LOCATION: TwoDimensionalCoordinate = TwoDimensionalCoordinate { x: 67 , y: 67 };
const CONTAINER_LOCATION: TwoDimensionalCoordinate = TwoDimensionalCoordinate { x: 420, y: 67 };
const OOB_LOCATION: TwoDimensionalCoordinate = TwoDimensionalCoordinate { x: MAX_COORDINATE_ALLOWED, y: MAX_COORDINATE_ALLOWED };
const EMPTY_LOCATION: TwoDimensionalCoordinate = TwoDimensionalCoordinate { x: 0 , y: 0 };

/*

USED TO LOOP THROUGH IN TESTING.

THINGS THAT CANT BE IN THE LOOP:

Object::Container -- Inventory::new() cant be const so this stays out
Npc -- not an object, technically I could work in NpcOrObject but the amount of code added is meh,
Nothing -- this is just a failed get on the hashmap lol

*/
const TEST_LOCATIONS: [(ObjectType, TwoDimensionalCoordinate); 6] = [
    (ObjectType::Brick,                        TwoDimensionalCoordinate { x: 69,  y: 420 }),
    (ObjectType::Gate,                         TwoDimensionalCoordinate { x: 10,  y: 420 }),
    (ObjectType::Spike,                        TwoDimensionalCoordinate { x: 420, y: 420 }),
    (ObjectType::Body,                         TwoDimensionalCoordinate { x: 69,  y: 69 }),
    // the container's inventory is built at runtime (Inventory::new() is not const),
    (ObjectType::Portal(12),                   TwoDimensionalCoordinate { x: 256, y: 67 }),
    (ObjectType::MovingSpike,                  TwoDimensionalCoordinate { x: 128, y: 67 }),
];

fn get_test_world() -> World {

    let mut test_world = World::new();
    let mut selected_area = &mut test_world.areas[0];

    // Inventory::new() isn't const (the [Item; 6] array init blocks it)
    // so the empty inventory can't go into the const table;
    // it gets injected at runtime instead
    let empty_inv = Inventory::new();

    // loop the table: build the node for each entry and set it at its coords
    for (obj_type, coords) in TEST_LOCATIONS.iter() {

        let node = match obj_type {
            ObjectType::Brick | ObjectType::Gate | ObjectType::Spike | ObjectType::Body => {
                let obj = Object::new_boring(*obj_type);
                NpcOrObject::Object(obj)
            },
            ObjectType::Portal(dest) => {
                let mut obj = Object::new_boring(ObjectType::Brick);
                obj.r#type = ObjectType::Portal(*dest);
                obj.invulnerable = true;
                NpcOrObject::Object(obj)
            },
            ObjectType::MovingSpike => {
                let obj = Object::new_moving_spike(Direction::PosX);
                NpcOrObject::Object(obj)
            },
            _ => {
                break
            },
        };

        selected_area.set_node(coords, node);
    }

    // Goofy things
    let npc_node = NpcOrObject::Npc(Npc::new());
    selected_area.set_node(&NPC_LOCATION, npc_node);

    let blank_inv = Inventory::new();
    let node = NpcOrObject::Object(Object::new_container(blank_inv));
    selected_area.set_node(&CONTAINER_LOCATION, node);

    return test_world
}


#[test]
fn move_test() {

    let mut test_world = get_test_world();
    let mut selected_area = &mut test_world.areas[0];

    // loop every entry and check the move rule for each object type
    for (obj_type, coords) in TEST_LOCATIONS.iter() {

        let can_do_it = physically_possible(
            &selected_area,
            coords,
            Action::Move
        );

        match obj_type {
            ObjectType::Brick | ObjectType::Body => {
                assert!(!can_do_it, "shouldnt be able to move inside a solid {obj_type:?}");
            },
            ObjectType::Gate | ObjectType::Spike | ObjectType::MovingSpike => {
                assert!(can_do_it, "moving into a {obj_type:?} should be possible (though you never actaully move into it, you just interact with it.)");
            },
            ObjectType::Container(_) => {
                break // handled below
            },
            ObjectType::Portal(_) => {
                assert!(can_do_it, "you should be able to move into a portal");
            },
        }
    }

    // Goofy things testing

    let can_container = physically_possible(
        &selected_area,
        &CONTAINER_LOCATION,
        Action::Move
    );

    assert!(can_container, "you should be able to move into a container, to pick it up.");


    // the npc cell: no object in the table so this one is separate
    let can_move_into_npc = physically_possible(
        &selected_area,
        &NPC_LOCATION,
        Action::Move
    );

    assert!(!can_move_into_npc, "you shouldnt be able to move inside an npc, that's kinkiest by far.");

    // empty cell
    let can_into_empty = physically_possible(
        &selected_area,
        &EMPTY_LOCATION,
        Action::Move
    );

    assert!(can_into_empty, "you should be able to move into an empty space.");

    let can_oob = physically_possible(
        &selected_area,
        &OOB_LOCATION,
        Action::Move
    );

    assert!(!can_oob, "you shoudnt be able to move out of bounds.");
}

#[test]
fn drop_test() {

    let mut test_world = get_test_world();
    let mut selected_area = &mut test_world.areas[0];

    // loop every entry and check the drop rule for each object type
    for (obj_type, coords) in TEST_LOCATIONS.iter() {

        let useless_inv = Inventory::new();

        let can_do_it = physically_possible(
            &selected_area,
            coords,
            Action::Drop(useless_inv)
        );

        match obj_type {
            ObjectType::Container(_) => {
                assert!(can_do_it, "you should be able to drop into a container");
            },
            _ => {
                assert!(!can_do_it, "you shoudnt be able to drop items into a {obj_type:?}");
            }
        }
    }


    // Goofy things testing

    //drop into npc
    let useless_inv = Inventory::new();
    let can_drop_into_npc = physically_possible(
        &selected_area,
        &NPC_LOCATION,
        Action::Drop(useless_inv)
    );

    assert!(!can_drop_into_npc, "you should not be able drop items inside an npc, kink alert.");

    //drop into empty space
    let empty_inv = Inventory::new();
    let can_into_empty = physically_possible(
        &selected_area,
        &EMPTY_LOCATION,
        Action::Drop(empty_inv)
    );

    assert!(can_into_empty, "you should be able to drop into an empty space.");

    //drop Out Of Bounds
    let oob_inv = Inventory::new();
    let can_oob = physically_possible(
        &selected_area,
        &OOB_LOCATION,
        Action::Drop(oob_inv)
    );

    assert!(!can_oob, "you shouldnt be able to drop items out of bounds.");
}

#[test]
fn use_sword_test() {

    let mut test_world = get_test_world();
    let mut selected_area = &mut test_world.areas[0];

    // loop every entry: sword on object should be possible for whackable types only
    for (obj_type, coords) in TEST_LOCATIONS.iter() {

        let can_use_sword = physically_possible(
            &selected_area,
            coords,
            Action::UseItem(ItemType::Sword)
        );

        match obj_type {
            ObjectType::Portal(_) => {
                assert!(!can_use_sword, "you shouldnt be able to whack a {obj_type:?} with a sword");
            },
            ObjectType::Brick | ObjectType::Gate | ObjectType::Spike | ObjectType::Body | ObjectType::MovingSpike => {
                assert!(can_use_sword, "you should be able to whack a {obj_type:?} with a sword");
            },
            ObjectType::Container(_) => {
                break // handled below
            }
        }
    }

    // Goofy things testing
    let container_sword = physically_possible(
        &selected_area,
        &CONTAINER_LOCATION, 
        Action::UseItem(ItemType::Sword)
    );

    assert!(!container_sword, "you should not be able to whack a container.");

    // npc whacking
    let can_whack_npc = physically_possible(
        &selected_area,
        &NPC_LOCATION,
        Action::UseItem(ItemType::Sword)
    );

    assert!(can_whack_npc, "you should be able to hit an npc with a sword");

    // Out Of Bounds whacking
    let oob_sword = physically_possible(
        &selected_area,
        &OOB_LOCATION,
        Action::UseItem(ItemType::Sword)
    );

    assert!(!oob_sword, "you shouldnt be able to use a sword out of bounds");

    // whacking nothing
    let nothing_sword = physically_possible(
        &selected_area,
        &EMPTY_LOCATION,
        Action::UseItem(ItemType::Sword)
    );

    assert!(!nothing_sword, "Swords shouldnt hit nothing.");

}

#[test]
fn use_node_test() {

    let mut test_world = get_test_world();
    let mut selected_area = &mut test_world.areas[0];

    let placeable_items = [ItemType::Gate, ItemType::Spike, ItemType::Brick]; // fragile testing but im lazy so like =p

    for item_type in placeable_items.iter() {
        for (obj_type, coords) in TEST_LOCATIONS.iter() {

            let can_place = physically_possible(
                &selected_area,
                coords,
                Action::UseItem(*item_type)
            );

            let matches = match selected_area.get_pos_ro(coords) {
                None => panic!("during node test there was an unexpected None space"),
                Some(NpcOrObject::Npc(_)) => panic!("during node test there was an unexpected npc in space"),
                Some(NpcOrObject::Object(obj)) => {
                    (item_type == obj.get_object_itemtype())
                }
            };

            assert_eq!(can_place, matches, "cant place {item_type:?} on own type.");

        }
    // Goofy things testing
    let container_place = physically_possible(
        &selected_area,
        &CONTAINER_LOCATION, 
        Action::UseItem(*item_type)
    );

    assert!(!container_place, "you should not be able to place {item_type:?} onto container");

    // placing on npc
    let can_place_npc = physically_possible(
        &selected_area,
        &NPC_LOCATION,
        Action::UseItem(*item_type)
    );

    assert!(!can_place_npc, "you shouldnt be able to place {item_type:?} on an npc");

    // Out Of Bounds placing
    let oob_sword = physically_possible(
        &selected_area,
        &OOB_LOCATION,
        Action::UseItem(*item_type)
    );

    assert!(!oob_sword, "you shouldnt be able place {item_type:?} Out Of Bounds");

    // placing on nothing
    let nothing_place = physically_possible(
        &selected_area,
        &EMPTY_LOCATION,
        Action::UseItem(*item_type)
    );

    assert!(nothing_place, "Should be able to place {item_type:?} on an empty space");
    }
}