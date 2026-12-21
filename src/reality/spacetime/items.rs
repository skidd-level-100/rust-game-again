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
            // blocks/placeables consume on use, utils are perm
            subtract_on_use: match item_type {
                ItemType::Spike | ItemType::Brick | ItemType::Door => true,
                _ => false,
            },
        }
    }

    pub fn get_count(&self) -> usize {
        return self.count.clone()
    }

}

// tuple struct for inventory
pub struct Inventory(HashMap<ItemType, Item>);

impl Inventory {

    // creates an empty inventory
    pub fn new() -> Inventory {
        Inventory(HashMap::new())
    }

    // adds `amount` of the given item type to the inventory.
    // uses the entry API: first item addition inserts a fresh item,
    // later additions just increment count on the existing entry.
    // passing amount = 1 adds a single item to stack.
    pub fn add_item(&mut self, item_type: ItemType, amount: usize) {
        // clamp this item's stack at usize::MAX
        let item = self.0.entry(item_type)
            .or_insert_with(|| Item::new(item_type));
        item.count = item.count.saturating_add(amount);
    }

    // read-only access to the underlying map
    pub fn get(&self) -> &HashMap<ItemType, Item> {
        &self.0
    }

}