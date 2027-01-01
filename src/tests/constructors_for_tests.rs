use crate::reality::space::matter::{ObjectType, Object};
use crate::reality::space::{Direction, NpcOrObject, TwoDimensionalCoordinate};
use crate::reality::space::items::Inventory;
use crate::reality::{World, MAX_COORDINATE_ALLOWED};

#[derive(Debug)]
pub(crate) enum GoofyThings {
    Npc,
    OutOfBounds,
    EmptySpace,
}

// things without ObjectType
pub(crate) const GOOFY_LOCATIONS: [(GoofyThings, TwoDimensionalCoordinate); 3]  =  [
    (GoofyThings::Npc, TwoDimensionalCoordinate { x: 67 , y: 67 }),
    (GoofyThings::OutOfBounds, TwoDimensionalCoordinate { x: MAX_COORDINATE_ALLOWED, y: MAX_COORDINATE_ALLOWED }),
    (GoofyThings::EmptySpace, TwoDimensionalCoordinate { x: 0 , y: 0 })
];

use crate::reality::body_mind::Npc;

pub(crate) type ObjCoordPairs = [(ObjectType, TwoDimensionalCoordinate); 8];

pub(crate) fn get_test_set() -> (World, ObjCoordPairs) {

    let mut test_world = World::new();
    let mut selected_area = &mut test_world.areas[0];


    let obj_cord_pairs: ObjCoordPairs = [
        (ObjectType::Brick,                        TwoDimensionalCoordinate { x: 69,  y: 420 }),
        (ObjectType::Gate,                         TwoDimensionalCoordinate { x: 10,  y: 420 }),
        (ObjectType::Spike,                        TwoDimensionalCoordinate { x: 420, y: 420 }),
        (ObjectType::Container(Inventory::new()),  TwoDimensionalCoordinate { x: 420, y: 67 }),
        (ObjectType::Body,                         TwoDimensionalCoordinate { x: 69,  y: 69 }),
        (ObjectType::Portal(12),                   TwoDimensionalCoordinate { x: 256, y: 67 }),
        (ObjectType::MovingSpike,                  TwoDimensionalCoordinate { x: 128, y: 67 }),
        (ObjectType::BlackHole,                    TwoDimensionalCoordinate { x: 67, y: 128 }),
    ];

    for (obj_type, coords) in obj_cord_pairs.iter() {

        let obj = match obj_type {
            ObjectType::Brick | ObjectType::Gate | ObjectType::Spike | ObjectType::Body | ObjectType::BlackHole => {
                Object::new_boring(*obj_type)
            },
            ObjectType::Portal(dest) => {
                Object::new_boring(ObjectType::Portal(12))
            },
            ObjectType::MovingSpike => {
                Object::new_moving_spike(Direction::PosX)
            },
            ObjectType::Container(inv) => {
                Object::new_boring(ObjectType::Container(*inv))
            },
        };

        let node = NpcOrObject::Object(Box::new(obj));
        selected_area.set_node(coords, node);
    }

    // Goofy things
    let npc_node = NpcOrObject::Npc(Box::new(Npc::new()));
    selected_area.set_node(&GOOFY_LOCATIONS[0].1, npc_node);
    
    return (test_world, obj_cord_pairs)
}