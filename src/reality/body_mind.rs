use std::collections::HashMap;

use crate::reality::World;
use crate::reality::spacetime::matter::Object;
use crate::reality::spacetime::space::{Direction, Destination};
use crate::reality::spacetime::items::{Item, ItemType, Inventory};

use crate::reality::mental::Brain;


pub type MultipleNpcs = Vec<Npc>; // makes reading code easier
pub struct NpcInPortal{dest: Destination, npc: Npc} // for portals later

pub struct Npc {

    pub texture: Option<char>, // renders this emoji/char in 2d rendering
    brain: Brain,
    body: Object,
    facing: Direction,
    inventory: Inventory,

}

impl Npc {
    // todo
}

pub enum Action {

    Attack,
    Place,
    Step,
    UseItem(ItemType)

}