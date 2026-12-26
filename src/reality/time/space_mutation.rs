// space change operations: Do this action at this space.

use crate::reality::space::{Region, TwoDimensionalCoordinate}; 
use crate::reality::space::items::{Item, ItemType, Inventory};
use crate::reality::space::NpcOrObject;
use crate::reality::space::matter::{ObjectType, Object};

// check actions with basic_rules::physically_possible() before executing, like tick()

pub fn apply_placement_from_inv(
    from_inv: &mut Inventory,
    amount: usize,
    item_type: ItemType,
    location: &TwoDimensionalCoordinate,
    region: &mut Region,
) -> bool { // did it apply?

    let inv_has = Item::get_count_from_option(from_inv.get(item_type));
    
    if (inv_has < amount) {
        return false
    }

    let mut space = region.get_pos_rw(location);
    let place_type = match (item_type) {
        ItemType::Brick => ObjectType::Brick,
        ItemType::Gate => ObjectType::Gate,
        ItemType::Spike => ObjectType::Spike,
        _ => panic!("attempted to place INVALID item"),
    };

    match space {
        None => {

            let mut obj = Object::new_boring(place_type); // create object with count 1
            obj.sub_count(1);
            obj.add_count(amount); // undoes the count of one

            let place_this_node = NpcOrObject::Object(obj);

            let worked = region.set_node(location, place_this_node);

            // only take from inv when placement actually applied
            if worked {
                from_inv.lose_item(item_type, amount);
                return true
            } else {
                return false
            }

        },
        Some(NpcOrObject::Object(obj)) => {
            if (place_type == obj.r#type) {
                from_inv.lose_item(item_type, amount);
                obj.add_count(amount);
                return true
            } else {
                return false
            }
        },
        Some(NpcOrObject::Npc(_)) => {
            return false
        }
    }

}


// if werks return true
pub fn put_container(
    inv: Inventory,
    location: &TwoDimensionalCoordinate,
    region: &mut Region
) -> bool // did it apply?
{
    
    let mut space = region.get_pos_rw(location);

    match space {

        None => {

            let container = Object::new_container(inv);
            
            let place_this_node = NpcOrObject::Object(container);

            return region.set_node(location, place_this_node);

        },
        Some(NpcOrObject::Object(obj)) => {

            match obj.r#type {
                ObjectType::Container(ref mut og_inv) => {
                    og_inv.consume_inv(inv);
                    return true
                },
                _ => return false
            }

        },
        _ => false

    }

}