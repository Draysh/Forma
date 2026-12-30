# Moonrise

[**Explore Moonrise ↗**](https://draysh.github.io/Forma/) · [Components](https://draysh.github.io/Forma/#/components) · [Examples](https://draysh.github.io/Forma/#/examples) · [Guide](https://draysh.github.io/Forma/#/guide) · [Download SDK](https://draysh.github.io/Forma/forma-sdk.zip)

Moonrise is a Rust UI library for desktop and WebAssembly. One implementation handles the drawing, interaction and spring motion of every control. Try all 100 examples in the browser, then copy the Rust code into your own project.
The product is now called Moonrise. Existing projects can keep the `forma-engine` dependency, `forma-studio` binary and repository URL.

[![Moonrise with an interactive crimson eclipse, moon height slider and rim light control](engine/proof/moonrise-cover.jpg)](https://draysh.github.io/Forma/)

## Try it in the browser

- [Icons](https://draysh.github.io/Forma/#/components/basics/pixel-icons) — preview all 102 vector symbols at toolbar size and replay their motion.
- [Design system](https://draysh.github.io/Forma/#/examples/system) — change the density, typography, corners and glass, then copy the settings as Rust.
- [Reel](https://draysh.github.io/Forma/#/examples/reel) — trim an animated clip, mix eight audio tracks and export a WAV.
- [Postcards](https://draysh.github.io/Forma/#/examples/postcards) — edit a pixel landscape, save its settings and export an image.
- [Accent mixer](https://draysh.github.io/Forma/#/examples/accent) — pick a preset, remix the palette or enter a custom hex color.

Press **Ctrl+K** or **⌘K** on the website to search by component, example or Rust method. Each component has a direct link and a copyable example.

## Run the desktop studio

With a stable Rust toolchain installed, clone the repository and launch the library. On Ubuntu, install `libasound2-dev` and `pkg-config` first.

```sh
git clone https://github.com/Draysh/Forma.git
cd Forma/engine
cargo run --locked --release -p forma-studio -- --library
```

The catalog opens in Couture. Select **Library** to search the 17 sections or **Rust** to copy a drawing function. Try the [Silk histogram](https://draysh.github.io/Forma/#/components/sliders/histogram-slider) to see how dragging follows the curve while selection stays on a sample. Use `--classic-library` for the earlier catalog.

## Use Moonrise in a Rust app

With the Forma checkout beside your project, add this path dependency to your app’s `Cargo.toml`.

```toml
[dependencies]
forma-engine = { path = "../Forma/engine" }
```

Call `ui.set_couture(true)` on your `Controls` to match the catalog. The [integration guide](engine/LIBRARY.md#couture-controls) covers switch labels, save confirmation and histogram selection.

Try the [standalone slider](engine/studio/examples/first_control.rs) with `cargo run --locked --release -p forma-studio --example first_control` from the engine directory. Explore [a small preferences panel](engine/examples/preferences.rs), the [component reference](engine/LIBRARY.md) or the [Qt Quick adapter](engine/qt/README.md).

## Build and test

[Build the website](engine/README.md#component-website) · [Desktop and offline studies](engine/README.md) · [Release guide](engine/RELEASE.md) · [Performance](engine/PERFORMANCE.md) · [Visual and interaction checks](engine/design-qa.md)

The [Pages workflow](.github/workflows/pages.yml) builds and tests the WebAssembly module, catalog and SDK on changes to the engine, license or deployment workflow on `main`. Only the generated site is deployed. The [manual check workflow](.github/workflows/check-forma.yml) covers all three desktop platforms and the browser build.

Original Moonrise code uses the [MIT license](LICENSE). See [third-party notices](engine/THIRD_PARTY.txt) for dependencies and fonts.
