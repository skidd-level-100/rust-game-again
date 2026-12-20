// AI choice making
use crate::reality::body_mind::Action;
use crate::reality::spacetime::space::Direction;

//todo create a garbage bot
pub struct Brain {

    pub chosen_action: Action,

}

impl Brain {
    
    pub fn think(&mut self){
        todo!("Npcs cant choose actions yet"); 
    }

    pub fn new() -> Brain {
        
        return Brain {
            chosen_action: Action::Step(Direction::Still),
        }

    }

}