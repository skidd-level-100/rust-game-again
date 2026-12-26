use crate::reality::space::items::{Inventory, ItemType}; // for inventory testing

fn yoink_count(inv: &Inventory, item_type: ItemType) -> usize {

    match inv.get(item_type) {
        None => 0,
        Some(item) => item.get_count()
    }

}

#[test]
fn test_item_addition() {
    let mut inv = Inventory::new();

    inv.add_item(ItemType::Brick, 3);

    assert_eq!(yoink_count(&inv, ItemType::Brick), 3);

    inv.add_item(ItemType::Brick, 2);

    assert_eq!(yoink_count(&inv, ItemType::Brick), 5);

    inv.add_item(ItemType::Brick, usize::MAX);

    assert_eq!(yoink_count(&inv, ItemType::Brick), usize::MAX);


    // test spikes
    inv.add_item(ItemType::Spike, 3);

    assert_eq!(yoink_count(&inv, ItemType::Spike), 3, "added three spikes and we dont have 3 spikes");

    inv.add_item(ItemType::Spike, 2);

    assert_eq!(yoink_count(&inv, ItemType::Spike), 5, "added 3 spikes then 2 spikes and we dont have 5 spikes");

    inv.add_item(ItemType::Spike, usize::MAX);

    assert_eq!(yoink_count(&inv, ItemType::Spike), usize::MAX, "added usize::MAX spikes and we dont have usize::MAX spikes (overflow?)");

    inv.add_item(ItemType::Sword, 0);

    assert_eq!(yoink_count(&inv, ItemType::Sword), 0, "added 0 swords and have more than 0 swords!")

    // if werks gud enough
}

// pretty sure this isnt needed as code logic stops underflow, but better have it and not need it than need it and not have it.

#[test]
fn test_item_subtraction() {
    
    let mut inv = Inventory::new();

    inv.add_item(ItemType::Brick, 72);
    inv.lose_item(ItemType::Brick, 3);

    assert_eq!(yoink_count(&inv, ItemType::Brick), 69, "73 - 3 using inv.lose_item() did not work correctly");

    inv.lose_item(ItemType::Brick, usize::MAX);

    assert_eq!(yoink_count(&inv, ItemType::Brick), 0, "subtracting usize::MAX cooked you");

    inv.lose_item(ItemType::Brick, 0);

    assert_eq!(yoink_count(&inv, ItemType::Brick), 0, "subtracting 0 somehow screwed up, retard.");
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

    assert_eq!(yoink_count(&inv_main, ItemType::Brick), 69);
    assert_eq!(yoink_count(&inv_main, ItemType::Spike), 67);
    assert_eq!(yoink_count(&inv_main, ItemType::Sword), 3);
    assert_eq!(yoink_count(&inv_main, ItemType::Armor), 10);

}

