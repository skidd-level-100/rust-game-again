// AI choice making
use crate::reality::time::decode_action::Action;
use crate::reality::space::Direction;

//todo create a garbage bot

pub(crate) struct Brain {

    chosen_action: Action,
    item_use_amount: usize, 

}

impl Brain {
    
    pub(crate) fn new() -> Brain {
        
        Brain {
            chosen_action: Action::Move, // default move is to stay Still
            item_use_amount: 0,
        }

    }

    // sets chosen_action
    pub(crate) fn think(&mut self){
        todo!("Npcs cant choose actions yet"); 
    }

    // reads chosen_action
    pub(crate) fn get_choice(&self) -> & Action {
        & self.chosen_action
    }

}