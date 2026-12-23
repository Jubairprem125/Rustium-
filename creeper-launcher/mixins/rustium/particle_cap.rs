fn rustium_particle_cap(game: &mut crate::game::Game<'_>) {
    if !crate::game::rustium::active_enabled() {
        return;
    }
    let s = crate::game::rustium::raw_settings();
    let mut cap = crate::game::rustium::particle_cap();
    if !s.rain_splashes
        && game.dim == crate::game::Dim::Overworld
        && game.world.weather.levels(1.0).0 > 0.2
    {
        cap = if cap == 0 { 160 } else { cap.min(180) };
    }
    if cap > 0 && game.particles.len() > cap {
        game.particles.clear();
    }
}
