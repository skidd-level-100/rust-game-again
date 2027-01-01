use crate::reality::space::{Region, TwoDimensionalCoordinate};
use crate::reality::space::items::{Items};


pub(crate) enum SpaceChange {
    Delete,
    Place,
    Move,
    NodeMod(NodeMutation, TwoDimensionalCoordinate)
}

pub(crate) type SpaceChangeSet = Vec<SpaceChange>;

pub(crate) enum NodeMutation {

    // Hp will also handle count
    LoseHp(usize),
    AddHp(usize),

    LoseFromInv(Items),
    AddToInv(Items)

}

pub(crate) fn apply_space_changes(changes: Vec<SpaceChange>, region: &mut Region){

    todo!()

}