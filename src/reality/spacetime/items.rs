// Items are metadata for objects. Solid item objects use matter::ObjectType::Container(Inventory)

use std::collections::HashMap;

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub enum ItemType {

    Bow,
    Sword,
    Armor,
    Brick,
    Door,
    Spike,

}

pub struct Item {

    r#type: ItemType,
    count: usize,
    subtract_on_use: bool,

}

impl Item {

    pub fn new(item_type: ItemType) -> Item {
        Item {
            r#type: item_type,
            count: 0,
            // armor/bricks consume on use, weapons stack freely
            subtract_on_use: match item_type {
                ItemType::Spike | ItemType::Brick | ItemType::Door => true,
                _ => false,
            },
        }
    }

}

// Inventory is now a REAL struct (a newtype), not a type alias.
// this means we can define inherent methods on it directly.
pub struct Inventory(HashMap<ItemType, Item>);


impl Inventory {

    // creates an empty inventory
    pub fn new() -> Inventory {
        Inventory(HashMap::new())
    }

    // adds `amount` stacks of the given item type to the inventory.
    // uses the entry API: first stack inserts a fresh item,
    // later stacks just increment count on the existing entry.
    // passing amount = 1 adds a single stack.
    pub fn add_stack(&mut self, item_type: ItemType, amount: usize) {
        self.0.entry(item_type)
            .or_insert_with(|| Item::new(item_type))
            .count += amount;
    }

    // read-only access to the underlying map
    pub fn get(&self) -> &HashMap<ItemType, Item> {
        &self.0
    }

}