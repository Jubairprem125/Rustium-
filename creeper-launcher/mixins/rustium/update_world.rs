fn rustium_update_world(game: &mut crate::game::Game<'_>) {
    let active = game.native_on(crate::game::rustium::ID);
    crate::game::rustium::ensure_loaded(active, |k| {
        game.native_setting(crate::game::rustium::ID, k)
    });

    if !active || !crate::game::rustium::active_enabled() {
        crate::game::rustium::reset_pacer();
        let base_scale = game.settings.horizon.resolution_scale;
        if let Some(next_scale) =
            crate::game::rustium::step_dynamic_resolution(base_scale, false, 0)
        {
            let post = (
                next_scale as f32 / 100.0,
                game.settings.horizon.fxaa,
                game.settings.horizon.taa,
                game.settings.horizon.upscaling.ratio(),
            );
            if let Some(r) = game.renderer.as_mut() {
                r.set_world_post(post.0, post.1, post.2, post.3);
            }
        }
        return;
    }

    let raw_frame_ns = (f64::from(game.frame_ticks) * 50_000_000.0).max(0.0) as u64;
    let last_sleep_ns = crate::game::rustium::take_last_sleep_ns();
    let gpu_wait_ns = game
        .renderer
        .as_ref()
        .map_or(0, |r| r.last_wait.as_nanos().min(u64::MAX as u128) as u64);
    let idle_secs = game.last_input.elapsed().as_secs();
    let is_idle = idle_secs >= u64::from(crate::game::rustium::raw_settings().idle_seconds);
    let in_world = game.title.is_none() && game.player.is_some();
    let playing = in_world && game.screen == crate::game::Screen::Playing;
    let active_play = game.focused && playing && !is_idle;

    let (ema_ns, p90_ns) = if active_play {
        let work_ns = raw_frame_ns
            .saturating_sub(last_sleep_ns)
            .saturating_sub(gpu_wait_ns);
        crate::game::rustium::record_work_ns(work_ns)
    } else {
        (0, 0)
    };

    let settled = active_play && !game.streaming.busy();

    if let Some(next_scale) = crate::game::rustium::step_dynamic_resolution(
        game.settings.horizon.resolution_scale,
        settled,
        p90_ns,
    ) {
        let post = (
            next_scale as f32 / 100.0,
            game.settings.horizon.fxaa,
            game.settings.horizon.taa,
            game.settings.horizon.upscaling.ratio(),
        );
        if let Some(r) = game.renderer.as_mut() {
            r.set_world_post(post.0, post.1, post.2, post.3);
        }
    }

    if in_world {
        let base_radius = game.settings.render_distance.max(2);
        let target_radius =
            crate::game::rustium::update_adaptive_distance(base_radius, settled, ema_ns);
        if target_radius != game.streaming.radius {
            game.streaming.radius = target_radius;
        }
    }

    if game.options.frames.is_none() && !game.options.paced_by_split {
        if let Some(cap) = crate::game::rustium::compute_active_fps_cap(
            game.focused,
            idle_secs,
            in_world,
            game.settings.max_fps,
            p90_ns,
        ) {
            let precise = matches!(
                game.settings.horizon.pacing,
                horizon_client::graphics::Pacing::Precise
            );
            let slept = crate::game::rustium::pace_frame(cap, precise);
            crate::game::rustium::record_sleep_ns(slept);
        } else {
            crate::game::rustium::reset_pacer();
        }
    } else {
        crate::game::rustium::reset_pacer();
    }
}
