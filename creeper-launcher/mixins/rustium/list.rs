fn rustium_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    mods.push(crate::game::native_hooks::NativeMod {
        id: crate::game::rustium::ID.into(),
        title: format!(
            "{} {}",
            crate::game::rustium::NAME,
            crate::game::rustium::VERSION
        ),
        description: crate::game::rustium::DESCRIPTION.into(),
        keys: Vec::new(),
    });
}
