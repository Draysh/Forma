pub fn configure_forma(ui: &mut forma_engine::Controls) {
    use forma_engine::{Appearance, Finish, Material};
    let theme = Appearance {
        dark_accent: 0xADA7FF,
        light_accent: 0x6451C8,
        material: Material::Liquid,
        finish: Finish::Balanced,
    };
    let light = false;
    theme.apply(ui, light);
}
