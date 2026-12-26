// the solid world, blocks and bodies

use crate::reality::space::{Direction, Destination, TwoDimensionalCoordinate};
use crate::reality::space::items::{ItemType, Inventory};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ObjectType {

    MovingSpike,
    Portal(Destination), // Destination is what area number to move to.
    Container(Inventory),
    Spike,
    Brick,
    Gate,
    Body,

}

pub struct Object {

    pub facing: Direction,
    skip_tick: bool, // skip the current tick
    health: isize, // HP of current count
    base_health: isize, // HP per count
    team: usize, // cant damage own team
    count: usize, // how many of them are there?
    location: TwoDimensionalCoordinate,
    team_skip: bool, // If own team should teleport through this object
    pub r#type: ObjectType, // because of BS in space_mutation.rs i need to have both writable and read only getter for this, so I just made it pub
    item_type: Option<ItemType>,
    whackable: bool,

}

// the "default object" - this is how we avoid duplication.
// every constructor below now only overrides what is special about it.
impl Default for Object {
    fn default() -> Object {
        Object {
            skip_tick: true,
            health: 5,
            base_health: 5,
            team: 0,
            count: 1,
            facing: Direction::PosX,
            location: TwoDimensionalCoordinate{x:1,y:1}, // set by region or manually
            team_skip: true,
            r#type: ObjectType::Spike, 
            item_type: None, // has no item
            whackable: true, // can take damage invulnerable was too lame of a name

        }
    }
}


impl Object {

    // creates objects which don't need specification such as a Brick,Gate,Body or Spike
    pub fn new_boring(object: ObjectType) -> Object{

        match object {
            ObjectType::Spike => {
                // default is spike cuz yes
                return Object {
                     item_type: Some(ItemType::Spike),
                    ..Default::default()
                }
            },
            ObjectType::MovingSpike => {
                panic!("please use Object::new_moving_spike() function instead");
            },
            ObjectType::Portal(dest) => {
                return Object {
                    whackable: false,
                    r#type: ObjectType::Portal(dest.clone()),
                    ..Default::default()
                }
            },
            ObjectType::Brick => {
                let base_hp = 10;

                return Object {
                    health: base_hp,
                    base_health: base_hp,
                    r#type: ObjectType::Brick,
                    item_type: Some(ItemType::Brick),
                    ..Default::default()
                }
            },
            ObjectType::Gate => {
                let base_hp = 5;

                return Object {
                    health: base_hp,
                    base_health: base_hp,
                    team_skip: false,
                    r#type: ObjectType::Gate,
                    item_type: Some(ItemType::Gate),
                    ..Default::default()
                }
            },
            ObjectType::Body => {
                let base_hp = 20;

                return Object {
                    facing: Direction::Still,
                    health: base_hp,
                    base_health: base_hp,
                    team: 1,
                    r#type: ObjectType::Body,
                    ..Default::default()
                }
            },
            ObjectType::Container(_) => {
                panic!("please use Object::new_container function instead");
            }

        }

    }


    // these functions crate complex objects (need args)
    pub fn new_moving_spike(dir: Direction) -> Object {

        return Object {
            skip_tick: false,
            facing: dir,
            r#type: ObjectType::MovingSpike,
            ..Default::default()
        }

    }

    pub fn new_container(inv: Inventory) -> Object {
        return Object {
            skip_tick: false,
            r#type: ObjectType::Container(inv),
            whackable: false, // when you run into it you will combine it into your inventory.
            ..Default::default()
        }
    
    }

    //mutators
    pub fn add_count(&mut self, count: usize){
        self.count = self.count.saturating_add(count);
    }

    pub fn sub_count(&mut self, count: usize){
        self.count = self.count.saturating_sub(count);
    }

    //getters
    pub fn get_object_itemtype(&self) -> &Option<ItemType> {

        return &self.item_type;

    }

    pub fn get_count(&self) -> usize {
        return self.count;
    }

}