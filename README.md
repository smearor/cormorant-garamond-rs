# cormorant-garamond-rs

[![Version](https://img.shields.io/badge/version-0.1.0-f5b700.svg)](https://github.com/smearor/cormorant-garamond-rs)
[![Rust Edition](https://img.shields.io/badge/rust-2024-00a1e4.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-04e762.svg)](LICENSE)
[![Font](https://img.shields.io/badge/font-OFL-dc0073.svg)](crates/cormorant-garamond/assets/FONT-LICENSE.txt)

The [Cormorant Garamond](https://github.com/CatharsisFonts/Cormorant) typeface as embedded font assets for the
Smearor ecosystem — compiled into the binary, ready for fontconfig
registration via `smearor-commons-font`.

## Usage

```toml
[dependencies]
cormorant-garamond = { git = "https://github.com/smearor/cormorant-garamond-rs", features = ["all"] }
```

```rust
cormorant_garamond::CORMORANT_GARAMOND.install_app("my-app");
```

Or a hand-picked set:

```rust
cormorant_garamond::CORMORANT_GARAMOND_MEDIUM.install(&dir);
```

## Variants

| Feature | Constant | File |
|---|---|---|
| `bold` | `CORMORANT_GARAMOND_BOLD` | `CormorantGaramond-Bold.otf` |
| `bold-italic` | `CORMORANT_GARAMOND_BOLD_ITALIC` | `CormorantGaramond-BoldItalic.otf` |
| `italic` | `CORMORANT_GARAMOND_ITALIC` | `CormorantGaramond-Italic.otf` |
| `light` | `CORMORANT_GARAMOND_LIGHT` | `CormorantGaramond-Light.otf` |
| `light-italic` | `CORMORANT_GARAMOND_LIGHT_ITALIC` | `CormorantGaramond-LightItalic.otf` |
| `medium` | `CORMORANT_GARAMOND_MEDIUM` | `CormorantGaramond-Medium.otf` |
| `medium-italic` | `CORMORANT_GARAMOND_MEDIUM_ITALIC` | `CormorantGaramond-MediumItalic.otf` |
| `regular` | `CORMORANT_GARAMOND_REGULAR` | `CormorantGaramond-Regular.otf` |
| `semi-bold` | `CORMORANT_GARAMOND_SEMI_BOLD` | `CormorantGaramond-SemiBold.otf` |
| `semi-bold-italic` | `CORMORANT_GARAMOND_SEMI_BOLD_ITALIC` | `CormorantGaramond-SemiBoldItalic.otf` |
| `all` | `CORMORANT_GARAMOND` (`EmbeddedFonts`) | the whole set |

## License

- Crate source: [MIT](LICENSE)
- Cormorant Garamond font files: [SIL Open Font License 1.1](crates/cormorant-garamond/assets/FONT-LICENSE.txt),
  upstream at <https://github.com/CatharsisFonts/Cormorant>
