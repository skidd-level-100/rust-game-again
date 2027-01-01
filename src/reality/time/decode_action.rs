use crate::reality::space::TwoDimensionalCoordinate;
use crate::reality::time::space_mutation::{SpaceChange, SpaceChangeSet};
use crate::reality::Region;

use crate::reality::space::items::{Inventory, Items, ItemType};

pub(crate) enum Action {

    Move, // also used for interaction (picking up container/ taking damage from spike)
    UseItem(ItemType), // use sword to attack, use block to place
    Drop(Inventory),

}

pub(crate) struct CompleteAction<'a> {

    action: Action,
    from: &'a TwoDimensionalCoordinate,
    to: &'a TwoDimensionalCoordinate,

}

pub(crate) type CompleteActionSet<'a> = Vec<CompleteAction <'a> >;

pub(crate) fn decode (region: &Region, complete_actions: CompleteActionSet ) -> SpaceChangeSet {

    todo!()

}