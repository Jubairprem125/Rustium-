fn rustium_settings(
    game: &mut crate::game::Game<'_>,
    mod_id: &str,
    buttons: &mut Vec<String>,
) {
    if mod_id != crate::game::rustium::ID {
        return;
    }
    let active = game.native_on(crate::game::rustium::ID);
    crate::game::rustium::ensure_loaded(active, |k| {
        game.native_setting(crate::game::rustium::ID, k)
    });
    let s = crate::game::rustium::Settings::read(|k| {
        game.native_setting(crate::game::rustium::ID, k)
    });
    crate::game::rustium::store_settings(s);
    buttons.extend(crate::game::rustium::build_mod_buttons(s));
}
