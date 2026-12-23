fn rustium_screen_key_press(key: &str, canceled: &mut bool) {
    if crate::game::rustium_ui::handle_key(key) {
        *canceled = true;
    }
}
