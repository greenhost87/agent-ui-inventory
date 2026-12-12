# Render the inventory demo

The [16-second video](../docs/media/inventory.mp4) shows three interactions in [Profile.tsx](example/Profile.tsx). It then shows the JSON record for the Save button. The video has no audio.

The renderer reads the TSX example and the [scanner output](report.json) at compile time. It uses [fframes](https://github.com/dmtrkovalenko/fframes) in a separate Rust crate. The scanner builds without video dependencies.

Use stable Rust on macOS or Linux. Install a C toolchain, `pkg-config`, x264 development files and system fonts. The renderer uses Arial and Menlo or their Liberation and DejaVu alternatives.

Run these commands from the repository root. The first command needs `jq` to format the report.

```sh
cargo run --locked --release -- demo/example | jq . > demo/report.json
cargo run --manifest-path demo/Cargo.toml --release --locked -- \
  render --output docs/media/inventory.mp4
cargo run --manifest-path demo/Cargo.toml --release --locked -- \
  frame 9s --output demo/target/poster
```

Copy the PNG from `demo/target/poster` to `docs/media/inventory.png` after you check the frame.

To create the inline README animation, use FFmpeg after rendering the MP4.

```sh
ffmpeg -y -i docs/media/inventory.mp4 -filter_complex \
  'fps=12,scale=960:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=112:stats_mode=full[p];[b][p]paletteuse=dither=none:diff_mode=rectangle' \
  -loop 0 docs/media/inventory.gif
```
