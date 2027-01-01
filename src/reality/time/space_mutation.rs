use crate::reality::space::{Region, TwoDimensionalCoordinate};
use crate::reality::space::items::{Items};
use crate::reality::space::matter::ObjectType;

// SpaceChange / NodeMutation are basically the low level instructions for time.

pub (crate) struct FromToPair {
    from: TwoDimensionalCoordinate,
    to: TwoDimensionalCoordinate,
}

pub(crate) enum SpaceChange {
    Delete(TwoDimensionalCoordinate),
    Move(FromToPair),
    Place(TwoDimensionalCoordinate, ObjectType, usize),
    NodeMod(NodeMutation, TwoDimensionalCoordinate)
}

pub(crate) enum NodeMutation {

    // Hp modification will also handle count
    ModHp(isize),

    LoseFromInv(Items),
    AddToInv(Items)

}

pub(crate) type SpaceChangeSet = Vec<SpaceChange>;


// application of the above structs to a given region.
pub(crate) fn apply_space_changes(changes: Vec<SpaceChange>, region: &mut Region){

    for change in changes {
        single_space_change(change, region);
    }

}

fn single_space_change(change: SpaceChange, region: &mut Region) {

    match change {

        SpaceChange::NodeMod(node_change, spot) => node_operation(node_change, spot, region),

        SpaceChange::Move(from_to_pair) => todo!("movement of nodes"),

        SpaceChange::Place(at, obj_type, amount) => todo!("placement of nodes"),

        SpaceChange::Delete(delete_at) => todo!("node death")
    }

}

fn node_operation(node_operation: NodeMutation, spot: TwoDimensionalCoordinate, region: &mut Region) {
    match node_operation {
        NodeMutation::ModHp(amount) => {
            todo!("change of HP and count")
        },
        NodeMutation::LoseFromInv(lose_this_stuff) => {
            todo!("lose items")
        },
        NodeMutation::AddToInv(add_this_stuff) => {
            todo!("add items to inv")
        }
    }
}