use crate::reality::space::{Region, TwoDimensionalCoordinate, Direction, NpcOrObject}; // in this world time cant exist without space but space can exist without time
use crate::reality::space::items::{Item, ItemType};
use crate::reality::body_mind::Action;
use crate::reality::space::matter::ObjectType;


// is this action at this coordinate possible?
pub fn physically_possible (region: &Region, to: &TwoDimensionalCoordinate, act: Action ) -> bool {
    
    let region_bounds = region.settings.get_bounds();

    // 1. check the destination is within region bounds
    if (to.x >= region_bounds.x || to.y >= region_bounds.y) {
        return false; // out of bounds, move not possible
    }

    let check_space = region.get_pos_ro(to);

    // this is going to be ugly.
    match act {

        Action::Move => can_move(check_space),
        Action::UseItem(item_type) => can_use_item(check_space, &item_type),
        Action::Drop(_) => can_drop(check_space),
    }

}

// can something move into this space?
fn can_move(space: Option<&NpcOrObject>) -> bool {

    match space {
        None => true,
        Some(NpcOrObject::Npc(_)) => false,
        Some(NpcOrObject::Object(obj)) => {

            match obj.r#type {

                ObjectType::Brick | ObjectType::Body => false,
                _ => true, // you can attempt to move into things like spike but you want move and instead take damage. doors you will skip through.

            }

        }
    }

}

// can this item be used on this space?
fn can_use_item(space: Option<&NpcOrObject>, item_type: &ItemType) -> bool {
    match space {
        // you cant use a sword on nothing and armor is a passive.
        None => {
            match item_type {
                ItemType::Sword | ItemType::Armor => false,
                _ => true,
            }
        },
        // attempt to use item on Npc
        Some(NpcOrObject::Npc(_)) => {
            // items that you can directly use on npcs
            match item_type {
                ItemType::Sword => true, // whack
                _ => false, 
            }
        },
        // can you try to use this on an object?
        Some(NpcOrObject::Object(obj)) => {
            if (item_type == &ItemType::Sword) {
                match obj.r#type {
                    ObjectType::Portal(_) | ObjectType::Container(_) => false,
                    _ => true,
                }
            } else {
                item_type_match_object_type(item_type, &obj.r#type)
            }
        }
    }
}


// this kinda sucks but oh well.
pub fn item_type_match_object_type(item_type: &ItemType, object_type: &ObjectType) -> bool {
    match (item_type, object_type) {
        (ItemType::Brick, ObjectType::Brick) => true,
        (ItemType::Gate, ObjectType::Gate) => true,
        (ItemType::Spike, ObjectType::Spike) => true,
        _ => false,
    }
}


fn can_drop (space: Option<&NpcOrObject>) -> bool {

    match space {
        None => true,
        Some(NpcOrObject::Object(obj)) => {
            match obj.r#type {
                ObjectType::Container(_) => true,
                _ => false,
            }
        },
        _ => false
    }

}