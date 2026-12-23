fn rustium_frame(game: &mut crate::game::Game<'_>, elapsed: std::time::Duration) {
    let dt_ns = elapsed.as_nanos().min(u64::MAX as u128) as u64;
    if dt_ns > 0 {
        crate::game::rustium::record_wall_frame(dt_ns);
    }
    let active = game.native_on(crate::game::rustium::ID);
    crate::game::rustium::ensure_loaded(active, |k| {
        game.native_setting(crate::game::rustium::ID, k)
    });
    let pending = crate::game::rustium::with_ui(|u| {
        if u.apply_pending {
            u.apply_pending = false;
            Some((u.draft, u.need_remesh, u.need_ui_sync))
        } else {
            None
        }
    });
    if let Some((draft, remesh, ui_sync)) = pending {
        crate::game::rustium_ui::apply_draft(game, draft, remesh, ui_sync);
    }
}
