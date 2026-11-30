use std::collections::HashMap;

use crate::reality::World;
use crate::reality::spacetime::matter::Object;
use crate::reality::spacetime::space::{Direction, Destination};
use crate::reality::spacetime::items::{Item, ItemType};

use crate::reality::mental::Brain;


pub type MultipleNpcs = Vec<Npc>; // makes reading code easier
pub struct NpcInPortal(Destination, Npc); // for portals later

pub struct Npc {

    pub texture: Option<char>, // renders this emoji in 2d rendering
    brain: Brain,
    body: Object,
    facing: Direction

}

impl Npc {

}

pub enum Action {

    Attack,
    Place,
    Step,
    UseItem(Item)

}