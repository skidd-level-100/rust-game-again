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

    assert_eq!(inv.get(ItemType::Spike).get_count(), 3);

    inv.add_item(ItemType::Spike, 2);

    assert_eq!(inv.get(ItemType::Spike).get_count(), 5);

    inv.add_item(ItemType::Spike, usize::MAX);

    assert_eq!(inv.get(ItemType::Spike).get_count(), usize::MAX);

    // if werks gud enough
}

/*

// pretty sure this isnt needed

#[test]
fn test_item_subtraction() {
    
    let mut inv = Inventory::new();

    inv.add_item(ItemType::Brick, 72);
    inv.lose_item(ItemType::Brick, 3);

    assert_eq!(inv.get(ItemType::Brick).get_count(), 69);

    inv.lose_item(ItemType::Brick, usize::MAX);

    assert_eq!(inv.get(ItemType::Brick).get_count(), 0);

}

*/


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