// items are more like matter::Object metadata than actual solid 'things' solid versions of items will be matter::ObjectType::Container(Inventory)

use std::collections::HashMap;

pub type Inventory = HashMap<ItemType, Item>;

pub enum ItemType {

    Bow,
    Sword,
    Armour,
    Brick,
    Door,
    Spike,

}

pub struct Item {

    r#type: ItemType,
    count: usize,
    consumable: bool,

}