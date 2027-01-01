// BEHOLD REALITY ITSELF

pub(crate) mod mental;
pub(crate) mod space;
pub(crate) mod time;
pub(crate) mod body_mind;

use crate::reality::space::{Region, RegionSettings, TwoDimensionalCoordinate};

// const's

pub(crate) const REGION_COUNT: usize = 32; // maximum allowed Destination (Region id)

pub(crate) const MAX_COORDINATE_ALLOWED: usize = 1024; // max coord allowed for Region axi (because hashing) and make sure it stays a power of 2 and below 65535.
pub(crate) const MAX_AREA_IN_REGION: usize = MAX_COORDINATE_ALLOWED * MAX_COORDINATE_ALLOWED;

// ---------------------------------------------------------------

pub(crate) struct World {

    pub(crate) areas: [Region; REGION_COUNT],

}


impl World {

    pub(crate) fn check_portal_output(&mut self){
        todo!("haven't implemented portal output system!");
    }

}

impl World {

    pub(crate) fn new() -> World {

        let mut world_artifact = World {

            areas: std::array::from_fn(|i| Region::new(
                RegionSettings::new(TwoDimensionalCoordinate{x:MAX_COORDINATE_ALLOWED,y:MAX_COORDINATE_ALLOWED})
            )),

        };


        world_artifact

    }

}