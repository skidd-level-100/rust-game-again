# Checklist: Building tick()

1. Game loop skeleton (src/reality/time.rs)
   - Replace todo!() in tick(mut region: Region) -> Region 
   - Implement coordinate-order priority: nodes closer to (0,0) act first (sort by x + y distance)
   - Respect Object::skip_tick
   - Call NPC think() before executing each NPC's chosen action (blocked by todo!() in mental.rs)
   - every 5 ticks attempt insert from input_portal.
        - add tick_count to Region (resets on cycle)

2. Action execution pipeline
   - Validate each action with basic_rules::physically_possible() before executing
   - Wire NPC actions to mutation functions:
     - Action::Move -> shift via shift()/pretend_shift(); interactions when moving into space
        - damage from Spike/MovingSpike
        - pick up Container
        - skip through Gate
        - use Portal
        - BlackHole death
     - Action::UseItem(Sword) -> whack objects (respect whackable; reduce health) and NPCs
     - Action::UseItem(Brick/Gate/Spike) -> apply_placement_from_inv() (already implemented)
     - Action::Drop(inv) -> put_container() (already implemented)
   - Update RegionSettings counts via add_object_count()/add_npc_count() on spawn/death

3. Object behaviors
   - Moving spike movement: shift each ObjectType::MovingSpike along facing, respect bounds
        - add tick lifetime to moving spikes.
   - Team damage: spikes/bodies deal damage based on team
   - team_skip behavior
   - Moving-spike head-on collision detection (both a count 1000000+) -> form ObjectType::BlackHole
   - BlackHole decay: lose 10% of CURRENT health per tick (saturating_sub); vanish below 500 HP via delete_dead()
   - BlackHole stabilization -> convert to ObjectType::Portal(Destination)
   - Extra-HP-to-Destination algorithm (valid id < REGION_COUNT)

4. Death & cleanup (src/reality/space.rs)
   - Implement delete_dead(): remove nodes with health <= 0 (including sub-500 BlackHole) and Npcs with <= 0 hp bodys

5. Portal threading (src/reality/space.rs + reality.rs)
   - Implement check_portal_input(): incarnate NPCs from npcs_input_next into all_nodes
   - Implement check_portal_output(): move NPCs into npcs_output_portal with Destination id

6. Tests
   - Add tick() integration test in src/tests/ (coordinate ordering, decay math, collision, deletion)
   - call tick manually to test
        - black hole creation (moving spike head on collision)
        - npc actions
        - moving spike moving
        - collision
        - death deletion
        - damage when you move into spike and no movement.
        - boundry tests
    - misc
        - object count counting
        - npc count counting

Dependencies/known blockers
   - Brain::think() is todo!(), going to stub this.

# things not to be done in this branch

1. Npc AI
2. World generation
3. un-added objects such as generators.
4. MovingSpike projectile splitting.
5. crafting system
6. Armor
7. multithreadding