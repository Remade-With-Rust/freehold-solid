[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![release](https://img.shields.io/github/v/tag/Remade-With-Rust/freehold-solid)](https://github.com/Remade-With-Rust/freehold-solid/tags)
[![pure Rust](https://img.shields.io/badge/pure-Rust-b7410e.svg)](#release-status)
[![remade with rust](https://img.shields.io/badge/remade--with--rust-portfolio-orange.svg)](https://github.com/remade-with-rust)

### In The Wild
> [MATA Network](https://mata.network) ships Freehold Solid as part of its default creative toolkit, providing sovereign resources in a distributed cloud.

Freehold tools run locally and keep files on the user's machine: no account and no upload. Freehold Solid runs as a desktop app, and an agent can drive it over its CLI and its MCP server.

MATA builds Freehold into its tooling. **Download:** Windows and Apple silicon Mac builds, with SHA-256 checksums, are on [mata.network/freehold/#solid](https://mata.network/freehold/#solid) and on this repo's [Releases](https://github.com/Remade-With-Rust/freehold-solid/releases) page.

# Freehold Solid

## Parametric 3D parts and hard-surface models.

Freehold Solid is a parametric solid modeller: sketches and features. It is written in pure Rust. It saves `.free-solid`, and older `.sc` and `.solidcraft` files still open.

## On Remade With Rust crates

Round -2 moved Solid's icon renderer to `rusty_raster`. Solid's next house-crate round is pending: the 2026-11-25 round (rusty_jpeg, rusty_aac, rff and the rest) found no direct use in Solid to move.

| component | replaced | gated on | result | trade-off |
|---|---|---|---|---|
| `rusty_raster` 0.1.6 | tiny-skia 0.12 (ui-egui's icon renderer) | 14,200 icon renders: every icon at 5 sizes, light and dark, 4 colour-vision modes | 14,200/14,200 identical; speed level at 0.998 of tiny-skia (null arm 0.999); tiny-skia leaves the lock | — |

## Release status

- **Early preview:** expect rough edges and keep copies of important files. Release builds are not code-signed yet, so Windows SmartScreen and macOS Gatekeeper warn on first launch.
- **Permissive licence:** MIT OR Apache-2.0.
- **Pure Rust:** the app, its CLI and every house crate in the table are written in Rust.
- **Signed releases:** every release is a signed `freehold-solid-*` tag. This one is `freehold-solid-v0.30.1-2`.
- **Built and tested:** `build-freehold -Test` on the tag's commit: 11,234 passed, 0 failed, 85 ignored, with debug assertions off as the project's CI runs them. Rust 1.95 and wasm32 checks pass.
- **Binary scan:** `scan-binary` found no third-party brand names or links in either program.
- **Supply chain:** `cargo audit` on this release: 608 crates, 0 vulnerabilities, 2 allowed warnings (cgmath RUSTSEC-2026-0197 and tokio RUSTSEC-2026-0386, both unsound: the cgmath function isn't called by Solid's code or the vendored truck code, and tokio arrives only through wasm-bindgen-futures). `cargo deny` advisories, licences and sources: ok.
- **Gated before it moved:** before the rasteriser moved, the old build and the new one rendered every icon and compared each render, as the table shows.

## Drive it from an agent

Every Freehold CLI has the same shape:

```sh
freehold-solid-cli commands [FILTER]            # every command, its id and its parameters
freehold-solid-cli describe <command-id>        # one command's full parameter schema
freehold-solid-cli run --in bracket.free-solid --cmd '<command-id>={...}'
freehold-solid-cli script steps.jsonl --in bracket.free-solid --save bracket.free-solid
freehold-solid-cli mcp                          # MCP server on stdio, headless
```

Commands are the API: the menu items are thin wrappers over the same command ids. Read `commands` first rather than guessing ids. A headless session's work is lost when the process exits unless you save.

**MCP.** `freehold-solid-cli mcp` serves Solid's commands on stdio, headless by default. With `--connect` it talks to the running app's control channel on loopback, with its token. That channel is off unless the app is started with `--control PORT` (`SOLIDCRAFT_CONTROL_PORT`) or it is turned on in Preferences; earlier builds had it on at every launch. The server is named `freehold-solid`.

## Build from a tag

Build from the latest `freehold-*` tag. Solid takes no craft-libs crates: its `[patch.crates-io]` section points only at crates vendored inside the repository (`vendor/`) and at the rusty_json_turbo fork.

```sh
git clone https://github.com/Remade-With-Rust/freehold-solid
git -C freehold-solid checkout freehold-solid-v0.30.1-2
cd freehold-solid
cargo build --release --locked
```

To run the tests the way CI does, set `CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=false`: truck's debug-only checks reject valid geometry. The `solidcraft-gpu` tests need about 30 GB of free memory at four threads; run them with one or two. LICENSE-MIT, LICENSE-APACHE and NOTICE are on the tag. DISCLAIMER.md is on the tag too.

## The Remade With Rust ecosystem

<!-- ORG BOILERPLATE — keep identical across repos -->

**Remade With Rust** is an initiative by **[Mata Network](https://www.mata.network/)**
to rebuild essential C and C++ tools in Rust — for the memory safety, the
predictable performance, and the freedom of a permissive license. Each project
keeps the wire protocols and file formats people already use, in Rust code
you can depend on.

We build the core in the open, test it against real files, and open-source it
so the community can extend it. No copyleft. No surprises. Just the tools we rely on, made faster and
safer.

| Project | What it is |
|---|---|
| 🎬 **[remade_ffmpeg_rs](https://github.com/Remade-With-Rust/remade_ffmpeg_rs)** | **Our FFmpeg alternative.** Drop-in `ffmpeg` and `ffprobe` binaries — demux → decode → filter → encode → mux, rebuilt as composable Rust crates with **zero GPL/LGPL**. Apache-2.0. `rusty_h264` is its H.264 codec. |
| 🧠 **[FFAI](https://github.com/Remade-With-Rust/FFAI)** | **Our sister project: media *for* AI.** "The AI media toolkit, remade with rust." Embedded ASR + TTS (**Mercury**), OCR (**Carmenta**) and vision-language captioning (**Argus**) behind an ffmpeg-style, swap-by-name architecture — no Python, no CUDA. MIT OR Apache-2.0. |
| 🌐 **[Mata Network](https://www.mata.network/)** | **The home page.** *"Stop sacrificing your privacy for convenience."* Sovereign, self-hostable privacy infrastructure — wallet & identity, password manager, contact manager, and a browser extension that stops information leaking as you browse. Remade With Rust is its open-source arm. |

→ All projects: **[github.com/Remade-With-Rust](https://github.com/Remade-With-Rust)**

<!-- /ORG BOILERPLATE -->

## License

MIT OR Apache-2.0, at your option ([LICENSE-MIT](https://github.com/Remade-With-Rust/freehold-solid/blob/freehold-solid-v0.30.1-2/LICENSE-MIT), [LICENSE-APACHE](https://github.com/Remade-With-Rust/freehold-solid/blob/freehold-solid-v0.30.1-2/LICENSE-APACHE)).

Copyright notices for all code in this app, including code it builds on, are kept unchanged in the licence files and [NOTICE](https://github.com/Remade-With-Rust/freehold-solid/blob/freehold-solid-v0.30.1-2/NOTICE) on every release tag. The authors of that code do not endorse this build ([DISCLAIMER.md](https://github.com/Remade-With-Rust/freehold-solid/blob/freehold-solid-v0.30.1-2/DISCLAIMER.md)). Other projects' names and logos were removed from this build.

Third-party material is listed in [NOTICE](NOTICE). The geometry kernel builds on the truck crates (Apache-2.0); dependency licences are in THIRD-PARTY-LICENSES.txt and the per-item list in ATTRIBUTION.md. The licence files are on the tag.

## About Mata Network

Freehold Solid is part of the [remade-with-rust](https://github.com/remade-with-rust)
portfolio from [Mata Network](https://www.mata.network/): the default creative
toolkit for MATA's sovereign, distributed cloud.
