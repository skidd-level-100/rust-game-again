use crate::reality::space::items::{Inventory, ItemType}; // for inventory testing

#[test]
fn test_item_addition() {
    let mut inv = Inventory::new();

    inv.add_item(ItemType::Brick, 3);

    assert_eq!(inv.get(ItemType::Brick).get_count(), 3);

    inv.add_item(ItemType::Brick, 2);

    assert_eq!(inv.get(ItemType::Brick).get_count(), 5);

    inv.add_item(ItemType::Brick, usize::MAX);

    assert_eq!(inv.get(ItemType::Brick).get_count(), usize::MAX);


    // test spikes
    inv.add_item(ItemType::Spike, 3);

    assert_eq!(inv.get(ItemType::Spike).get_count(), 3, "added three spikes and we dont have 3 spikes");

    inv.add_item(ItemType::Spike, 2);

    assert_eq!(inv.get(ItemType::Spike).get_count(), 5, "added 3 spikes then 2 spikes and we dont have 5 spikes");

    inv.add_item(ItemType::Spike, usize::MAX);

    assert_eq!(inv.get(ItemType::Spike).get_count(), usize::MAX, "added usize::MAX spikes and we dont have usize::MAX spikes (overflow?)");

    inv.add_item(ItemType::Sword, 0);

    assert_eq!(inv.get(ItemType::Sword).get_count(), 0, "added 0 swords and have more than 0 swords!")

    // if werks gud enough
}

// pretty sure this isnt needed as code logic stops underflow, but better have it and not need it than need it and not have it.

#[test]
fn test_item_subtraction() {
    
    let mut inv = Inventory::new();

    inv.add_item(ItemType::Brick, 72);
    inv.lose_item(ItemType::Brick, 3);

    assert_eq!(inv.get(ItemType::Brick).get_count(), 69);

    inv.lose_item(ItemType::Brick, usize::MAX);

    assert_eq!(inv.get(ItemType::Brick).get_count(), 0);

}

// inventory merging

#[test]
fn test_merg_inventory(){

    let mut inv_main = Inventory::new();
    let mut inv_consumed = Inventory::new();

    inv_main.add_item(ItemType::Brick, 67);
    inv_main.add_item(ItemType::Spike, 67);

    inv_consumed.add_item(ItemType::Sword, 3);
    inv_consumed.add_item(ItemType::Armor, 10);
    inv_consumed.add_item(ItemType::Brick, 2);

    inv_main.consume_inv(inv_consumed);

    assert_eq!(inv_main.get(ItemType::Brick).get_count(), 69);
    assert_eq!(inv_main.get(ItemType::Spike).get_count(), 67);
    assert_eq!(inv_main.get(ItemType::Sword).get_count(), 3);
    assert_eq!(inv_main.get(ItemType::Armor).get_count(), 10);

}


// PANIC TESTS

// ensure garbage is not indexed by ITEM_COUNT
#[test]
#[should_panic]
fn test_garbage_item_add() {

    let mut inv = Inventory::new();
    inv.add_item(ItemType::Garbage, 72);

}

#[test]
#[should_panic]
fn test_garbage_item_sub() {

    let mut inv = Inventory::new();
    inv.lose_item(ItemType::Garbage, 72);

}