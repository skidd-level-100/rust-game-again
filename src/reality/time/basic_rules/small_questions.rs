use crate::reality::space::items::ItemType;
use crate::reality::space::matter::{ObjectType, Object};
use crate::reality::time::basic_rules::RegionMutation;

// function names should be enough dicumentation for this

pub fn can_whack_object_with_sword(obj_type: &ObjectType) -> RegionMutation {
    match obj_type {
        ObjectType::Portal(_) | ObjectType::Container(_) | ObjectType::BlackHole => RegionMutation::Impossible,
        _ => RegionMutation::Whack,
    }
}

pub fn can_use_item_on_npc(item_type: &ItemType) -> RegionMutation {
    // items that you can directly use on npcs
    match item_type {
        ItemType::Sword => RegionMutation::Whack,
        ItemType::Bow | ItemType::Armor | ItemType::Gate | ItemType::Spike | ItemType::Brick => RegionMutation::Impossible, 
    }
}

pub fn can_use_item_on_object(item_type: &ItemType, obj: &Object) -> RegionMutation {

    match item_type {

        ItemType::Sword => can_whack_object_with_sword(&obj.r#type),
        _ => {
            match obj.get_object_itemtype() {
                None => {
                    if (obj.r#type == ObjectType::BlackHole) {
                        return RegionMutation::Place;
                    } else {
                        return RegionMutation::Impossible;
                    }
            },
                Some(obj_item_type) => {
                    if (item_type == obj_item_type) // you can place into objects that match the item type. 
                    {
                        return RegionMutation::Place;
                    } else {
                        return RegionMutation::Impossible;
                    }
                }
            }
        }

    }

}
pub fn can_use_item_on_none(item_type: &ItemType) -> RegionMutation {
    match item_type {
        ItemType::Sword | ItemType::Armor => RegionMutation::Impossible,
        ItemType::Bow | ItemType::Gate | ItemType::Spike | ItemType::Brick => RegionMutation::Place,
    }
}

pub fn can_drop_on_object(obj_type: &ObjectType) -> RegionMutation {
    match obj_type {
        ObjectType::Container(_) | ObjectType::BlackHole => RegionMutation::Drop,
        ObjectType::MovingSpike | ObjectType::Portal(_) | ObjectType::Spike | ObjectType::Brick | ObjectType::Gate | ObjectType::Body => RegionMutation::Impossible,
    }
}

pub fn can_move_into_object(obj_type: &ObjectType) -> RegionMutation {
    match obj_type {
        ObjectType::Brick | ObjectType::Body => RegionMutation::Impossible,
        ObjectType::Gate => RegionMutation::Move,
        ObjectType::Container(_) | ObjectType::BlackHole | ObjectType::MovingSpike | ObjectType::Portal(_) | ObjectType::Spike => RegionMutation::Interact, // you can attempt to move into things like spike but you wont move and instead take damage. doors you will skip through. etc
    }
}
