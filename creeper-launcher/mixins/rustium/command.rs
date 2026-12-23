fn rustium_command(game: &mut crate::game::Game<'_>, command: &str, ran: &mut bool) {
    let trimmed = command.trim().trim_start_matches('/');
    if !trimmed.eq_ignore_ascii_case("rustium")
        && !trimmed.to_ascii_lowercase().starts_with("rustium ")
    {
        return;
    }
    *ran = true;
    let active = game.native_on(crate::game::rustium::ID);
    crate::game::rustium::ensure_loaded(active, |k| {
        game.native_setting(crate::game::rustium::ID, k)
    });
    let arg = trimmed
        .split_once(' ')
        .map(|(_, rest)| rest.trim())
        .unwrap_or("ui");
    let lower = arg.to_ascii_lowercase();
    let mut d = crate::game::rustium_ui::snapshot_draft(game);

    match lower.as_str() {
        "" | "ui" | "menu" | "gui" => {
            game.screen = crate::game::Screen::Options;
            crate::game::rustium_ui::open_ui(game);
            game.native_chat("Rustium UI opened.");
        }
        "status" => {
            let fps = crate::game::rustium::CUR_FPS.load(std::sync::atomic::Ordering::Relaxed);
            let low = crate::game::rustium::LOW_FPS.load(std::sync::atomic::Ordering::Relaxed);
            let p90 = crate::game::rustium::LAST_P90_NS.load(std::sync::atomic::Ordering::Relaxed)
                as f64
                / 1_000_000.0;
            let rs_ms = crate::game::rustium::RS_LAST_MS_X10
                .load(std::sync::atomic::Ordering::Relaxed) as f64
                / 10.0;
            let saved = crate::game::rustium::RS_FREEZE_SAVES
                .load(std::sync::atomic::Ordering::Relaxed);
            let hs =
                crate::game::rustium::HOPPERS_SLEPT.load(std::sync::atomic::Ordering::Relaxed);
            game.native_chat(&format!(
                "Rustium {} => {} FPS (1% {}), p90 {:.1}ms, RS {:.1}ms, FreezesSaved {}, HoppersSlept {}",
                crate::game::rustium::VERSION,
                fps,
                low,
                p90,
                rs_ms,
                saved,
                hs
            ));
        }
        "potato" => {
            crate::game::rustium::apply_preset_to_draft(
                &mut d,
                crate::game::rustium::Preset::Potato,
            );
            crate::game::rustium_ui::apply_draft(game, d, true, true);
            game.native_chat("Rustium preset applied: Potato");
        }
        "ultra" | "ultrafps" | "fps" => {
            crate::game::rustium::apply_preset_to_draft(
                &mut d,
                crate::game::rustium::Preset::UltraFps,
            );
            crate::game::rustium_ui::apply_draft(game, d, true, true);
            game.native_chat("Rustium preset applied: Ultra FPS");
        }
        "balanced" | "bal" => {
            crate::game::rustium::apply_preset_to_draft(
                &mut d,
                crate::game::rustium::Preset::Balanced,
            );
            crate::game::rustium_ui::apply_draft(game, d, true, true);
            game.native_chat("Rustium preset applied: Balanced");
        }
        "fancy" => {
            crate::game::rustium::apply_preset_to_draft(
                &mut d,
                crate::game::rustium::Preset::Fancy,
            );
            crate::game::rustium_ui::apply_draft(game, d, true, true);
            game.native_chat("Rustium preset applied: Fancy");
        }
        "reset" => {
            let mut def = crate::game::rustium::FullDraft::default();
            crate::game::rustium::apply_preset_to_draft(
                &mut def,
                crate::game::rustium::Preset::UltraFps,
            );
            crate::game::rustium_ui::apply_draft(game, def, true, true);
            game.native_chat("Rustium defaults restored.");
        }
        other if other.starts_with("redstone ") => {
            let mode = other.trim_start_matches("redstone ").trim();
            d.r.redstone_mode = match mode {
                "off" | "0" => 0,
                "farm" | "turbo" | "2" => 2,
                _ => 1,
            };
            d.r.preset = crate::game::rustium::Preset::Custom as u32;
            crate::game::rustium_ui::apply_draft(game, d, false, false);
            game.native_chat(&format!(
                "Rustium Redstone Guard -> {}",
                crate::game::rustium::REDSTONE_MODES[d.r.redstone_mode as usize]
            ));
        }
        other if other.starts_with("fog ") => {
            if let Ok(pct) = other.trim_start_matches("fog ").trim().parse::<u32>() {
                let v = pct.min(300);
                d.fog = v > 0;
                d.r.overworld_fog_pct = v;
                d.r.nether_fog_pct = v;
                d.r.end_fog_pct = v;
                d.r.preset = crate::game::rustium::Preset::Custom as u32;
                crate::game::rustium_ui::apply_draft(game, d, false, false);
                game.native_chat(&format!("Rustium Fog Scale -> {v}%"));
            }
        }
        _ => {
            game.native_chat("Usage: /rustium [ui|status|potato|ultra|balanced|fancy|redstone off|smart|farm|fog <0-300>|reset]");
        }
    }
}
