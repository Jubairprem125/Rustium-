fn rustium_item_cleanup(game: &mut crate::game::Game<'_>) {
    if game.remote.is_some() {
        return;
    }
    let Some((max_items, min_age_ticks)) = crate::game::rustium::dropped_item_limits() else {
        return;
    };
    if game.dropped.len() <= max_items {
        return;
    }
    let Some(player) = game.player.as_ref() else {
        return;
    };
    let (px, py, pz) = (player.position.x, player.position.y, player.position.z);
    let mut candidates = ::std::vec::Vec::with_capacity(game.dropped.len());
    for (index, item) in game.dropped.iter().enumerate() {
        let dx = item.position.x - px;
        let dy = item.position.y - py;
        let dz = item.position.z - pz;
        candidates.push(crate::game::rustium::ItemCandidate {
            index,
            age: item.age,
            pickup_delay: item.pickup_delay,
            dist_sq: dx * dx + dy * dy + dz * dz,
        });
    }
    let remove =
        crate::game::rustium::select_excess_items(&candidates, max_items, min_age_ticks, 64.0);
    for index in remove {
        let _ = game.remove_dropped(index);
    }
}
