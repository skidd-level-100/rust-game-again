use crate::reality::World;
use crate::reality::time::basic_rules::physically_possible;

use crate::reality::space::matter::{Object, ObjectType};
use crate::reality::space::items::{ItemType, Inventory};
use crate::reality::space::{TwoDimensionalCoordinate, NpcOrObject};

use crate::reality::body_mind::Action;

pub struct TestLocations {
    brick: TwoDimensionalCoordinate,
    gate: TwoDimensionalCoordinate,
    spike: TwoDimensionalCoordinate,
    body: TwoDimensionalCoordinate,
    container: TwoDimensionalCoordinate,
}

const TEST_LOCATIONS: TestLocations = TestLocations {
    brick: TwoDimensionalCoordinate {x: 69, y: 420},
    gate: TwoDimensionalCoordinate {x: 10, y: 420},
    spike: TwoDimensionalCoordinate {x: 420, y: 420},
    body: TwoDimensionalCoordinate {x: 69, y: 69},
    container: TwoDimensionalCoordinate {x: 67, y: 69},
};

fn node_creator(obj_type: ObjectType) -> NpcOrObject {
    let object = Object::new_boring(obj_type);
    NpcOrObject::Object(object)
}

fn get_test_world() -> World {
    
    let mut test_world = World::new();
    let mut selected_area = &mut test_world.areas[0];

    let node = node_creator(ObjectType::Brick);
    selected_area.set_node(&TEST_LOCATIONS.brick, node);

    let node = node_creator(ObjectType::Gate);
    selected_area.set_node(&TEST_LOCATIONS.gate, node);

    let node = node_creator(ObjectType::Spike);
    selected_area.set_node(&TEST_LOCATIONS.spike, node);

    let node = node_creator(ObjectType::Body);
    selected_area.set_node(&TEST_LOCATIONS.body, node);


    let node = {
        let inv = Inventory::new();
        let container = Object::new_container(inv);
        NpcOrObject::Object(container)
    };
    let location_container = TwoDimensionalCoordinate {x: 67, y: 69};

    selected_area.set_node(&location_container, node);

    return test_world
}


#[test]
fn basic_rules_move_test() {

    let mut test_world = get_test_world();
    let mut selected_area = &mut test_world.areas[0];

 
    let can_do_it = physically_possible(
        &selected_area,
        &TEST_LOCATIONS.brick,
        Action::Move
    );

    assert!(! can_do_it, "It is physically possible to move inside a brick.");

    let can_do_it = physically_possible(
        &selected_area,
        &TEST_LOCATIONS.gate,
        Action::Move
    );

    assert!(can_do_it, "you cant move into a non-blocked Gate.");

        let can_do_it = physically_possible(
        &selected_area,
        &TEST_LOCATIONS.spike,
        Action::Move
    );

    assert!(can_do_it, "while it would be nice for saftey reasons as of now you cant move into a spike.");

    let can_do_it = physically_possible(
        &selected_area,
        &TEST_LOCATIONS.body,
        Action::Move
    );

    assert!(! can_do_it, "It is physically possible to move inside a body, kinky!");

    let can_do_it = physically_possible(
        &selected_area,
        &TEST_LOCATIONS.container,
        Action::Move
    );

    assert!(can_do_it, "cant move into container (cant pick up)");

}

#[test]
fn basic_rules_drop_test() {

    let mut test_world = World::new();
    let mut selected_area = &mut test_world.areas[0];

    
    let node = node_creator(ObjectType::Brick);
    let location_brick = TwoDimensionalCoordinate {x: 69, y: 420};

    selected_area.set_node(&location_brick, node);

    let node = node_creator(ObjectType::Gate);
    let location_gate = TwoDimensionalCoordinate {x: 10, y: 420};

    selected_area.set_node(&location_gate, node);

    let node = node_creator(ObjectType::Spike);
    let location_spike = TwoDimensionalCoordinate {x: 420, y: 420};

    selected_area.set_node(&location_spike, node);

    let node = node_creator(ObjectType::Body);
    let location_body = TwoDimensionalCoordinate {x: 69, y: 69};

    selected_area.set_node(&location_body, node);

 
    let can_do_it = physically_possible(
        &selected_area,
        &location_brick,
        Action::Move
    );

    assert!(! can_do_it, "It is physically possible to move inside a brick.");

    let can_do_it = physically_possible(
        &selected_area,
        &location_gate,
        Action::Move
    );

    assert!(can_do_it, "you cant move into a non-blocked Gate.");

        let can_do_it = physically_possible(
        &selected_area,
        &location_spike,
        Action::Move
    );

    assert!(can_do_it, "while it would be nice for saftey reasons as of now you cant move into a spike.");

        let can_do_it = physically_possible(
        &selected_area,
        &location_body,
        Action::Move
    );

    assert!(! can_do_it, "It is physically possible to move inside a body, kinky!");

}