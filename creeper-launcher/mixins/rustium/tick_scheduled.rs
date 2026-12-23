fn rustium_tick_scheduled(
    game: &mut crate::game::Game<'_>,
) -> core::ops::ControlFlow<horizon_client::Result<()>> {
    let blocks_q = game.block_ticks.blocks.count();
    let fluids_q = game.block_ticks.fluids.count();
    let total_q = blocks_q.saturating_add(fluids_q);
    let Some(budget) = crate::game::rustium::redstone_tick_budget(total_q) else {
        return core::ops::ControlFlow::Continue(());
    };

    let started = std::time::Instant::now();
    let block_budget = if fluids_q > 0 && blocks_q > 0 {
        ((budget as i64 * 3) / 4).max(128) as i32
    } else {
        budget
    };
    let fluid_budget = if fluids_q > 0 && blocks_q > 0 {
        (budget - block_budget).max(128)
    } else {
        budget
    };

    for fluids in [false, true] {
        let q_budget = if fluids { fluid_budget } else { block_budget };
        let time = game.world.game_time;
        let levels = game.tickets.levels();
        let ok = {
            let world = &game.world;
            let queue = if fluids {
                &mut game.block_ticks.fluids
            } else {
                &mut game.block_ticks.blocks
            };
            queue
                .begin_tick(time, q_budget, |chunk| {
                    levels.block_ticking(chunk.x, chunk.z)
                        && ticking_chunk(world, chunk.x, chunk.z)
                })
                .is_ok()
        };
        if !ok {
            continue;
        }
        loop {
            let more = game.with_level(|b, level, ticks| {
                loop {
                    let more = b.scheduled_step(level, ticks, fluids);
                    if !more || !level.events.is_empty() || !level.spill.is_empty() {
                        break more;
                    }
                }
            });
            if !game.level_events.is_empty() {
                if let Err(e) = game.process_level_events() {
                    return core::ops::ControlFlow::Break(Err(e));
                }
            }
            if !more {
                break;
            }
        }
        game.with_level(|b, _, ticks| b.scheduled_finish(ticks, fluids));
    }

    let elapsed_ns = started.elapsed().as_nanos().min(u64::MAX as u128) as u64;
    crate::game::rustium::record_redstone_tick(elapsed_ns, total_q, budget.max(0) as u32);
    core::ops::ControlFlow::Break(Ok(()))
}
