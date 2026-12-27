# Rust game again

A 2D simulation game built in Rust focused on NPC AI. The actual
learning algorithm lives on my machine and may never be added, but the code
surrounding the model will be.

This project is early-stage. `main()` is a `todo!()` macro, and most of the
game loop mechanics (NPC AI, the game tick, portals) are stubbed. But the core
systems (stacking/inventory management, placement rules, world creation, and
action validation) are implemented and covered by unit tests.

## Mechanics (almost all incomplete)

### Stacking / Inventory (DONE)
Inventory items and object counts stack using saturating_sub() and add up to
`usize::MAX`. `Inventory::add_item()`, `lose_item()`, `has_enough()`, and
`consume_inv()` all handle overflows/underflows correctly, and `Npc::make_inv_from_self()` <- (needs unit test)
uses `has_enough()` to split items out of an NPC's inventory.

All stats are multiplied by count. For example:
- 10 swords deal 10x the damage of one sword.
- 10 bricks have 10x the HP of one brick (each brick's `base_health` is 10).

Inventory is a fixed `[Option<Item>; 6]` array indexed by `ItemType as usize`
for the 6 item types: `Bow`, `Sword`, `Armor`, `Brick`, `Gate`, `Spike`.
(`ITEM_COUNT = 6` is hardcoded because `mem::variant_count()` isn't stable for
consts yet.) Note: only `Brick`, `Gate`, and `Spike` have object mappings via
`ItemType::to_object_type()`; trying to place `Bow`, `Sword`, or `Armor` panics
with "item object mis-match".

### Objects (DONE)
`Object` carries `facing`, `skip_tick`, `health`/`base_health`, `team`,
`count`, `location`, `team_skip`, `r#type` (public on purpose because of the
borrowing hack in `space_mutation.rs`), `item_type`, and `whackable`.
Constructor stats: Brick (10 HP), Gate (5 HP, `team_skip: false`), Body
(20 HP, team 1, `facing: Still`, not whackable-in-sense), Spike (5 HP,
whackable). `new_moving_spike()` and `new_container()` panic-free dedicated
constructors for the variants that `new_boring()` panics on.

### Placement (DONE)
`apply_placement_from_inv()` places items from an inventory into a region:
empty space gets a new object with `count = amount`, a matching existing
object grows its count, then consumes the items.
`put_container()` drops an inventory into empty space or merges it into an
existing container via `consume_inv()`. Both are unit-tested
(`src/tests/space_mutation_test.rs`).

### Action validation (DONE)
`physically_possible()` validates Move / UseItem / Drop actions per space:
- Move: blocked only by `Brick` and `Body`; you can "move into" spikes,
  gates, moving spikes, containers, and portals but will end up interacting with
  them (damage, teleport, pickup) instead of moving.
- UseItem: `Sword` whacks everything except portals and containers;
- Drop: containers only.
All of this is covered by `src/tests/basic_time_rules_test.rs`.

### Crafting (unimplemented)
Putting the correct items in a container combines them into a complex item
(ie. a sword), once per tick, and shoots the item one space in the containers
facing `Direction`.
- Fallback: to the near available space if `Direction` is blocked.
- Last resort: add the item to the container itself.

### Cycle (unimplemented, need to learn threading)
A set amount of ticks when all threads except the main thread stop to move
data around; this is called a cycle.

### Portals (unimplemented)
The scaffolding exists (`NpcInPortal`, `NpcPortalWait`, `World::check_portal_output()`,
`Region::check_portal_input()` — all `todo!()`), but every cycle, all regions
are paused and NPCs are moved between threads (Regions). NPCs that touch
portals are sent to another thread once the game completes a cycle. Perhaps
N ticks pass between each NPC being added to let them space out from each
other in the region.

### Resource acquisition (unimplemented)
Every region generates resources inside based on trends set either manually
or randomly. You can craft resource generators for all basic resources; rarer
resource generators cost more in both crafting complexity and resources.

### team_skip (unimplemented)
`Object.team` and `Object.team_skip` exist ("can't damage own team", own
team can teleport through the object), but currently only applies to the Gate
object conceptually. It will allow travel across multiple nodes in one move:
`Npc -> (five gates in a row) -> 6 moves using one tick`.

If a gate exit is blocked by solid, either:
- add map wrapping/teleportation, or
- block the move.

### Death (unimplemented)
`Region::delete_dead()` scans for dead objects/entities but is `todo!()`;
"nothing can die yet!".

## Project structure

- `Cargo.toml` — current build: only depends on `rustc-hash`.
- `CargoFuture.toml` — the planned future build: would add `rand` and `termion`.
- `llm_read_proj.sh` — script that dumps the whole project (including this README) so an LLM can read it in one pass.
- `src/main.rs` — entry point; currently a `todo!()`. Declares `mod tests` (cfg(test)) and `mod reality`.
- `src/reality.rs` — defines `World` (`areas: Vec<Region>`) and `World::new()`. Constants: `REGION_COUNT = 32` (max valid `Destination`) and `MAX_COORDINATE_ALLOWED = 1024` (power of 2 so the packed coordinate hashing works fast and stays under 65535); `MAX_AREA_IN_REGION = 1024 * 1024`.
- `src/reality/space.rs` — spatial core: `TwoDimensionalCoordinate` (packed `(x << 16) | y` hashing), `Direction`, `NpcOrObject`, `Region` (an `FxHashMap` `AllNodes` plus `RegionSettings` and the portal thread buffers `NpcPortalWait` / `MultipleNpcs`), and `RegionSettings::in_bounds()` OOB check which panics if bounds exceed `MAX_COORDINATE_ALLOWED`.
- `src/reality/space/matter.rs` — object types: Brick, Gate, Spike, MovingSpike, Portal(Destination), Container(Inventory), and Body; plus `Object` and its constructors/mutators.
- `src/reality/space/items.rs` — item types (`ItemType`), `Item` metadata, `Inventory` as a fixed `[Option<Item>; ITEM_COUNT]` array. Counts saturate at `usize::MAX`.
- `src/reality/body_mind.rs` — `Npc` (texture char, `Brain`, `body`, `Inventory`; `Npc::new()` spawns with a sword) and the `Action` enum (`Move`, `UseItem(ItemType)` — also used for interaction, `Drop(Inventory)`).
- `src/reality/mental.rs` — NPC decision making (`Brain`); `get_choice()` works, but `think()` is `todo!()` ("NPCs can't choose actions yet"). Default choice is `Action::Move`.
- `src/reality/time.rs` — game-loop module declaration; `tick()` is `todo!()`. Plan: action priority sorted by coordinates, closer to (0,0) means sooner execution.
- `src/reality/time/basic_rules/` — per-tick game rules: `mod.rs` with `physically_possible()`, `large_questions.rs` (`can_move`, `can_use_item`, `can_container`) and `small_questions.rs` (`can_whack_object_with_sword`, `can_use_item_on_npc`, `can_use_item_on_object`, `can_use_item_on_none`, `can_drop_on_object`, `can_move_into_object`).
- `src/reality/time/space_mutation.rs` — `apply_placement_from_inv()` and `put_container()`, the operations that mutate space.
- `src/tests/` — unit tests: `mod.rs`, `constructors_for_tests.rs` (the shared test world builder with `get_test_set()` and `GOOFY_LOCATIONS`), `basic_time_rules_test.rs`, `inventory_test.rs`, `space_mutation_test.rs`, and `npc_tests.rs` (empty — "NPCs don't do much right now").

## Current state

The foundation is solid: inventory management,
world creation, placement, container dropping, move/item/drop validation, and
unit tests for the time rules, inventory, and most space mutation operations are implemented.
What's missing: the game loop (`tick()`), NPC AI (`think()`), portal
input/output (`check_portal_input()`/`check_portal_output()`), crafting
output, death (`delete_dead()`), resource generation/generators, `team_skip`,
and NPC tests.

## AI usage

I use local-only AI to edit the code. I have read every single line as if I
had written it myself, and in fact most of the code is hand written.
This README is mostly AI-written, but I read to the end,
making changes as I go. Since the project is so mutable, I don't want to
re-write the README after every refactor, so I have `llm_read_proj.sh` dump
the whole project for an LLM, then I read the README myself and fix it.