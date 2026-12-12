# fan2jian 繁→简

[![Crates.io](https://img.shields.io/crates/v/fan2jian.svg)](https://crates.io/crates/fan2jian)
[![docs.rs](https://img.shields.io/docsrs/fan2jian)](https://docs.rs/fan2jian)
[![Downloads](https://img.shields.io/crates/d/fan2jian.svg)](https://crates.io/crates/fan2jian)
[![MSRV](https://img.shields.io/crates/msrv/fan2jian.svg)](https://crates.io/crates/fan2jian)
[![License](https://img.shields.io/crates/l/fan2jian.svg)](https://crates.io/crates/fan2jian)
[![Dependencies](https://img.shields.io/badge/dependencies-0-brightgreen.svg)](https://crates.io/crates/fan2jian/dependencies)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)

Blazing-fast **Traditional Chinese → Simplified Chinese** converter, with **zero dependencies**.

```rust
let t = "企畫 計畫 企劃 計劃 畫圖 畫畫";
assert_eq!(fan2jian::convert(t), "企划 计划 企划 计划 画图 画画");
```

## Why

- **Zero dependencies**: tables generated at compile time by `build.rs` (std only).
- **O(1) per character**: two-level page table (no hashing).
- **Phrases first**: longest match (OpenCC phrase dictionary).
- **Zero-copy**: `convert` returns a `Cow::Borrowed` when there is nothing to convert
  (English text, already simplified…).
- **100% safe**: `#![forbid(unsafe_code)]`.

## API

| Function | Description |
|---|---|
| `convert(&str) -> Cow<str>` | conversion, no allocation if nothing changes |
| `convert_into(&str, &mut String)` | appends the result to a reusable buffer |
| `convert_in_place(&mut String)` | converts in place |
| `convert_char(char) -> char` | a single character, out of context |
| `contains_traditional(&str) -> bool` | detection |

## CLI

```bash
cargo install --path .
echo "計劃" | f2j          # -> 计划
f2j file.txt > out.txt
```

Library usage example: `cargo run --example basic`.

## Data and extending

- `data/TSCharacters.txt`, `data/TSPhrases.txt`: [OpenCC](https://github.com/BYVoid/OpenCC) dictionaries (Apache-2.0, see `NOTICE`).
- `data/ExtraPhrases.txt`: your own phrases (`key<TAB>value`), which take precedence over OpenCC.
  Edit it, rerun `cargo build`: the tables are regenerated.

## Limitations

Conversion is done character by character and phrase by phrase, without semantic analysis or
word segmentation. It does not convert regional lexical variants (Taiwan / Hong Kong → mainland
vocabulary, e.g. 軟體 → 软件): that would require additional dictionaries.

## License

GPL-2.0-or-later for the code. The OpenCC dictionaries remain under Apache-2.0.

Copyright (C) 2026 Jorge Andre Castro
