// the solid world, blocks and bodies

use crate::reality::spacetime::space::{Direction, Destination, TwoDimensionalCoordinate};
use crate::reality::spacetime::items::{ItemType, Inventory};
use crate::reality::body_mind::Npc;
use std::collections::HashMap;

pub enum ObjectType {

    MovingSpike(Direction),
    Portal(Destination), // Destination is what area number to move to.
    Container(Inventory),
    Item,
    Spike,
    Brick,
    Door,
    Body,

}

pub struct Object {

    health: isize,
    base_health: isize,
    team: usize,
    count: usize,
    location: TwoDimensionalCoordinate,
    facing: Direction,
    invulnerable: bool,
    blocks_own_team: bool,
    r#type: ObjectType,

}

// the "default object" - this is how we avoid duplication.
// every constructor below now only overrides what is special about it.
impl Default for Object {
    fn default() -> Object {
        Object {
            health: 5,
            base_health: 5,
            team: 0,
            count: 1,
            facing: Direction::PosX,
            location: TwoDimensionalCoordinate::new(1,1),
            invulnerable: false,
            blocks_own_team: true,
            r#type: ObjectType::Item,
        }
    }
}

impl Object {


    // creates objects which don't need specification such as a Brick,Door,Body or Spike
    pub fn new_boring(object: ObjectType) -> Object{

        match object {
            ObjectType::Spike => {
                // default is already a spike, nothing to override
                return Object {
                    ..Default::default()
                }
            },
            ObjectType::MovingSpike(_) => {
                panic!("please use Object::new_moving_spike() function instead");
            },
            ObjectType::Portal(_) => {
                panic!("please use Object::new_portal() function instead, and make sure it has a valid destination!");
            },
            ObjectType::Brick => {
                let base_hp = 10;

                return Object {
                    health: base_hp,
                    base_health: base_hp,
                    r#type: ObjectType::Brick,
                    ..Default::default()
                }
            },
            ObjectType::Door => {
                let base_hp = 5;

                return Object {
                    health: base_hp,
                    base_health: base_hp,
                    blocks_own_team: false,
                    r#type: ObjectType::Door,
                    ..Default::default()
                }
            },
            ObjectType::Body => {
                let base_hp = 20;

                return Object {
                    health: base_hp,
                    base_health: base_hp,
                    team: 1,
                    r#type: ObjectType::Body,
                    ..Default::default()
                }
            },
            ObjectType::Item => {
                panic!("please use Object::new_item function instead!");
            },
            ObjectType::Container(_) => {
                panic!("please use Object::new_container function instead");
            }
            _ => todo!("object creation not yet finished")

        }

    }

    pub fn new_moving_spike(direction: Direction) -> Object {

        return Object {
            r#type: ObjectType::MovingSpike(direction),
            ..Default::default()
        }

    }

    pub fn new_portal(dest: Destination) -> Object{
        todo!("portals not implemented yet!");
    }

    pub fn new_container(inv: Inventory) -> Object {
        return Object {

            r#type: ObjectType::Container(inv),
            invulnerable: true, // when you run into it you will combine it into your inventory.
            ..Default::default()
        }
    }
}