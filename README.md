# av

`av` is a standalone command-line tool written in Rust for everyday audio, video
and image conversion. It inspects media files, converts and resizes still
images, redacts regions of screenshots, extracts video frames and thumbnails,
builds GIF clips and slideshows, and renders audio or video from JSON timelines.
It doesn't need ffmpeg.

`av` was extracted from [MixViu](https://github.com/mixviu/mixviu) as a
standalone project.

## Status and what it doesn't do

`av` is young (`0.1.2`) and intentionally narrow in scope:

- No filter graphs, live device capture or network streaming.
- No HEVC (H.265) support.
- No system font discovery or fontconfig: SVG text requires explicit `--font`
  files, or text converted to paths beforehand.
- No overwriting existing output files: pick a new filename or directory.
- No MP4 tag writing, and MP4 decode accepts at most one normal-speed edit per
  track (with an optional leading gap).
- Validated on x86-64 Linux.

## Build and install

You need Rust 1.100 or newer (see `rust-toolchain.toml`) and `nasm` on x86-64
for the default AV1 assembly build.

```sh
cargo install --git https://github.com/mixviu/av av
```

From a local clone:

```sh
cargo build --release -p av
```

The binary is written to `target/release/av`.

- Without default image features (video/audio/timeline CLI only):
  `cargo build --release -p av --no-default-features`
- Pure-Rust `media-av1` without `nasm` assembly:
  `cargo build -p media-av1 --no-default-features`
  (see [services/av/README.md](services/av/README.md#build-it-on-its-own) to
  build `av` itself without assembly).

## Examples

```sh
# 1. Convert and resize a still image to AVIF
av convert photo.png photo.avif --max-size 1280

# 2. Build an H.264 MP4 slideshow from still images
av slideshow photo.png photo.avif slideshow.mp4 --each 2s --size 640x360

# 3. Inspect a media file (prints a JSON summary)
av probe slideshow.mp4
```

More commands (`render`, `audio`, `decode`, `frame`, `frames`, `thumbs`, `gif`,
`redact`) and flags are documented in [services/av/README.md](services/av/README.md)
and `av --help`.

## Formats

| Kind | Formats |
| --- | --- |
| Video containers | WebM (AV1 + Opus), MP4 (H.264 + AAC-LC) |
| Audio | M4A (AAC-LC), MP3, FLAC, Ogg (Vorbis, Opus), WAV (PCM) |
| Raw video | Y4M (output only, 8-bit 4:2:0) |
| Images | PNG, JPEG, AVIF, WebP, GIF, SVG (input only) |

See the full format matrix (read/write capabilities and compression details) in
[services/av/README.md](services/av/README.md#formats).

## Limits on untrusted files

`av` enforces hard caps on inputs and outputs to bound memory and disk usage:

- File sizes: 256 MiB for video and audio containers (WebM, MP4, M4A, MP3,
  FLAC, Ogg, WAV); 64 MiB for still images (PNG, JPEG, AVIF, WebP, GIF); 1 MiB
  for SVG.
- Dimensions and decode budgets: H.264 coded frames up to 8192 × 8192; SVG
  rasters up to 8,192 px per side and 8 Mi pixels (4,096 elements, 128 nesting
  levels); decoded output capped at `--max-output-bytes` (64 GiB by default).
- MP4 preflight caps: 250,000 boxes, 256 tracks and 1,000,000 samples across
  tracks and fragments.
- SVG text caps: up to 8 local `--font` files (32 MiB each), 7 text elements,
  4,096 input characters and 4,096 shaped glyphs per document; external hrefs,
  embedded fonts and `@font-face` are refused.

## Licence

Dual-licensed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE). See
[NOTICE](NOTICE) for third-party notices.

## Credits

- [storytold/craft-libs](https://github.com/storytold/craft-libs) (MIT OR
  Apache-2.0, Copyright 2026 ArtCraft Team and contributors) for H.264, VP8,
  ISO BMFF, Ogg, AAC, MP3, FLAC, Vorbis and image codecs.
- [rav1e](https://github.com/xiph/rav1e) and
  [rav1d](https://github.com/memorysafety/rav1d) for AV1 encoding and decoding.
- [opus-pure](https://crates.io/crates/opus-pure) (vendored with a local patch
  in `vendor/opus-pure/`, BSD-3-Clause) for Opus encoding and decoding.
- [resvg](https://github.com/linebender/resvg) for SVG rasterisation.
