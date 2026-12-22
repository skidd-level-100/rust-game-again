// AI choice making
use crate::reality::body_mind::Action;
use crate::reality::space::Direction;

//todo create a garbage bot

pub struct Brain {

    chosen_action: Action,

}

impl Brain {
    
    pub fn new() -> Brain {
        
        return Brain {
            chosen_action: Action::Step(Direction::Still), // default move is to stay Still
        }

    }

    // sets chosen_action
    pub fn think(&mut self){
        todo!("Npcs cant choose actions yet"); 
    }

    // reads chosen_action
    pub fn get_choice(&self) -> & Action {
        return & self.chosen_action
    }

}