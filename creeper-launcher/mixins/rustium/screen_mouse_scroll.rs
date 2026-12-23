fn rustium_screen_mouse_scroll(scroll: [f64; 2], canceled: &mut bool) {
    if crate::game::rustium_ui::handle_scroll(scroll[1]) {
        *canceled = true;
    }
}
