use crate::reality::space::{RegionSettings, TwoDimensionalCoordinate, Direction};
use crate::reality::MAX_COORDINATE_ALLOWED;

use crate::reality::space::matter::{Object, ObjectType};
use crate::reality::space::items::Inventory;

#[test]
#[should_panic(expected = "Region is to big in order for hashing to work fast.")]
fn region_settings_size_panic (){
    let settings = RegionSettings::new(
        TwoDimensionalCoordinate {x: MAX_COORDINATE_ALLOWED * 2, y: MAX_COORDINATE_ALLOWED * 2} // bounds
    );
}

#[test]
#[should_panic(expected = "please use Object::new_moving_spike() function instead")]
fn fail_new_boring_moving_spike () {
    Object::new_boring(ObjectType::MovingSpike);
}

#[test]
fn shift_tests(){
    let mut test_coord = TwoDimensionalCoordinate {x: 69, y: 420};
    
    test_coord.shift(&Direction::NegX);
    assert_eq!(test_coord.x, 68, "Direction::NegX should shift coord - 1 X");
    test_coord.shift(&Direction::PosX);
    assert_eq!(test_coord.x, 69, "Direction::PosX should shift coord + 1 X");


    test_coord.shift(&Direction::NegY);
    assert_eq!(test_coord.y, 419, "Direction::NegY should shift coord - 1 Y");
    test_coord.shift(&Direction::PosY);
    assert_eq!(test_coord.y, 420, "Direction::NegY should shift coord + 1 Y");



    let pretended_shift_coord = test_coord.pretend_shift(&Direction::PosX); // pretend shift uses shift(&) for application but it gives you a clone instead, so thats all im testing here.
        
    assert_eq!(test_coord.y, 420, "pretend_shift changed original coord Y");
    assert_eq!(test_coord.x, 69, "pretend_shift changed original coord X");
    assert_eq!(pretended_shift_coord.x, 70, "pretend_shift_failed");

}