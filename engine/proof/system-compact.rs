pub fn configure_forma(ui: &mut forma_engine::Controls) {
    use forma_engine::{Appearance, Finish, Material, Design, Density, TypeSize, Corners, Optics};
    let theme = Appearance::from_ink(0x7AE7D2, Material::Liquid, Finish::Balanced);
    let light = false;
    let design = Design {
        density: Density::Compact,
        text: TypeSize::Small,
        corners: Corners::Crisp,
        optics: Optics::Clear,
        playful: false,
    };
    design.apply(ui, theme, light);
}
