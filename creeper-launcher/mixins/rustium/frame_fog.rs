fn rustium_frame_fog(
    game: &crate::game::Game<'_>,
    fog_type: horizon_client::fog::FogType,
    fog: horizon_client::fog::FogData,
) -> horizon_client::fog::FogData {
    let mut fog = fog;
    if !crate::game::rustium::active_enabled() {
        return fog;
    }
    let s = crate::game::rustium::raw_settings();
    let scale_pct = match fog_type {
        horizon_client::fog::FogType::Water => s.water_fog_pct,
        horizon_client::fog::FogType::Lava => s.lava_fog_pct,
        horizon_client::fog::FogType::PowderSnow => 100,
        horizon_client::fog::FogType::Atmospheric => match game.dim {
            crate::game::Dim::Overworld => s.overworld_fog_pct,
            crate::game::Dim::Nether => s.nether_fog_pct,
            crate::game::Dim::End => s.end_fog_pct,
        },
    };
    if scale_pct == 0 && fog_type == horizon_client::fog::FogType::Atmospheric {
        fog.render_distance_start = 1e9;
        fog.render_distance_end = 2e9;
        fog.environmental_start = 1e9;
        fog.environmental_end = 2e9;
    } else if scale_pct != 100 {
        let factor = (scale_pct as f32 / 100.0).clamp(0.5, 4.0);
        fog.render_distance_start *= factor;
        fog.render_distance_end *= factor;
        fog.environmental_start *= factor;
        fog.environmental_end *= factor;
    }
    fog
}
