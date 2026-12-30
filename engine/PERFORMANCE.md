# Moonrise performance

## Couture release checks

Run these commands from `engine` on an otherwise idle machine. Use the same build settings, display scales and CPU power profile for comparisons.

```sh
cargo run --locked --release -p forma-studio --example readiness -- --couture
cargo run --locked --release -p forma-studio --example workspace_profile -- --couture --resize --soak
cargo run --locked --release -p forma-studio --example workspace_profile -- --couture --soak
```

The first command launches 15 isolated processes across five tasks and three viewport configurations. Check the slowest p95 in each configuration and confirm all scenes return to idle. The second runs five 240-frame resize sweeps during playback, returning to 1280 × 840 each time. Compare Linux RSS at the end of each sweep to distinguish initial buffer growth from sustained growth. The third traverses all 4,096 files five times in a single player and checks that playback stops requesting frames after pause.

The resize simulation steps by 1/120 s. Its 8.33 ms threshold measures CPU headroom for layout and rendering. Presentation, real video decoding and the window compositor still need their own time. RSS samples cover the whole process and can include memory retained by the allocator. Record browser timings separately. Omitting `--couture` preserves the earlier Liquid workloads below.

## Cutroom playback and idle

From `engine`, run these checks with a release build.

```sh
cargo run --locked --release -p forma-studio --example workspace_profile
./build-web.sh
node web/workspace-profile.mjs
cargo run --locked --release -p forma-studio --example workspace_profile -- --soak
node web/workspace-profile.mjs --soak
cargo run --locked --release -p forma-studio --example workspace_profile -- --resize
node web/workspace-profile.mjs --resize
```

The default run measures three Liquid scenarios at 1×. Each loops a generated 12-second clip. The timer excludes 60 warmup frames and covers 900 frames at a simulated 60 Hz. Playback and active use the two-panel editor at 1280 × 800. Active scrolls the Files table by four pixels per frame, cycles aspect ratios and toggles guides and timecode. Player uses the 960 × 540 picture and right sidebar at 1280 × 840. It scrolls the entire Files table in five-row steps and checks that all 4,096 file IDs appeared, with at most 12 row targets per frame.

| Local release run | Median | p95 | p99 | Frames over 16.67 ms | Peak visible rows |
| --- | ---: | ---: | ---: | ---: | ---: |
| Native playback | 2.79 ms | 6.58 ms | 8.44 ms | 1 / 900 | 7 |
| Native active | 4.70 ms | 5.60 ms | 8.35 ms | 0 / 900 | 8 |
| Native player | 2.35 ms | 5.70 ms | 8.66 ms | 0 / 900 | 9 |
| WebAssembly playback | 4.97 ms | 7.80 ms | 11.41 ms | 0 / 900 | 7 |
| WebAssembly active | 6.84 ms | 7.55 ms | 10.33 ms | 0 / 900 | 8 |
| WebAssembly player | 4.50 ms | 7.66 ms | 10.03 ms | 0 / 900 | 9 |

The timing covers input dispatch and CPU rendering. Node runs the WebAssembly module. Both harnesses read the control list outside the timer. All six cases stopped requesting frames 34 simulated ticks after pause, roughly 0.57 s. Tests fail if the renderer still requests a frame after 120 ticks or immediately wakes again.

### Continuous resizing

`--resize` measures 240 consecutive size changes in Liquid at 1×. The player runs at a simulated 120 Hz, shrinking from 1280 × 840 to 1120 × 720 with Monitor open, then growing back with Files open. Each sample includes the size change and drawing. The loop retains every tick, including panel switches. The two budget counters count CPU frames above 16.67 and 8.33 ms. Presentation, audio and input hardware are outside this measurement.

| Linux release, Ryzen 7 9800X3D, three runs | Median p95 before | Median p95 after | Median p99 after | Frames over 8.33 ms after |
| --- | ---: | ---: | ---: | ---: |
| Native | 14.51 ms | 7.08 ms | 8.60 ms | 11 / 720 |
| WebAssembly in Node | 20.90 ms | 14.83 ms | 16.97 ms | 720 / 720 |

These are local results. At 1.25× and 2×, single native runs reached 10.52 and 23.76 ms p95. Measure at the actual device scale and under concurrent load before relying on a given refresh rate.

Both targets reuse nearby backing sizes and the current player image. On incremental growth, each buffer can reserve up to 12.5% extra, capped at 512 KiB. Large shrinks release the excess. Decoded scene grids share the 8 MiB picture budget with the scaled images. This budget is separate from the glass cache. Large native background repaints use up to four shared workers. Small surfaces, single-core machines, failed pool creation and WebAssembly use the same light calculation on the calling thread. Idle windows schedule no additional animation work for this lighting.

### Repeated traversal

`--soak` runs the player case five times in one instance, reversing direction each pass. This covers 4,500 timed frames over 80 seconds of simulated playback including warmups. Each pass checks the full list and prints memory and timing separately. The Linux process reported 32.7 MiB resident after pass one and 32.8 MiB after each remaining pass. The glass cache peaked at 813 KiB under its 8 MiB limit. Native p95 ranged from 5.54 to 8.29 ms with zero frames over 16.67 ms.

WebAssembly linear memory stayed at 30.25 MiB on all five passes. The Node run overlapped other build and test workloads. The effect of contention was not isolated. Per-pass p95 was 37.47, 12.26, 7.64, 8.06 and 7.30 ms, with 117 of 4,500 frames over 16.67 ms across the run. Both five-pass sessions stopped requesting frames 34 ticks after pause. The memory figures describe different things. RSS covers the whole native process, while the WebAssembly figure measures allocated linear memory only.

The traversal and a review of the row controls caught two long-list problems. At a requested offset of 144,180 pixels, rounding left the spring running at 144,179.98. ScrollArea now integrates displacement from the target and settles to the exact offset at 60, 144 and 240 Hz in `tests/scroll_idle.rs`. Hover springs are allocated on demand and released as rows leave the viewport. The regression in `src/controls.rs` sweeps 4,096 targets.

These measurements exclude host presentation, decoding, recording, real-time audio and Discord streaming. Memory snapshots can identify growth during repeated interactions. They cannot rule out leaks over hours of use. Check actual gaming and sharing sessions separately on each target platform.

## Phase 5 measurements

Run `cargo run --locked --release -p forma-studio --example readiness` from `engine`. Each of the 15 Liquid workloads runs in a fresh process. See the [baseline](proof/readiness-before.md) and [updated measurements](proof/readiness.md) for all sizes and percentiles. This run used the same Ryzen 7 9800X3D Linux desktop for both viewport sizes. The 390 × 844 phone layout was simulated.

| 1280 × 800 at 2× | p50 ms before → after | p95 ms before → after | Peak resident MiB before → after |
| --- | ---: | ---: | ---: |
| Postcards | 18.43 → 4.51 | 18.72 → 4.92 | 58.4 → 62.4 |
| Reel | 15.01 → 8.55 | 16.69 → 11.32 | 69.7 → 71.1 |

The shared material cache now accepts static button surfaces up to 720,000 physical pixels, which covers the Postcards sidebar. Other layers keep the 160,000 limit. Reuse requires matching geometry, materials, filtered grid and backdrop bytes. The cap remains 8 MiB per font set.

Reel caches scaled pixels and applies location and corner masking at draw time. Its cache retains at most 36 tiles and 8 MiB of pixel data and clears on exit. The frame, clip, crop and output dimensions form the key. This replaces caching the original illustration alone. The regression test compares reused tiles with cold renders across changes in size, position, radius and clip.

The [harness](studio/examples/readiness.rs) warms 24 frames and times the next 180 at a fixed 1/60 s simulation step. Four scenes receive repeating pointer events. Reel plays generated 24 fps footage with a prepared audio mix. The measurements include shared CPU rendering and exclude presentation, live decoding, device audio and compositor work. Glass MiB counts the material cache only. RSS and peak come from Linux VmRSS and VmHWM at rest and include the whole process. All 15 runs stopped requesting frames and timeouts after input or playback stopped. The harness asserts rest and the material cache cap. Timing is reported for comparison and can vary with CPU load.

On the Linux desktop, `target/release/forma-studio --profile --liquid` at 1280 × 1440 and 1× measured 180 synthetic Selection pointer events through the return of the presentation call. Median was 2.429 ms, p95 was 2.500 ms and p99 was 2.607 ms. During the three-second idle check the process recorded zero CPU ticks and one presentation. The interval excludes physical input, compositor scheduling after the call and display scanout.

## Earlier shared CPU renderer study

Liquid Selection at 1280 logical pixels and 2× scale went from **18.51 to 6.11 ms median**. Its p95 went from **19.07 to 7.89 ms**. Liquid Keyboard p95 at the same width and scale went from **11.81 to 7.17 ms**. These are local CPU samples in a shared development environment. The two runs were taken during active development and short tail measurements can vary with other workloads.

A bounded material cache compares both the backdrop bytes and filtered grid before reusing a painted surface. It leaves text, pixel art and moving parts independent. Flat areas skip the lens calculation and all pixels retain pointer reflection and adaptive contrast. The six Glass and six Liquid stills were byte-identical across the optimization. The full sequence of 360 raw RGBA frames from `--example glass -- --video --liquid` also had an identical SHA-256 digest.

The catalog draws its full scrollable surface. At 2× the two desktop Selection bitmaps occupy 38.44 MiB. The cache adds up to 8 MiB of retained pixel and grid data per `Fonts` instance, plus allocation bookkeeping. It skips large overlays and tiles with a moving pointer reflection. Use `Fonts::cached_material_bytes()` to inspect retained bytes and `Fonts::clear_material_cache()` to release them when closing a document.

Reproduce with the [profile example](studio/examples/profile.rs) from the engine directory.

```sh
cargo run --locked --release -p forma-studio --example profile
```

These samples come from an AMD Ryzen 7 9800X3D, x86-64 Linux, rustc 1.97.1, with no GUI. Both widths run on this same CPU. The 390-wide layout simulates a narrow viewport. Physical phone and browser timings require separate measurements.

Each case warms up for 24 frames, then measures 180 active frames. A simulated pointer moves, presses and releases a key or segment once per 12 frames. Each render advances the same 1/60 s animation step, with no frame pacing. The timer starts immediately before dispatching input and stops when the shared CPU renderer returns. Percentiles use nearest ranks. OS event queues, browser host work, presentation, compositor and scanout are outside this interval.

Each bitmap uses four bytes per pixel. Pair MiB counts the output and equally sized cached background. It excludes fonts, decoded artwork, blur scratch space, allocators and host copies. Rest frames counts how many render steps after pointer exit were needed for both the animation request and the pending timeout to clear. The harness asserts that the next step stays still. A host can then sleep until a fresh event. Process idle CPU requires a separate host measurement.

### After optimization

| Screen | Finish | Width and scale | Bitmap px | Pair MiB | p50 ms | p95 ms | p99 ms | Rest frames |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Keyboard | Solid | 390 @ 1× | 390 × 708 | 2.11 | 0.34 | 0.53 | 0.55 | 70 |
| Keyboard | Liquid | 390 @ 1× | 390 × 708 | 2.11 | 1.11 | 1.17 | 1.21 | 70 |
| Keyboard | Solid | 390 @ 2× | 780 × 1416 | 8.43 | 0.76 | 1.28 | 1.30 | 70 |
| Keyboard | Liquid | 390 @ 2× | 780 × 1416 | 8.43 | 4.59 | 4.97 | 5.64 | 70 |
| Keyboard | Solid | 1280 @ 1× | 1280 × 708 | 6.91 | 0.57 | 0.60 | 0.63 | 70 |
| Keyboard | Liquid | 1280 @ 1× | 1280 × 708 | 6.91 | 1.66 | 1.75 | 2.07 | 70 |
| Keyboard | Solid | 1280 @ 2× | 2560 × 1416 | 27.66 | 0.96 | 1.12 | 1.27 | 70 |
| Keyboard | Liquid | 1280 @ 2× | 2560 × 1416 | 27.66 | 5.83 | 7.17 | 8.16 | 70 |
| Selection | Solid | 390 @ 1× | 390 × 1370 | 4.08 | 0.80 | 0.85 | 0.93 | 23 |
| Selection | Liquid | 390 @ 1× | 390 × 1370 | 4.08 | 1.39 | 1.50 | 1.55 | 23 |
| Selection | Solid | 390 @ 2× | 780 × 2740 | 16.31 | 1.88 | 2.09 | 2.53 | 23 |
| Selection | Liquid | 390 @ 2× | 780 × 2740 | 16.31 | 4.26 | 4.42 | 4.57 | 23 |
| Selection | Solid | 1280 @ 1× | 1280 × 984 | 9.61 | 1.35 | 1.43 | 1.60 | 23 |
| Selection | Liquid | 1280 @ 1× | 1280 × 984 | 9.61 | 1.98 | 2.03 | 2.06 | 23 |
| Selection | Solid | 1280 @ 2× | 2560 × 1968 | 38.44 | 3.29 | 3.62 | 3.79 | 23 |
| Selection | Liquid | 1280 @ 2× | 2560 × 1968 | 38.44 | 6.11 | 7.89 | 8.82 | 23 |

### Baseline with stronger refraction

| Screen | Finish | Width and scale | Bitmap px | Pair MiB | p50 ms | p95 ms | p99 ms | Rest frames |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Keyboard | Solid | 390 @ 1× | 390 × 708 | 2.11 | 0.29 | 0.31 | 0.32 | 70 |
| Keyboard | Liquid | 390 @ 1× | 390 × 708 | 2.11 | 2.26 | 2.28 | 2.31 | 70 |
| Keyboard | Solid | 390 @ 2× | 780 × 1416 | 8.43 | 0.72 | 0.75 | 0.78 | 70 |
| Keyboard | Liquid | 390 @ 2× | 780 × 1416 | 8.43 | 8.28 | 8.80 | 10.72 | 70 |
| Keyboard | Solid | 1280 @ 1× | 1280 × 708 | 6.91 | 0.35 | 0.36 | 0.38 | 70 |
| Keyboard | Liquid | 1280 @ 1× | 1280 × 708 | 6.91 | 3.05 | 3.10 | 3.15 | 70 |
| Keyboard | Solid | 1280 @ 2× | 2560 × 1416 | 27.66 | 0.92 | 1.02 | 1.03 | 70 |
| Keyboard | Liquid | 1280 @ 2× | 2560 × 1416 | 27.66 | 11.34 | 11.81 | 12.62 | 70 |
| Selection | Solid | 390 @ 1× | 390 × 1370 | 4.08 | 0.81 | 0.84 | 0.90 | 23 |
| Selection | Liquid | 390 @ 1× | 390 × 1370 | 4.08 | 3.66 | 3.73 | 3.81 | 23 |
| Selection | Solid | 390 @ 2× | 780 × 2740 | 16.31 | 1.83 | 2.97 | 3.03 | 23 |
| Selection | Liquid | 390 @ 2× | 780 × 2740 | 16.31 | 13.06 | 13.88 | 17.32 | 23 |
| Selection | Solid | 1280 @ 1× | 1280 × 984 | 9.61 | 1.33 | 1.40 | 1.46 | 23 |
| Selection | Liquid | 1280 @ 1× | 1280 × 984 | 9.61 | 5.26 | 5.37 | 5.51 | 23 |
| Selection | Solid | 1280 @ 2× | 2560 × 1968 | 38.44 | 3.08 | 3.21 | 3.25 | 23 |
| Selection | Liquid | 1280 @ 2× | 2560 × 1968 | 38.44 | 18.51 | 19.07 | 19.54 | 23 |


## Linux window measurements

Run `target/release/forma-studio --profile --liquid` from the engine directory. The opt-in probe opens Selection, feeds pointer positions within the selected segment, and times the interval from synthetic input dispatch through `softbuffer` presentation. It ignores incoming pointer motion during the probe and exits after measuring rest. Ordinary windows process input normally.

On the same Linux machine, a 1280 × 1440 Wayland window at scale 1× returned **2.335 ms p50, 2.358 ms p95 and 2.373 ms p99** across 180 samples after 20 warm-up frames. This includes event-loop scheduling, rendering, conversion and submission. It excludes hardware input polling, compositor display time and scanout.

An initial run allowed pointer events during the rest interval and reported 241 CPU ticks. Subsequent logging showed cursor movement, which triggers real work in Liquid. The isolated run recorded zero additional process ticks across 3.00 seconds, including the wake-up frame. The Linux process counter has 100 ticks per second here, so the result does not establish zero work or predict battery use on other devices.

The material cache reduced render cost while preserving the original pixels. The CPU implementation stays in place. A GPU path has not been evaluated on physical phones.
