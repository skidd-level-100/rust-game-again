// space change operations

use crate::reality::space::{Region, TwoDimensionalCoordinate}; 
use crate::reality::space::items::{Item, ItemType, Inventory};
use crate::reality::space::NpcOrObject;
use crate::reality::space::matter::{ObjectType, Object};

pub fn apply_placement(
    from_inv: &mut Inventory,
    amount: usize,
    item_type: ItemType,
    region: &mut Region,
    location: &TwoDimensionalCoordinate
){

    let inv_has = from_inv.get(item_type).get_count();

    if (inv_has < amount) {
        return
    }

    let mut space = region.get_pos_rw(location);

    match space {
        None => {

            let obj_type = match (item_type) {
                ItemType::Brick => ObjectType::Brick,
                ItemType::Gate => ObjectType::Gate,
                ItemType::Spike => ObjectType::Spike,
                _ => panic!("attempted to place INVALID item"),
            };

            from_inv.lose_item(item_type, amount);
            let mut obj = Object::new_boring(obj_type);
            obj.add_count(amount);

            let insert_this_node = NpcOrObject::Object(obj);

            region.insert_node(location, insert_this_node);

        },
        Some(NpcOrObject::Object(obj)) => {

            from_inv.lose_item(item_type, amount);
            obj.add_count(amount);
        
        },
        Some(NpcOrObject::Npc(_)) => {
            panic!("Attempt to place node onto Npc")
        }
    }

}

pub fn make_container(
    inv: Inventory,
    location: &TwoDimensionalCoordinate
) {
    todo!("containers not implemented yet!")
}