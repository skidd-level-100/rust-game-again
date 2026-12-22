# Rust game again
*currently* building a 2D sandbox game for NPC AI, the actual learning algorithm is staying on my machine and may never be added but the code surrounding the model will be.

# Mechanics (almost all incomplete)

## Stacking Mechanic
All items/objects stack up to usize::MAX. (DONE)

all stats are multiplied by count.

For example 10 swords will do 10x the damage of one sword.
10 bricks have 10x the hp as one brick.

armor is calculated as (damage taken - armor) (limited to 0) and can only stack to 1 below the maximum possible damage (ensure you can die).

## Crafting

putting the correct items in a container will combine into a complex items (ie sword) once per tick and shoot the item one space in Direction 
    - fallback to near available space if Direction is blocked all else fails just adds it to self.

## Cycle
A set amount of ticks, this is called a cycle.

## Portals

every cycle all regions are paused and NPCs are moved between threads (Regions).

    - perhaps N ticks pass between each npc being added to let them space out

NPCs that touch portals are sent to another thread once the game completes a cycle.

## Resource aquisition

every region generates resources inside based on trends set either manually or randomly.

you cant craft resource generators for all basic resources, rarer resource generators cost more in both crafting complexity and resources.

## team_skip

this only applies to the Gate Object right now but it will allow for travel across multiple nodes in one move

Npc -> GGGGG -> 6 moves right using one tick

if gate exit is blocked by solid either:
    - add map wrapping/teleportation
    - block the move

# AI usage

I use local only AI to edit the code, I have read EVERY SINGLE LINE as if I have wrote it myself and in fact most of the code is hand written.
