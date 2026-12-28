# Build your first Forma control

Extract the entire SDK into a directory named `forma`. It includes the Rust crate, host examples, source code, tests, fonts and license notices. Use a current stable Rust toolchain with Cargo. The first build needs access to the Rust package registry or a populated Cargo cache.

## Try a live slider

On Ubuntu install `libasound2-dev` and `pkg-config` for Studio. Start in the extracted SDK directory.

```sh
cd engine
cargo run --locked --release -p forma-studio --example first_control
```

The example opens a small volume window at 64. Drag the handle, click the rail or adjust with arrow keys. It does not change the device volume. The [complete source](engine/studio/examples/first_control.rs) uses winit for events and softbuffer for presentation.

To create a separate app beside the SDK, start in `forma/engine` and use a POSIX shell. This app depends on the engine, winit and softbuffer. The standalone app does not require Studio.

```sh
cargo new --bin ../../first-forma
cp studio/examples/first_control.rs ../../first-forma/src/main.rs
cd ../../first-forma
cargo add --path ../forma/engine
cargo add winit@0.30 softbuffer@0.4
cargo run --release
```

## Render a panel

From the extracted SDK root, run the following commands. Cargo uses the current directory when saving the image.

```sh
cd engine
cargo run --locked --release -p forma-engine --example export_panel
```

Open [the resulting image](engine/proof/export-panel.png) and [the source](engine/examples/export_panel.rs). The example runs without a window or an audio device.

## Connect your application

Place your Rust application next to the extracted `forma` directory. From a sibling application, add the following dependency to its `Cargo.toml`, merging it into the existing dependencies table if necessary.

```toml
[dependencies]
forma-engine = { path = "../forma/engine" }
```

Keep `Controls`, `Fonts` and your model for the lifetime of the view. Each frame, draw the background, call `ui.begin(elapsed_seconds)`, paint controls with stable IDs and call `ui.finish(&mut canvas)`. Forward input in logical coordinates, return actions to your model and request another frame while `ui.moving` is true. Redraw on the next input, model change or resize after the view settles.

- [Component guide](engine/LIBRARY.md) covers appearance, geometry and input. For inspector rows, resolve `ui.theme.design.compact()` and use the same popup bounds for rendering and input.
- [Qt Quick host](engine/qt/README.md) includes an integration example and a test script.
- [Studio and browser](engine/README.md) covers the optional full catalog and desktop dependencies. Large videos and historical screenshots linked from project notes live in the source repository.
- [Release guide](engine/RELEASE.md) describes packaging. Preserve [Forma's MIT license](LICENSE), [third-party notices](engine/THIRD_PARTY.txt) and the [font licenses](engine/assets/) when distributing derived builds.
