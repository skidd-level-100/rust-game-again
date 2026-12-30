use crate::reality::time::basic_rules::small_questions::{
    can_whack_object_with_sword,
    can_use_item_on_npc,
    can_use_item_on_object,
    can_use_item_on_none,
    can_drop_on_object,
    can_move_into_object,
};

use crate::reality::time::basic_rules::RegionMutation;

use crate::reality::space::NpcOrObject;
use crate::reality::space::items::ItemType;

// can something move into this space?
pub fn can_move(space: Option<&NpcOrObject>) -> RegionMutation {

    match space {
        None => RegionMutation::Move,
        Some(NpcOrObject::Npc(_)) => RegionMutation::Impossible,
        Some(NpcOrObject::Object(obj)) => can_move_into_object(&obj.r#type),
    }
}

// can this item be used on this space?
pub fn can_use_item(space: Option<&NpcOrObject>, item_type: &ItemType) -> RegionMutation {
    match space {
        // you cant use a sword on nothing and armor is a passive.
        None => can_use_item_on_none(item_type),
        // attempt to use item on Npc
        Some(NpcOrObject::Npc(_)) => can_use_item_on_npc(item_type),
        // can you try to use this on an object?
        Some(NpcOrObject::Object(obj)) => can_use_item_on_object(item_type, obj),
    }
}

// can I put a container into this space?
pub fn can_container (space: Option<&NpcOrObject>) -> RegionMutation {

    match space {
        None => RegionMutation::Drop,
        Some(NpcOrObject::Npc(_)) => RegionMutation::Impossible,
        Some(NpcOrObject::Object(obj)) => can_drop_on_object(&obj.r#type),
    }

}