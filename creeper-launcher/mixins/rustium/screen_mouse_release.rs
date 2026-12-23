fn rustium_screen_mouse_release(button: i32, canceled: &mut bool) {
    if button != 0 {
        return;
    }
    let took = crate::game::rustium::with_ui(|u| {
        if u.consumed_press {
            u.consumed_press = false;
            true
        } else {
            false
        }
    });
    if took {
        *canceled = true;
    }
}
