use crate::reality::World;
use crate::reality::{REGION_DIMENSIONS, TOTAL_SPACE_PER_REGION, AREA_COUNT};
use crate::reality::space::{NpcOrObject, TwoDimensionalCoordinate};

#[test]
fn test_world_exists() {
    let world = World::get_test_world();

    // 2. check every cell is blank using 2D coordinates conversion
    for area_index in 0..AREA_COUNT {
        let area = &world.areas[area_index];
            // loop through all possible coordinates
            for space_index_x in 0..REGION_DIMENSIONS {
                for space_index_y in 0..REGION_DIMENSIONS {
                    let checkme = area.get_entityid_at_2dim(
                        TwoDimensionalCoordinate::new(space_index_x, space_index_y)
                    );
                    assert!(checkme.r#type == NpcOrObject::Blank);
                    assert!(checkme.r#type != NpcOrObject::Object);
                    assert!(checkme.r#type != NpcOrObject::Npc);
                    assert_eq!(checkme.index, 0);
                }
        }
        
        // 2. check every cell is blank using pure 1D coords
        for space_index in 0..TOTAL_SPACE_PER_REGION {
            let checkme = area.get_entityid_at_1dim(space_index);
            assert!(checkme.r#type == NpcOrObject::Blank);
            assert!(checkme.r#type != NpcOrObject::Object);
            assert!(checkme.r#type != NpcOrObject::Npc);
            assert_eq!(checkme.index, 0);
        }
    }
    
}

// make sure I'm not nuts
#[test]
#[should_panic]
fn test_world_index_panic () {
    
    let world = World::get_test_world();
    world.areas[0].get_entityid_at_1dim(TOTAL_SPACE_PER_REGION);

}
