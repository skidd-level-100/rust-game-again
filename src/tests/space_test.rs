use crate::reality::space::{RegionSettings, TwoDimensionalCoordinate};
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
