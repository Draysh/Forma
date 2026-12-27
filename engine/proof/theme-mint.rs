pub fn configure_forma(ui: &mut forma_engine::Controls) {
    use forma_engine::{Appearance, Finish, Material};
    let theme = Appearance::from_ink(0x7AE7D2, Material::Liquid, Finish::Fluid);
    let light = true;
    theme.apply(ui, light);
}
