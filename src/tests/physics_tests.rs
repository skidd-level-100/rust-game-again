use crate::reality::World;
use crate::reality::spacetime::space::{EntityOrObject, TwoDimensionalCoordinate};

use crate::reality::spacetime::items::{Inventory, ItemType}; // for inventory testing

#[test]
fn test_world_planes_are_blank_and_bounds_are_correct() {
    let world = World::get_test_world();

    for (i, region) in world.areas.iter().enumerate() {
        // 1. check the edges/bounds
        let bounds = region.get_bounds();
        assert_eq!(bounds.x, 10 + i);
        assert_eq!(bounds.y, 10 + i);

        // 2. check every cell is blank
        for x in 0..bounds.x {
            for y in 0..bounds.y {
                let entity = region.lookup_table_get(
                    TwoDimensionalCoordinate::new(x, y),
                );
                assert!(matches!(entity.r#type, EntityOrObject::Blank));
                assert_eq!(entity.index, 0);
            }
        }
    }
}

#[test]
fn test_item_overflow() {
    let mut inv = Inventory::new();

    assert_eq!(usize::MAX, 18446744073709551615); // 32bit can suck my balls

    inv.add_item(ItemType::Brick, 3);

    assert_eq!(inv.get()[&ItemType::Brick].get_count(), 3);

    inv.add_item(ItemType::Brick, 2);

    assert_eq!(inv.get()[&ItemType::Brick].get_count(), 5);

    inv.add_item(ItemType::Brick, usize::MAX);

    assert_eq!(inv.get()[&ItemType::Brick].get_count(), usize::MAX);


}