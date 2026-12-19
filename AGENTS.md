# Bagua CLI instructions for agents

Use the `bagua` command to display Bagua trigrams and Yi Jing hexagrams. Run
`bagua --help` for the current option list.

## Commands

- `bagua` or `bagua --grid`: show the Early Heaven trigram grid with Taiji
  centered.
- `bagua --symbols`: show the trigram symbols and centered Taiji.
- `bagua --line`: show symbols, names, and natural elements in three lines.
- `bagua --table` or `bagua --unicode`: show trigram details and Unicode
  code points.
- `bagua --hexagrams` (`-H`): show the 64 Unicode hexagrams and Chinese names
  in King Wen order.
- `bagua --fortune` (`-F`): choose an index uniformly from `[0, 64)` using the
  operating system random source, then show that hexagram's name, judgment,
  and line text. Index 0 is the first hexagram in King Wen order.

Queries filter trigrams by name, natural element, symbol, pinyin, or Unicode
code point. Queries cannot be combined with `--fortune` or `--hexagrams`.

## Building

After changing the app, build the release executable and verify that version:

```sh
cargo build --release
./target/release/bagua --help
```

Do not use `target/debug/bagua` when verifying the runnable app; it may be stale.
