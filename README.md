# Rust game again
*currently* building a 2D sandbox game for NPC AI, the actual learning algorithm is staying on my machine and may never be added but the code surrounding the model will be.

# Mechanics (almost all incomplete)

## Stacking Mechanic
All items/objects stack up to a HUGE number (to be decided).

all stats are multiplied by count.

For example 10 swords will do 10x the damage of one sword.
10 bricks have 10x the hp as one brick.

armor is calculated as (damage taken - armor) (limited to 0) and can only stack to 1 below the maximum possible damage (ensure you can die).

## Crafting

putting the correct items in a container will combine into a complex items (ie sword) once per tick and shoot the item one space in Direction

## Cycles
A set amount of ticks, this is called a cycle.

## Portals

every cycle all regions are paused and NPCs are moved between threads (Regions).

NPCs that touch portals are sent to another thread once the game completes a cycle.

## Region Lifecycle
every region generates resources inside based on trends set either manually or randomly.

every region will have a time limit in game ticks.

once a region dies invulnerable instant death spikes will slowly converge to the portal, forcing NPCs out.

once the area is filled the generation trends are either re-randomized or the region is reset to the manually defined settings.

# AI usage

I use local only AI to edit the code, I have read EVERY SINGLE LINE as if I have wrote it myself and in fact most of the code is hand written.
