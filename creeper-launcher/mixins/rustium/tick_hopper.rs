fn rustium_tick_hopper(
    game: &mut crate::game::Game<'_>,
    pos: (i32, i32, i32),
) -> core::ops::ControlFlow<()> {
    if !crate::game::rustium::active_enabled() {
        return core::ops::ControlFlow::Continue(());
    }
    let is_empty = matches!(
        game.world.block_entities.get(&pos),
        Some(horizon_client::containers::BlockEntity::Chest(items))
            if items.iter().all(Option::is_none)
    );
    let dist_sq = game.player.as_ref().map_or(0.0, |p| {
        let dx = f64::from(pos.0) + 0.5 - p.position.x;
        let dy = f64::from(pos.1) + 0.5 - p.position.y;
        let dz = f64::from(pos.2) + 0.5 - p.position.z;
        dx * dx + dy * dy + dz * dz
    });
    if crate::game::rustium::should_sleep_hopper(pos, game.world.game_time, is_empty, dist_sq) {
        core::ops::ControlFlow::Break(())
    } else {
        core::ops::ControlFlow::Continue(())
    }
}
