use crate::reality::space::items::ItemType;
use crate::reality::space::matter::{ObjectType, Object};

// function names should be enough dicumentation for this

pub fn can_whack_object_with_sword(obj_type: &ObjectType) -> bool {
    match obj_type {
        ObjectType::Portal(_) | ObjectType::Container(_) | ObjectType::BlackHole => false,
        _ => true,
    }
}

pub fn can_use_item_on_npc(item_type: &ItemType) -> bool {
    // items that you can directly use on npcs
    match item_type {
        ItemType::Sword => true, // whack
        ItemType::Bow | ItemType::Armor | ItemType::Gate | ItemType::Spike | ItemType::Brick => false, 
    }
}

pub fn can_use_item_on_object(item_type: &ItemType, obj: &Object) -> bool {

    match item_type {

        ItemType::Sword => can_whack_object_with_sword(&obj.r#type),
        _ => {
            match obj.get_object_itemtype() {
                None => {
                    obj.r#type == ObjectType::BlackHole
            },
                Some(obj_item_type) => (item_type == obj_item_type)
            }
        } // you can place into objects that match the item type.

    }

}
pub fn can_use_item_on_none(item_type: &ItemType) -> bool {
    match item_type {
        ItemType::Sword | ItemType::Armor => false,
        ItemType::Bow | ItemType::Gate | ItemType::Spike | ItemType::Brick => true,
    }
}

pub fn can_drop_on_object(obj_type: &ObjectType) -> bool {
    match obj_type {
        ObjectType::Container(_) | ObjectType::BlackHole => true,
        ObjectType::MovingSpike | ObjectType::Portal(_) | ObjectType::Spike | ObjectType::Brick | ObjectType::Gate | ObjectType::Body => false,
    }
}

pub fn can_move_into_object(obj_type: &ObjectType) -> bool {
    match obj_type {
        ObjectType::Brick | ObjectType::Body => false,
        ObjectType::Container(_) | ObjectType::BlackHole | ObjectType::MovingSpike | ObjectType::Portal(_) | ObjectType::Spike | ObjectType::Gate  => true, // you can attempt to move into things like spike but you wont move and instead take damage. doors you will skip through. etc
    }
}
