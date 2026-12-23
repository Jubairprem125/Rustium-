fn rustium_screen_mouse_press(
    screen: &crate::game::native_hooks::NativeScreenView<'_>,
    button: i32,
    canceled: &mut bool,
) {
    if button != 0 {
        return;
    }
    if crate::game::rustium_ui::handle_press(screen.rect, screen.mouse) {
        *canceled = true;
    }
}
