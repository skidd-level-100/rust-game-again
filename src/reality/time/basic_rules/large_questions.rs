use crate::reality::time::basic_rules::small_questions::{
    can_whack_object_with_sword,
    can_use_item_on_npc,
    can_use_item_on_object,
    can_use_item_on_none,
    can_drop_on_object,
    can_move_into_object,
};

use crate::reality::space::{NpcOrObject, classify_space};
use crate::reality::space::items::ItemType;

// can something move into this space?
pub fn can_move(space: Option<&NpcOrObject>) -> bool {

    match classify_space(space) {
        crate::reality::space::SpaceKind::Empty => true,
        crate::reality::space::SpaceKind::Npc => false,
        crate::reality::space::SpaceKind::Object(obj) => can_move_into_object(&obj.r#type),
    }
}

// can this item be used on this space?
pub fn can_use_item(space: Option<&NpcOrObject>, item_type: &ItemType) -> bool {
    match classify_space(space) {
        // you cant use a sword on nothing and armor is a passive.
        crate::reality::space::SpaceKind::Empty => can_use_item_on_none(item_type),
        // attempt to use item on Npc
        crate::reality::space::SpaceKind::Npc => can_use_item_on_npc(item_type),
        // can you try to use this on an object?
        crate::reality::space::SpaceKind::Object(obj) => can_use_item_on_object(item_type, obj),
    }
}

// can I put a container into this space?
pub fn can_container (space: Option<&NpcOrObject>) -> bool {

    match classify_space(space) {
        crate::reality::space::SpaceKind::Empty => true,
        crate::reality::space::SpaceKind::Npc => false,
        crate::reality::space::SpaceKind::Object(obj) => can_drop_on_object(&obj.r#type),
    }

}