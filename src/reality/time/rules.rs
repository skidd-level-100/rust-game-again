use crate::reality::space::NpcOrObject;
use crate::reality::space::matter::ObjectType;
use crate::reality::space::items::ItemType;


// can something move into this space?
pub fn can_move(space: Option<&NpcOrObject>) -> bool {

    match space {
        None => true,
        Some(NpcOrObject::Npc(_)) => false,
        Some(NpcOrObject::Object(obj)) => {

            let obj_type = obj.get_type();

            match obj_type {

                ObjectType::Brick | ObjectType::Body => false,
                _ => true, // you can attempt to move into things like spike but you want move and instead take damage. doors you will skip through.

            }

        }
    }

}

// can this item be used on this space?
pub fn can_use_item(space: Option<&NpcOrObject>, item_type: &ItemType) -> bool {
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
            match item_type {
                ItemType::Sword => true, // whack
                _ => false, 
            }
        },
        // can attempt to place object? 
        Some(NpcOrObject::Object(obj)) => {

            let object_type = obj.get_type();
            return item_type_match_object_type(item_type, object_type);

        }
    }
}

// this kinda sucks but oh well.
fn item_type_match_object_type(item_type: &ItemType, object_type: &ObjectType) -> bool {
    match (item_type, object_type) {
        (ItemType::Brick, ObjectType::Brick) => true,
        (ItemType::Gate, ObjectType::Gate) => true,
        (ItemType::Spike, ObjectType::Spike) => true,
        _ => false,
    }
}