# cosmox-plugin-anime

Base anime plugin for cosmox.

## Description

Handles local metadata tree reconstruction (pre-scrape) for anime media. This plugin processes `OnMetadataRawTreeReady` events and rebuilds the file-based metadata tree into an anime-friendly structure (seasons, episodes).

Does **not** make any network calls. Online scraping plugins (anilist, myanimelist, tmdb, bangumi) depend on this crate for shared data structures and utility functions.

## SDUI UI generation

The library view UI is authored with the `cosmox-sdui` Rust builder and generated into `ui/` by `build.rs` on every `cargo build`:

```bash
cargo build
```

`build.rs` runs on the host and is not linked into the wasm plugin. It delegates to modules under `build/ui/`, writing `ui/contributions.json` and the UI documents it references only when their content changes.

`ui/` is generated output and is ignored by git; it is recreated by `cargo build`.
