# Forma

[**Explore Forma ↗**](https://draysh.github.io/Forma/) · [Components](https://draysh.github.io/Forma/#/components) · [Examples](https://draysh.github.io/Forma/#/examples) · [Guide](https://draysh.github.io/Forma/#/guide) · [Download SDK](https://draysh.github.io/Forma/forma-sdk.zip)

Forma is a Rust UI library for desktop and WebAssembly. One implementation handles the drawing, interaction and spring motion of every control. Try all 100 examples in the browser, then copy the Rust code into your own project.

[![Cutroom workspace with a clip browser, preview settings, playback controls and audio tracks](engine/proof/cutroom.png)](engine/README.md#cutroom)

## Try it in the browser

- [Icons](https://draysh.github.io/Forma/#/components/basics/pixel-icons) — preview all 90 symbols at toolbar size and compare the original pixel artwork.
- [Design system](https://draysh.github.io/Forma/#/examples/system) — change the density, typography, corners and glass, then copy the settings as Rust.
- [Reel](https://draysh.github.io/Forma/#/examples/reel) — trim an animated clip, mix eight audio tracks and export a WAV.
- [Postcards](https://draysh.github.io/Forma/#/examples/postcards) — edit a pixel landscape, save its settings and export an image.
- [Accent mixer](https://draysh.github.io/Forma/#/examples/accent) — tap the bottle to mix a hue or enter a custom hex color.

Press **Ctrl+K** or **⌘K** on the website to search by component, example or Rust method. Each component has a direct link and a copyable example.

## Run the desktop studio

With a stable Rust toolchain installed, clone the repository and launch the library. On Ubuntu, install `libasound2-dev` and `pkg-config` first.

```sh
git clone https://github.com/Draysh/Forma.git
cd Forma/engine
cargo run --locked --release -p forma-studio -- --library --liquid
```

Select **Reference** in any section for examples. Press **L** to compare Liquid and Glass, or **G** to toggle glass. These shortcuts leave text editing alone.

## Use Forma in a Rust app

With the Forma checkout beside your project, add this path dependency to your app’s `Cargo.toml`.

```toml
[dependencies]
forma-engine = { path = "../Forma/engine" }
```

Try the [standalone slider](engine/studio/examples/first_control.rs) with `cargo run --locked --release -p forma-studio --example first_control` from the engine directory. Explore [a small preferences panel](engine/examples/preferences.rs), the [component reference](engine/LIBRARY.md) or the [Qt Quick adapter](engine/qt/README.md).

## Build and test

[Build the website](engine/README.md#component-website) · [Desktop and offline studies](engine/README.md) · [Release guide](engine/RELEASE.md) · [Performance](engine/PERFORMANCE.md) · [Visual and interaction checks](engine/design-qa.md)

The [Pages workflow](.github/workflows/pages.yml) builds and tests the WebAssembly module, catalog and SDK on changes to the engine, license or deployment workflow on `main`. Only the generated site is deployed. The [manual check workflow](.github/workflows/check-forma.yml) covers all three desktop platforms and the browser build.

Original Forma code uses the [MIT license](LICENSE). See [third-party notices](engine/THIRD_PARTY.txt) for dependencies and fonts.
