use crate::reality::space::matter::Object;
use crate::reality::space::{Direction, Destination};
use crate::reality::space::items::{ItemType, Inventory};
use crate::reality::space::matter::ObjectType;

use crate::reality::mental::Brain;

pub struct Npc {

    pub texture: Option<char>, // renders this emoji/char in 2d rendering
    brain: Brain,
    body: Object,
    inventory: Inventory,

}

impl Npc {

    pub fn new() -> Npc {
        let mut inv = Inventory::new();
        inv.add_item(ItemType::Sword, 1);

        return Npc {
            texture: None,
            brain: Brain::new(),
            body: Object::new_boring(ObjectType::Body),
            inventory: inv,
        }
    }

    pub fn make_inv_from_self(&mut self, item_type: ItemType, amount: usize) -> Option<Inventory> {
        
        let inv_has = match self.inventory.get(item_type) {
            None => 0,
            Some(item) => item.get_count()
        };

        if (inv_has < amount) {
            return None
        }

        self.inventory.lose_item(item_type, amount);

        let mut new_inv = Inventory::new();
        new_inv.add_item(item_type, amount);

        return Some(new_inv)
        
    }

    fn face(&mut self, dir: Direction) {

        self.body.facing = dir;

    }

}

pub enum Action {

    Move, // also used for interaction (picking up container/ taking damage from spike)
    UseItem(ItemType), // use sword to attack, use block to place
    Drop(Inventory),

}