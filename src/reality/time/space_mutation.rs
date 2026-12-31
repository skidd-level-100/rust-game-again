// space change operations: Do this action at this space.

use crate::reality::space::{Region, NpcOrObject, TwoDimensionalCoordinate}; 
use crate::reality::space::items::{Item, ItemType, Inventory};
use crate::reality::space::matter::{ObjectType, Object};

use crate::reality::body_mind::Action;
use crate::reality::time::physically_possible;

// check actions with basic_rules::physically_possible() before executing, like tick()

pub fn apply_placement_from_inv(
    from_inv: &mut Inventory,
    amount: usize,
    item_type: ItemType,
    location: &TwoDimensionalCoordinate,
    region: &mut Region,
) -> bool { // did it apply?

    // does have this many of item?
    if (! from_inv.has_enough(item_type, amount)) {
        return false
    }
    
    // maps vailid item types to object types, panics if invalid
    let place_type = item_type.to_object_type();

    let mut space = region.get_pos_rw(location);
    match space {
        None => {

            let mut obj = Object::new_boring(place_type); // create object with count 1
            obj.sub_count(1);
            obj.add_count(amount); // undoes the count of one

            let place_this_node = NpcOrObject::Object(Box::new(obj));

            let worked = region.set_node(location, place_this_node);

            // only take from inv when placement actually applied
            if worked {
                from_inv.lose_item(item_type, amount);
                true
            } else {
                false
            }

        },
        Some(NpcOrObject::Object(obj)) => {
            if (place_type == obj.r#type) {
                from_inv.lose_item(item_type, amount);
                obj.add_count(amount);
                true
            } else if (obj.r#type == ObjectType::BlackHole){
                from_inv.lose_item(item_type, amount);
                obj.add_health(amount);
                true
            } else {
                false
            }
        },
        Some(NpcOrObject::Npc(_)) => {
            false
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

            let container = Object::new_boring(ObjectType::Container(inv));
            
            let place_this_node = NpcOrObject::Object(Box::new(container));

            region.set_node(location, place_this_node)

        },
        Some(NpcOrObject::Object(obj)) => {

            match obj.r#type {
                ObjectType::Container(ref mut og_inv) => {
                    og_inv.consume_inv(inv);
                    true
                }
                ObjectType::BlackHole => {
                    let add_hp = inv.count_total_items();
                    obj.add_health(add_hp);
                    true
                },
                _ => false
            }

        },
        _ => false

    }

}

pub fn tick_moving_spike(region: &mut Region, obj: &mut Object, from: &TwoDimensionalCoordinate ) -> TwoDimensionalCoordinate {
    let onto = from.pretend_shift(&obj.facing);
    let take_action = physically_possible(region, &onto, Action::Move);

    todo!("tick a moving spike");
}