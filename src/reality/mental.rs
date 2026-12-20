// AI choice making
use crate::reality::body_mind::Action;
use crate::reality::spacetime::space::Direction;

//todo create a garbage bot
pub struct Brain {

    chosen_action: Action,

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

    pub fn get_choice(&self) -> & Action {
        return & self.chosen_action
    }

    pub fn make_choice(&mut self) {
        todo!("AI unimplemented");
    }

}