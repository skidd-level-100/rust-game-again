use crate::tests::constructors_for_tests::{get_test_set, GOOFY_LOCATIONS, GoofyThings};

use crate::reality::{MAX_COORDINATE_ALLOWED};
use crate::reality::time::space_mutation::{apply_placement_from_inv, put_container};

use crate::reality::space::matter::{Object, ObjectType};
use crate::reality::space::items::{ItemType, Inventory, Item};
use crate::reality::space::{NpcOrObject, TwoDimensionalCoordinate, Region, RegionSettings};

use crate::reality::body_mind::Npc;
use crate::reality::body_mind::Action;



struct PutContainerHelperArgs {
    item_type: ItemType,
    count_in_inventory: usize,
    count_check: usize,
    place_at: TwoDimensionalCoordinate,
    should_work: bool,
}

impl Default for PutContainerHelperArgs {
    fn default() -> PutContainerHelperArgs {
            PutContainerHelperArgs {
            item_type: ItemType::Brick,
            count_in_inventory: 69,
            count_check: 69,
            should_work: true,
            place_at: TwoDimensionalCoordinate {x:9999999999, y:9999999999999}
        }
    }
}

fn put_container_helper(fnargs: PutContainerHelperArgs, region: &mut Region){

    let mut test_inv = Inventory::new();
    test_inv.add_item(fnargs.item_type, fnargs.count_in_inventory);

    let did_apply = put_container(test_inv, &fnargs.place_at, region);
    assert_eq!(fnargs.should_work, did_apply, "didnt apply properly");

    let space_mutation_test = region.get_pos_ro(&fnargs.place_at);

    // is did_apply a liar? if lair panic!
    match space_mutation_test {
        None => assert!(!did_apply, "claimed that it applied but the space is empty."),
        Some(NpcOrObject::Npc(_)) => assert!(!did_apply),
        Some(NpcOrObject::Object(obj)) => {

            let obj_type = obj.r#type;
            match obj_type {

                ObjectType::Container(inv) => {

                    let got_item_count = Item::get_count_from_option(inv.get(fnargs.item_type));

                    assert!(got_item_count == fnargs.count_check, "incorrect count set");
                },
                ObjectType::BlackHole => {

                    assert_eq!((obj.get_health() as usize), (obj.get_base_health() as usize) + test_inv.count_total_items(), "Black hole health didnt add correctly.");
                }
                _ => assert!(!did_apply)

            }
        }
    }
}

#[test]
fn put_container_test (){
    /* 
            pub fn put_container(
            inv: Inventory,
            location: &TwoDimensionalCoordinate,
            region: &mut Region
        ) -> bool // did it apply?

    */
    // test world, the object loop borrows areas[0] of same world.
    let (mut test_world, obj_cord_pairs) = get_test_set();
    let mut container_region = &mut test_world.areas[1];

    let brick_loc = TwoDimensionalCoordinate {x:69, y:69};

    // add container to container test
    put_container_helper(PutContainerHelperArgs {
        item_type: ItemType::Brick,
        place_at: brick_loc.clone(),
        ..PutContainerHelperArgs::default()
    }, container_region);


    put_container_helper(PutContainerHelperArgs {
        item_type: ItemType::Brick,
        place_at: brick_loc.clone(),
        should_work: true,
        count_check: 138, // added 69 to 69
        ..PutContainerHelperArgs::default()
    }, container_region);


// loop over nodes that are not empty

    let object_region = &mut test_world.areas[0];

    // loop every entry and check the put rule for each object type
    for (obj_type, coords) in obj_cord_pairs.iter() {

        match obj_type {
            
            ObjectType::Container(inv) => {

                put_container_helper(PutContainerHelperArgs {
                    item_type: ItemType::Brick,
                    place_at: coords.clone(),
                    ..PutContainerHelperArgs::default()
                }, object_region);

            }
            ObjectType::BlackHole => { // BlackHoles CAN accept a dropped inventory: item total becomes health
                put_container_helper(PutContainerHelperArgs {
                    item_type: ItemType::Brick,
                    place_at: coords.clone(),
                    should_work: true,
                    ..PutContainerHelperArgs::default()
                }, object_region);
            }
            _ => { // should only be able to place container onto container

                put_container_helper(PutContainerHelperArgs {
                    item_type: ItemType::Brick,
                    place_at: coords.clone(),
                    should_work: false,
                    ..PutContainerHelperArgs::default()
                }, object_region);

            }

        }
}

    // Goofy things testing
    for (goofy_thing, coords) in GOOFY_LOCATIONS.iter() {
        match goofy_thing {
            GoofyThings::Npc | GoofyThings::OutOfBounds => {
                put_container_helper(PutContainerHelperArgs {
                    item_type: ItemType::Brick,
                    place_at: coords.clone(),
                    should_work: false,
                    ..PutContainerHelperArgs::default()
                }, object_region);
            }, 
            GoofyThings::EmptySpace => { // sould pnly be able to place onto None
                put_container_helper(PutContainerHelperArgs {
                    item_type: ItemType::Brick,
                    place_at: coords.clone(),
                    should_work: true,
                    ..PutContainerHelperArgs::default()
                }, object_region);
            }
        }
    }

}

#[test]
fn apply_goofy_placement_from_inv_test() {
    // get_test_set() stuffs the GOOFY_LOCATIONS into areas[0]
    let (mut test_world, _) = get_test_set();
    let mut selected_region = &mut test_world.areas[0];

    let brick_amount = 69;
    let gate_amount  = 420;

    let mut inv = Inventory::new();
    inv.add_item(ItemType::Brick, brick_amount);  // enough for ONE goofy brick placements
    inv.add_item(ItemType::Gate,  gate_amount);     // enough for ONE goofy gate placement

    // loop over every GoofyThing, one mutation per location
    for (goofy_thing, coords) in GOOFY_LOCATIONS.iter() {

        // pick item + amount + expected result based on the goofy thing
        let (item_type, amount, expect_apply) = match goofy_thing {
            GoofyThings::Npc          => (ItemType::Brick, brick_amount, false), // npc space: no placement
            GoofyThings::OutOfBounds  => (ItemType::Gate,  gate_amount,  false), // out of bounds: set_node fails
            GoofyThings::EmptySpace   => (ItemType::Brick, brick_amount, true),  // empty space: works
        };

        let did_apply = apply_placement_from_inv(
            &mut inv,
            amount,
            item_type,
            coords,
            selected_region,
        );

        assert_eq!(
            did_apply,
            expect_apply,
            "apply_placement_from_inv lied about a {:?} location",
            goofy_thing
        );

        // verify the space was NOT mutated wrongly: it must stay in its original state
        let space = selected_region.get_pos_ro(coords);

        match (goofy_thing, space) {
            (GoofyThings::Npc, Some(NpcOrObject::Npc(_))) => {},                 // npc untouched, good
            (GoofyThings::OutOfBounds, None) => {},                               // nothing there, good
            (GoofyThings::EmptySpace, Some(NpcOrObject::Object(obj))) => {
                assert_eq!(obj.r#type, ObjectType::Brick, "a {:?} space got a wrong object type", goofy_thing);
                assert_eq!(obj.get_count(), brick_amount, "a {:?} space got the wrong count", goofy_thing);
            }
            _ => panic!("apply_placement_from_inv mutated a {:?} space wrongly", goofy_thing),
        }
    }

    // inventory bookkeeping after the loop: every item was consumed exactly as placed
    assert_eq!(Item::get_count_from_option(inv.get(ItemType::Brick)), 0);
    assert_eq!(Item::get_count_from_option(inv.get(ItemType::Gate)),  420); // the empty space turned to brick so gate did not apply

    // gud nuff
}

#[test]
fn apply_normal_object_placement_from_inv_test() {
    /*
        pub fn apply_placement_from_inv(...) -> bool { // did it apply?
    */

    let (mut test_world, obj_cord_pairs) = get_test_set();
    let mut selected_region = &mut test_world.areas[0];

    let mut inv = Inventory::new();
    inv.add_item(ItemType::Brick, 69);   // enough for ONE brick placement
    inv.add_item(ItemType::Gate,  420);  // enough for ONE gate placement
    inv.add_item(ItemType::Spike, 512);  // enough for ONE spike placement and ONE BlackHole placement

    // loop over every normal object: place its matching item, expect success ONLY on a match
    for (obj_type, coords) in obj_cord_pairs.iter() {

        // pick item + amount + expected result based on the object type.
        // NOTE: item_type must be Brick/Gate/Spike or the function panics on INVALID item,
        // so Body/Portal/Container/MovingSpike all get a "decoy" item that mismatches.
        let (item_type, amount, expect_apply) = match obj_type {
            ObjectType::Brick  => (ItemType::Brick, 69,  true),  // matching: works
            ObjectType::Gate   => (ItemType::Gate,  420, true),  // matching: works
            ObjectType::Spike  => (ItemType::Spike, 256, true),  // matching: works
            ObjectType::Container(_) => (ItemType::Brick, 69,  false), // no item mapping, mismatch
            ObjectType::Body   => (ItemType::Brick, 69,  false), // Body != Brick, mismatch
            ObjectType::Portal(_) => (ItemType::Brick, 69,  false), // Portal != Brick, mismatch
            ObjectType::MovingSpike => (ItemType::Spike, 256, false), // MovingSpike != Spike, mismatch
            ObjectType::BlackHole => (ItemType::Spike, 256, true), // you can place into BlackHole.
        };

        let did_apply = apply_placement_from_inv(
            &mut inv, amount, item_type, coords, selected_region,
        );

        assert_eq!(
            did_apply, expect_apply,
            "apply_placement_from_inv lied about a {:?} object", obj_type
        );

        // verify the space was mutated correctly: count grew by amount ONLY when applied
        let space = selected_region.get_pos_ro(coords);
        match space {
            Some(NpcOrObject::Object(obj)) => {
                let obj_count = obj.get_count();
                if (expect_apply) {

                    if (obj.r#type == ObjectType::BlackHole){
                        assert_eq!(amount + (obj.get_base_health() as usize), (obj.get_health() as usize), "BlackHole did not gain correct health.");
                    } else {
                        assert_eq!(obj_count, amount + 1, "a matching object did not grow its count"); // plus one because object already exists at 1 count
                    }
                } else {
                    assert_eq!(obj_count, 1, "a mismatched object changed its count anyway");
                }
            }
            _ => panic!("apply_placement_from_inv found no object at a normal location"),
        }
    }

    // inventory bookkeeping after the loop: each matching placement consumed its item,
    // each mismatched placement consumed NOTHING.
    assert_eq!(Item::get_count_from_option(inv.get(ItemType::Brick)), 0 );  // 69 - 69 on the brick object
    assert_eq!(Item::get_count_from_option(inv.get(ItemType::Gate)), 0);   // 420 - 420 on the gate object
    assert_eq!(Item::get_count_from_option(inv.get(ItemType::Spike)), 0 ); // 256 - 256 on the spike object

    // gud nuff
}


fn will_panic_trustmebro(placed_item: ItemType){
    let (mut test_world, obj_cord_pairs) = get_test_set();
    let mut selected_region = &mut test_world.areas[1];
    let place_at = TwoDimensionalCoordinate {x: 69, y: 420};

    let mut inv_enough = Inventory::new();
    inv_enough.add_item(ItemType::Brick, usize::MAX);
    inv_enough.add_item(ItemType::Gate, usize::MAX);
    inv_enough.add_item(placed_item, usize::MAX);

    // should not apply placement
    let place_amount = 69;
    let did_apply = apply_placement_from_inv(
        &mut inv_enough,
        place_amount,
        placed_item,
        &place_at,
        selected_region,
    );

}

#[test]
#[should_panic(expected = "item object mis-match")]
fn apply_placement_from_inv_test_panic_bow() {
    will_panic_trustmebro(ItemType::Bow);
}

#[test]
#[should_panic(expected = "item object mis-match")]
fn apply_placement_from_inv_test_panic_sword() {
    will_panic_trustmebro(ItemType::Sword);
}

#[test]
#[should_panic(expected = "item object mis-match")]
fn apply_placement_from_inv_test_panic_armor() {
    will_panic_trustmebro(ItemType::Armor);
}

#[test]
fn move_test(){
    /*
        NOTE:

            this test does not test for invalid placement use physically_possible() to check if you can do an action before you take it.
    */
    let (mut test_world, obj_cord_pairs) = get_test_set();
    let mut selected_region = &mut test_world.areas[1];

    let test_obj = NpcOrObject::Object(
        Box::new(
            Object::new_boring(ObjectType::Brick)
        )
    );

    let from = TwoDimensionalCoordinate {x: 69, y: 69};
    let to = TwoDimensionalCoordinate {x: 420, y: 420};

    selected_region.set_node(&from, test_obj);

    selected_region.move_node_unsafe(&from, &to);

    let moved_obj = selected_region.get_pos_ro(&to);

    match moved_obj {
        Some(NpcOrObject::Object(obj)) => {

            assert_eq!(obj.r#type, ObjectType::Brick, "Object should be brick")

        },
        _ => panic!("move did not apply correctly!")
    } 

}