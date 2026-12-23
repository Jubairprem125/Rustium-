fn rustium_hud(
    game: &mut crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    corners: &mut horizon_client::extras_hud::Corners,
) {
    if !crate::game::rustium::active_enabled() {
        return;
    }
    let s = crate::game::rustium::raw_settings();
    if s.hud_corner == 0 {
        return;
    }
    let corner = match s.hud_corner {
        1 => horizon_client::extras::Corner::TopLeft,
        2 => horizon_client::extras::Corner::TopRight,
        3 => horizon_client::extras::Corner::BottomLeft,
        _ => horizon_client::extras::Corner::BottomRight,
    };

    let mut owned: Vec<(String, u32)> = Vec::with_capacity(5);
    if s.hud_fps {
        let fps = crate::game::rustium::CUR_FPS.load(std::sync::atomic::Ordering::Relaxed);
        let low = crate::game::rustium::LOW_FPS.load(std::sync::atomic::Ordering::Relaxed);
        let col = if fps >= 50 {
            0x22_C5_5E
        } else if fps >= 30 {
            0xF5_9E_0B
        } else {
            0xEF_44_44
        };
        owned.push((format!("{fps} FPS  (1%: {low})"), col));
    }
    if s.hud_frametime {
        let p90 = crate::game::rustium::LAST_P90_NS.load(std::sync::atomic::Ordering::Relaxed)
            as f64
            / 1_000_000.0;
        let rs_ms =
            crate::game::rustium::RS_LAST_MS_X10.load(std::sync::atomic::Ordering::Relaxed) as f64
                / 10.0;
        owned.push((format!("p90 {p90:.1}ms  RS {rs_ms:.1}ms"), 0xE2_E8_F0));
    }
    if s.hud_scaler {
        let res =
            crate::game::rustium::LAST_APPLIED_RES.load(std::sync::atomic::Ordering::Relaxed);
        let drop = crate::game::rustium::DISTANCE_DROP.load(std::sync::atomic::Ordering::Relaxed);
        let lock = crate::game::rustium::LOCKED_FPS.load(std::sync::atomic::Ordering::Relaxed);
        if lock > 0 {
            owned.push((format!("Lock {lock}  Res {res}%  -{drop}c"), 0x93_C5_FD));
        } else {
            owned.push((format!("Res {res}%  Drop -{drop}c"), 0x93_C5_FD));
        }
    }
    if s.hud_coords {
        if let Some(p) = game.player.as_ref() {
            owned.push((
                format!(
                    "XYZ {} {} {}",
                    p.position.x.floor() as i32,
                    p.position.y.floor() as i32,
                    p.position.z.floor() as i32
                ),
                0xCB_D5_E1,
            ));
        }
    }
    if s.hud_redstone {
        let def = crate::game::rustium::RS_DEFERRED_LAST.load(std::sync::atomic::Ordering::Relaxed);
        let saved =
            crate::game::rustium::RS_FREEZE_SAVES.load(std::sync::atomic::Ordering::Relaxed);
        let hs = crate::game::rustium::HOPPERS_SLEPT.load(std::sync::atomic::Ordering::Relaxed);
        if def > 0 || saved > 0 || hs > 0 {
            owned.push((format!("Def {def}  HS {hs}  Sv {saved}"), 0x86_EF_AC));
        }
    }
    if owned.is_empty() {
        return;
    }
    let refs: Vec<(&str, u32)> = owned.iter().map(|(t, c)| (t.as_str(), *c)).collect();
    horizon_client::extras_hud::draw_lines(batch, &game.gui.atlas, corners, corner, &refs);
}
