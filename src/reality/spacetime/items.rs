// Items are metadata for objects. Solid item objects use matter::ObjectType::Container(Inventory)

use std::collections::HashMap;

pub type Inventory = HashMap<ItemType, Item>;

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