fn rustium_push_piston_entities(
    game: &mut crate::game::Game<'_>,
    pushes: Vec<crate::game::piston_push::Push>,
) {
    let (max_pushes, max_dist_sq) = crate::game::rustium::piston_guard(pushes.len());
    if max_pushes == usize::MAX && max_dist_sq <= 0.0 {
        let mut accumulators = std::collections::HashMap::new();
        for push in pushes {
            game.push_for_piston(push, &mut accumulators);
        }
        return;
    }
    let player_pos = game
        .player
        .as_ref()
        .map(|p| (p.position.x, p.position.y, p.position.z));
    let mut accumulators = std::collections::HashMap::new();
    let mut executed = 0usize;
    let mut skipped = 0u64;
    for push in pushes {
        if executed >= max_pushes {
            skipped += 1;
            continue;
        }
        if max_dist_sq > 0.0 {
            if let Some((px, py, pz)) = player_pos {
                let dx = f64::from(push.0.x) + 0.5 - px;
                let dy = f64::from(push.0.y) + 0.5 - py;
                let dz = f64::from(push.0.z) + 0.5 - pz;
                if dx * dx + dy * dy + dz * dz > max_dist_sq {
                    skipped += 1;
                    continue;
                }
            }
        }
        game.push_for_piston(push, &mut accumulators);
        executed += 1;
    }
    crate::game::rustium::record_piston_skipped(skipped);
}
