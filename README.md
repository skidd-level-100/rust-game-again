# Rust game again

A 2D simulation game built in Rust focused on NPC AI. The actual
learning algorithm lives on my machine and may never be added, but the code
surrounding the model will be.

This project is early-stage. Most mechanics are stubbed with `todo!()` macros,
but the core systems (stacking, placement rules, and action validation) are
implemented and covered by unit tests.

## Mechanics (almost all incomplete)

### Stacking (DONE)
All items/objects stack up to `usize::MAX`.

All stats are multiplied by count. For example:
- 10 swords deal 10x the damage of one sword.
- 10 bricks have 10x the HP of one brick.

### Crafting (unimplemented)
Putting the correct items in a container combines them into a complex item
(ie. a sword), once per tick, and shoots the item one space in the containers facing `Direction`.
- Fallback: to the near available space if `Direction` is blocked.
- Last resort: add the item to the container itself.

### Cycle (unimplemented, need to learn threading)
A set amount of ticks when all threads execpt the main thread stop to move data around; this is called a cycle.

### Portals (unimplemented)
Every cycle, all regions are paused and NPCs are moved between threads
(Regions). NPCs that touch portals are sent to another thread once the game
completes a cycle. Perhaps N ticks pass between each NPC being added to let
them space out from each other in the region.

### Resource acquisition (unimplemented)
Every region generates resources inside based on trends set either manually or
randomly. You can craft resource generators for all basic resources; rarer
resource generators cost more in both crafting complexity and resources.

### team_skip (unimplemented)
Currently only applies to the Gate object, but it will allow travel across
multiple nodes in one move: `Npc -> (five gates in a row) -> 6 moves right using one tick`.

If a gate exit is blocked by solid, either:
- add map wrapping/teleportation, or
- block the move.

## Project structure

- `src/reality.rs` — defines `World` and its `Region`s. Constants:
  `REGION_COUNT = 32` and `MAX_COORDINATE_ALLOWED = 1024` (power of 2 so the
  packed coordinate hashing works fast).
- `src/reality/space.rs` — spatial core: `TwoDimensionalCoordinate`,
  `Direction`, `Region` (a `FxHashMap` of `NpcOrObject`), and the portal
  thread system (`NpcPortalWait`).
- `src/reality/space/matter.rs` — object types: Brick, Gate, Spike,
  MovingSpike, Portal, Container, and Body.
- `src/reality/space/items.rs` — item metadata (`ItemType`) and `Inventory`
  as a fixed `[Item; 6]` array. Stacks saturate at `usize::MAX`.
- `src/reality/body_mind.rs` — `Npc` (texture, brain, body, inventory) and
  `Action` enum.
- `src/reality/mental.rs` — NPC decision making (`Brain`); `think()` is not
  implemented yet.
- `src/reality/time.rs` and `time/basic_rules.rs` — per-tick game rules,
  including `physically_possible()` which validates move, item-use, and drop
  actions.
- `src/reality/time/space_mutation.rs` — `apply_placement()` and
  `put_container()`, the operations that mutate space each tick.
- `src/tests/` — unit tests for inventory stacking and the time rules. All 8
  tests currently pass.

## Current state

The foundation is solid: inventory management, world creation, placement, and
move/item/drop validation are implemented and tested. What's missing: the
game loop (`tick()`), NPC AI (`think()`), portals, crafting output, death, resource generation/generators and unit tests for space mutation.

## AI usage

I use local-only AI to edit the code. I have read every single line as if I
had written it myself, and in fact most of the code is hand written.
this readme is mostly AI but ive just ripped through from line 1 to the end making changes and reading it all.
since the project is so mutable(if you will hehe) I dont want to re-write the readme after every refactor so i have the LLM do it and then read it iver and change it.