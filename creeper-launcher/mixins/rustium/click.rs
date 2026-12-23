fn rustium_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    if mod_id != crate::game::rustium::ID {
        return;
    }
    let active = game.native_on(crate::game::rustium::ID);
    crate::game::rustium::ensure_loaded(active, |k| {
        game.native_setting(crate::game::rustium::ID, k)
    });
    let mut d = crate::game::rustium_ui::snapshot_draft(game);
    match button {
        0 => {
            crate::game::rustium_ui::open_ui(game);
        }
        1 => {
            d.r.enabled = !d.r.enabled;
            crate::game::rustium_ui::apply_draft(game, d, false, true);
        }
        2 => {
            let next = (d.r.preset + 1) % 4;
            crate::game::rustium::apply_preset_to_draft(
                &mut d,
                crate::game::rustium::Preset::from_index(next),
            );
            crate::game::rustium_ui::apply_draft(game, d, true, true);
        }
        3 => {
            d.r.redstone_mode = (d.r.redstone_mode + 1) % 3;
            d.r.preset = crate::game::rustium::Preset::Custom as u32;
            crate::game::rustium_ui::apply_draft(game, d, false, false);
        }
        4 => {
            d.r.hopper_mode = (d.r.hopper_mode + 1) % 3;
            d.r.preset = crate::game::rustium::Preset::Custom as u32;
            crate::game::rustium_ui::apply_draft(game, d, false, false);
        }
        5 => {
            d.r.fps_stabilizer = !d.r.fps_stabilizer;
            d.r.preset = crate::game::rustium::Preset::Custom as u32;
            crate::game::rustium_ui::apply_draft(game, d, false, false);
        }
        6 => {
            d.r.hud_corner = (d.r.hud_corner + 1) % 5;
            crate::game::rustium_ui::apply_draft(game, d, false, false);
        }
        8 => {
            let mut def = crate::game::rustium::FullDraft::default();
            crate::game::rustium::apply_preset_to_draft(
                &mut def,
                crate::game::rustium::Preset::UltraFps,
            );
            crate::game::rustium_ui::apply_draft(game, def, true, true);
        }
        _ => {}
    }
}
