# Application workflows worth keeping in Rust

These are porting notes. The existing Rust studies remain the starting point. Keep state transitions and controls in shared Rust, with storage, file selection, decoding services and output devices behind host interfaces. The web examples should keep working offline with generated data and no filesystem access.

## First ports

| Study | Existing Rust entry points | Increment to carry over | Acceptance case |
| --- | --- | --- | --- |
| Swatch | [Accent mixer](../../studio/src/accent.rs), [ColorPicker](../../src/color.rs) | Add named five-color palettes, favourites, duplicate, import and CSS export. Let the landscape and refractive dock reflect selection. Show the exact opaque sample alongside the contrast-adjusted UI tint. | Edit, cancel, then copy the original hex. Filter favourites, delete and undo. Disable deletion of the last palette. Scroll and activate entry 511 by keyboard. |
| Tempo | [Focus](../../studio/src/focus.rs), [Countdown](../../src/countdown.rs) | Offer 25/5/15-minute focus, short and long break presets, independently adjustable while paused. Keep a newest-first session list and a chronological chart of the latest 22 intervals. Sum only focus intervals. | After a long suspended frame, log completion once and wait for an explicit restart. Persist changed presets and merge completed intervals across two windows. |
| Clip size | [Cutroom export](../../studio/src/reel/cutroom/export.rs), [integer field](../../src/desktop.rs) | Add an optional estimate for constant-bitrate output. Decimal kB = seconds × (125 × video Mbps + optional 16 for 128 kbps audio). Explain that container overhead is excluded. | At 30 seconds with audio, 5 Mbps gives 19.23 MB and 12 Mbps gives 45.48 MB. With a 25 MB limit, reserve the same status height and disable both Copy and its shortcut for the latter. Compare the unrounded estimate. |

## Shared library and media

Rust already has [ClipGrid, Transport, Sequence, PCM mixing and peaks](../../src/media.rs), [Cutroom file indexing](../../studio/src/reel/cutroom/files.rs) and [gallery interactions](../../studio/src/reel/cutroom/gallery.rs). Extend those models with real sources. Preserve existing trim, split, range selection, hover scrubbing and export behavior.

1. **Catalog.** Give each asset a stable ID independent of its row. Maintain a filtered view of IDs and retain selection, favourites and playback queue separately. Search filenames immediately and include tags as they arrive. Opening a folder is one undoable import. Forgetting an entry never deletes the file. Offer a private session without persistence.
2. **Scanning.** Use a cancellable worker. Skip symlinks and hidden paths, preserve temporarily offline references, batch additions and ignore stale results after switching roots. The reference budgets were 64 directories per polling cycle, 4,096 directories and 100,000 paths. Directory modification time alone misses in-place tag edits.
3. **Layout.** Reserve the player dock before computing visible rows. Use [ScrollArea](../../src/application.rs) and [TreeIndex](../../src/workspace.rs). Keep offscreen rows out of hit testing and texture allocation. In compact detail view, keep arrow-key focus on visible transport. Return to the selected row when closing detail.
4. **Playback.** Separate decode and preload from UI and output. Use bounded sample windows, a monotonically increasing request generation and sample-based seeking. Discard outdated buffers after a seek or track change. Keep the output open when the next track is ready. Derive resampling phase from the absolute sample position. Cap optional crossfade at 250 ms, the remaining tail and half the next window. Drain and restart if preload is late.
5. **Preview.** Use Rust media libraries or existing application decoders behind an adapter. Keep thumbnails and waveform summaries separate from full-resolution frames. The experimental video path covered only silent, uncompressed stream-zero AVI. Preserve the test cases for padded 24-bit rows, 32-bit BGRX, both scanline directions, truncated chunks, midpoint seeking and the final frame. Unsupported formats need an explicit fallback.

Run 720 navigation steps on 100,000 generated clips, repeatedly visiting the first and last pages. Check bounded live rows, cached pixels, focus and resident memory over repeated runs. Test actual decode separately with generated local fixtures, seek during playback, five output rates and an unavailable output device. Virtual-list results say nothing about decode latency.

## Persistence and editing

Reuse [History](../../src/desktop.rs) for grouped edits and [Draft](../../src/application.rs) for cancelable changes. Keep durable persistence optional. For a first native adapter, use a versioned snapshot of ordered records with a revision and a key index. Validate unique keys, count and byte limits before publishing. The prototype bounded snapshots at 16 MiB and per-session undo at 32 entries or 16 MiB.

- Stage edits privately. Under a short exclusive lock, recheck both the revision and the on-disk fingerprint. Reject stale writes. Preserve the previous valid snapshot, write and sync a temporary file, replace atomically, then update live state and history. Undo and redo publish new revisions. A fresh edit clears redo.
- Recover a damaged primary from the last good backup. Never rotate damaged bytes over that backup. Unknown future versions stay read-only. Test a failed write, a concurrent editor, a corrupt primary, an unknown schema and an interrupted upgrade in a temporary directory.
- **Folio** is a useful stress case for a future multiline editor. Preserve Markdown as plain files. Queue saves after 850 ms idle, explicit save or close. Edits arriving during a save remain dirty. Defer clean external reload during selection, drag or IME composition. Surface a conflict for a dirty document. Shape visible blocks first and retain the caret on zoom. Test with 258 notes, a large document, stale worker replies and a conflicting close.
- **Luma** contributes a read-only viewer pattern for [Postcards](../../studio/src/postcards.rs). Decode focused images and thumbnails off-thread. Cache by asset revision and requested size, with a pixel budget rather than a file count. The prototype allowed 8,388,608 inactive still pixels, about 32 MiB at RGBA8. Check fit, actual size, pan, rotation, stale thumbnail replacement and opaque toolbar fallback. Keep HDR negotiation in the host.

## Rust verification

From `engine/`, start with `cargo test --locked --test media --test application --test workspace` and `cargo test --locked -p forma-studio --test accent --test focus --test reel --test cutroom --test player --test postcards`. Add the acceptance cases above as features land. Check compact and desktop presentation on native and web with keyboard, pointer, reduced motion and high contrast.
