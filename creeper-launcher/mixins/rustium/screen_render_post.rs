fn rustium_screen_render_post(
    game: &crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    screen: &crate::game::native_hooks::NativeScreenView<'_>,
) {
    let open = crate::game::rustium::with_ui(|u| u.open);
    if !open {
        return;
    }
    crate::game::rustium_ui::draw(batch, &game.gui.atlas, screen.mouse);
}
