# Basic Game Rust 2

A 2D simulation game project written in Rust, focused on NPC AI. The actual
learning algorithm may live my machine will never be added,
but the surrounding game code is.

The project is early-stage. `main()` is a `todo!()`, and the game loop, NPC
AI, portals, crafting, death, and resource generation are stubbed. The core
systems (inventory management, placement rules, world creation, action
validation) are implemented and covered by unit tests.

## What's done vs. what's stubbed

Implemented and unit-tested:
- Inventory: adding/removing items with saturating counts, item lookup,
  checking whether an inventory has enough of an item, merging inventories.
- Object creation: constructors for every object type, including dedicated
  constructors for the ones the generic constructor can't handle.
- Placement: placing items from an inventory into a region, and dropping
  an inventory into a container.
- Action validation: checking whether Move / UseItem / Drop actions are
  physically possible at a given space.
- Region creation and world creation, coordinate shifting, bounds checking.

Stubbed (`todo!()`):
- The game tick (`tick()`).
- NPC decision making (`think()`).
- Portal input/output (`check_portal_input()`, `check_portal_output()`).
- Death cleanup (`delete_dead()`).
- Crafting, cycles (threading), resource acquisition/generators, and
  `team_skip` behavior.

## Mechanics summary

- **Inventory**: a fixed-size array of optional items indexed by item type,
  with saturating arithmetic so counts never overflow or underflow. Stats are
  scaled by count (e.g. a stack of bricks has proportionally more health).
  Only Brick, Gate, and Spike map to object types; other items panic when
  used for placement.
- **Objects**: bricks, gates, spikes, moving spikes, portals (which carry a
  destination region), containers (which carry an inventory), and bodies.
  Each has properties like facing, health, team, count, and whether it's
  whackable.
- **Placement rules**: Move is blocked only by solid objects; UseItem with a
  sword whacks everything except portals and containers and blackholes; Drop works only on
  containers, BlackHoles or empty space. All covered by tests.

## Planned mechanic: BlackHole formation and decay

- When two very powerful moving spikes collide head on, a BlackHole is
  formed in that space.
- The BlackHole starts with 1000 base HP (already implemented in
  `new_boring()`) and decays at 10% of its CURRENT HP per tick — once below 500 hp it will vanish
  the decay will be handled in the future `tick()` implementation.
- You can feed items into the BlackHole (UseItem, and Drop a container,
  both turn into health — both already implemented and tested in
  `space_mutation.rs` and covered by tests). If you feed it enough health
  to offset/overshoot the decay, it stabilizes and turns into a portal.
- A small algorithm will convert the extra HP (the health beyond what is
  needed to stabilize) into the portal's Destination region id.

The existing code already supports the pieces of this mechanic:

- `ObjectType::BlackHole` exists and its constructor gives it 1000 health,
  `skip_tick: false`, and `whackable: false` (so it acts every tick and
  can't be whacked, which fits a decaying hazard).
- `can_move_into_object`, `can_drop_on_object`, and `can_use_item_on_object`
  all accept BlackHoles (you can move into it, drop into it, and feed items
  into it), while `can_whack_object_with_sword` rejects it.
- `apply_placement_from_inv` converts fed items into health for a
  BlackHole instead of adding count, and `put_container` converts a
  dropped inventory's total item count into health. Both are unit-tested.
- What is NOT written yet: the moving-spike collision detection that forms
  the BlackHole, the decay, the stable-portal conversion, and the
  extra-HP-to-Destination algorithm. These belong to `tick()`, the portal
  input/output stubs, and `delete_dead()` — all currently `todo!()`.

## Project structure

- `Cargo.toml` — the current build file (depends only on `rustc-hash`).
- `CargoFuture.toml` — a planned future build file that would add `rand` and
  `termion`.
- `llm_read_proj.sh` — a script that dumps the entire project (including
  this README) so an LLM can read it in one pass.

- `src/main.rs` — the entry point; currently a `todo!()`. Declares the test
  module and the `reality` module.

- `src/reality.rs` — the world module. Defines the `World` struct (a vector
  of regions), the world constructor that builds all regions, the constants
  governing region count and coordinate limits, and a stubbed portal output
  function.

- `src/reality/space.rs` — Defines coordinates, directions,
  the enum for whether a space holds an object or an NPC, the
  `Region` struct (a hash map of all nodes plus settings and portal buffers),
  region settings with bounds/count getters, and stubbed portal input and
  death-cleanup functions. Coordinate functions exist for shifting, cloning
  a shifted coordinate, bounds checking, and hashing.

- `src/reality/space/matter.rs` — object types and the `Object` struct with
  its properties. Includes constructors for simple objects, a dedicated
  moving-spike constructor, count mutators, and getters.

- `src/reality/space/items.rs` — item types, item metadata, and the
  `Inventory` struct. Includes the item-to-object type mapping function,
  item constructors and count getters, and inventory functions for adding,
  removing, looking up, checking if you have N items, and merging Inventory's.

- `src/reality/body_mind.rs` — the NPC module. Defines the `Npc` struct (with
  a texture, brain, body, and inventory), the NPC constructor that spawns it
  with a sword, a facing mutator, and the `Action` enum (Move, UseItem, Drop).

- `src/reality/mental.rs` — NPC decision making. Defines the `Brain` struct,
  the brain constructor, a getter that reads the currently chosen action, and
  a stubbed `think()` that will set the choice.

- `src/reality/time.rs` — the game-loop module declaration. Contains a
  stubbed `tick()` function; the planned rule is that actions execute in
  coordinate order, closer to (0,0) means sooner in the tick loop.

- `src/reality/time/basic_rules/` — per-tick game rules. `mod.rs` exposes the
  `physically_possible()` function that validates an action at a location.
  `large_questions.rs` contains the broad rule functions (`can_move`,
  `can_use_item`, `can_container`) that decide whether an action works on a
  given space. `small_questions.rs` contains the fine-grained rule functions
  for sword whacking, item usage on NPCs/objects/empty space, dropping on
  containers, and moving into objects. BlackHoles are whack-proof, can be
  fed with items, accept drops, and accept moves (interactions).

- `src/reality/time/space_mutation.rs` — the operations that actually mutate
  space. `apply_placement_from_inv()` takes items out of an inventory and
  places them into a region; on a BlackHole it converts the amount into
  health instead of count. `put_container()` drops an inventory into a
  container or merges it into an existing one; on a BlackHole it converts
  the whole inventory's item total into health.

- `src/tests/` — unit tests. `mod.rs` declares all test modules plus the
  shared test-support module. `constructors_for_tests.rs` builds a test
  world and the standard object/location pairs used across tests, including
  the "goofy" test locations. `basic_time_rules_test.rs` tests move, drop,
  and item-use validation. `inventory_test.rs` tests item addition,
  subtraction, and inventory merging. `space_mutation_test.rs` tests
  container placement and inventory-based placement, including panic cases
  and the BlackHole health math (base health + fed amount = health).
  `space_test.rs` tests region settings bounds panicking, the moving-spike
  constructor requirement, and coordinate shifting. `npc_tests.rs` is empty
  for now since NPCs don't do much yet.

## Current state

The foundation is solid: inventory management, world/region creation,
placement, container dropping, and move/item/drop validation are implemented
with unit test coverage. The BlackHole object is implemented correctly
across construction, validation rules, both mutation paths (item feed and
container drop), and test coverage — all 16 unit tests pass. Missing: the
game loop (including the BlackHole decay and collision formation), NPC AI,
portal input/output, the extra-HP-to-Destination algorithm, crafting, death
cleanup, resource generation, `team_skip`, and NPC tests.

## AI usage

Local-only AI is used to edit the code. Most of the code is hand-written,
but this README is largely AI-written: `llm_read_proj.sh` dumps the whole
project for an LLM, and I read the result and apply fixes to the README by
hand rather than re-writing it after every refactor.