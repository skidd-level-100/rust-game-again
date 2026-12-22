use crate::reality::space::items::{Inventory, ItemType}; // for inventory testing

#[test]
fn test_item_addition() {
    let mut inv = Inventory::new();

    inv.add_item(ItemType::Brick, 3);

    assert_eq!(inv.get()[&ItemType::Brick].get_count(), 3);

    inv.add_item(ItemType::Brick, 2);

    assert_eq!(inv.get()[&ItemType::Brick].get_count(), 5);

    inv.add_item(ItemType::Brick, usize::MAX);

    assert_eq!(inv.get()[&ItemType::Brick].get_count(), usize::MAX);
}