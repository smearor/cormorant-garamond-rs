//! The Cormorant Garamond typeface, embedded.
//!
//! All 10 OpenType variants of the `CormorantGaramond` text cut ship
//! as [`EmbeddedFont`] entries, feature-gated per variant so a
//! binary only carries the weights it declares - plus `all` for the
//! whole set [`CORMORANT_GARAMOND`]. The font is OFL-licensed
//! (`assets/FONT-LICENSE.txt`), upstream at
//! <https://github.com/CatharsisFonts/Cormorant>.

pub use smearor_commons_font::EmbeddedFont;
pub use smearor_commons_font::EmbeddedFonts;

/// `CormorantGaramond-Bold.otf` - bold.
#[cfg(feature = "bold")]
pub const CORMORANT_GARAMOND_BOLD: EmbeddedFont = EmbeddedFont {
    name: "CormorantGaramond-Bold.otf",
    bytes: include_bytes!("../assets/CormorantGaramond-Bold.otf"),
};

/// `CormorantGaramond-BoldItalic.otf` - bold italic.
#[cfg(feature = "bold-italic")]
pub const CORMORANT_GARAMOND_BOLD_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "CormorantGaramond-BoldItalic.otf",
    bytes: include_bytes!("../assets/CormorantGaramond-BoldItalic.otf"),
};

/// `CormorantGaramond-Italic.otf` - italic.
#[cfg(feature = "italic")]
pub const CORMORANT_GARAMOND_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "CormorantGaramond-Italic.otf",
    bytes: include_bytes!("../assets/CormorantGaramond-Italic.otf"),
};

/// `CormorantGaramond-Light.otf` - light.
#[cfg(feature = "light")]
pub const CORMORANT_GARAMOND_LIGHT: EmbeddedFont = EmbeddedFont {
    name: "CormorantGaramond-Light.otf",
    bytes: include_bytes!("../assets/CormorantGaramond-Light.otf"),
};

/// `CormorantGaramond-LightItalic.otf` - light italic.
#[cfg(feature = "light-italic")]
pub const CORMORANT_GARAMOND_LIGHT_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "CormorantGaramond-LightItalic.otf",
    bytes: include_bytes!("../assets/CormorantGaramond-LightItalic.otf"),
};

/// `CormorantGaramond-Medium.otf` - medium.
#[cfg(feature = "medium")]
pub const CORMORANT_GARAMOND_MEDIUM: EmbeddedFont = EmbeddedFont {
    name: "CormorantGaramond-Medium.otf",
    bytes: include_bytes!("../assets/CormorantGaramond-Medium.otf"),
};

/// `CormorantGaramond-MediumItalic.otf` - medium italic.
#[cfg(feature = "medium-italic")]
pub const CORMORANT_GARAMOND_MEDIUM_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "CormorantGaramond-MediumItalic.otf",
    bytes: include_bytes!("../assets/CormorantGaramond-MediumItalic.otf"),
};

/// `CormorantGaramond-Regular.otf` - regular.
#[cfg(feature = "regular")]
pub const CORMORANT_GARAMOND_REGULAR: EmbeddedFont = EmbeddedFont {
    name: "CormorantGaramond-Regular.otf",
    bytes: include_bytes!("../assets/CormorantGaramond-Regular.otf"),
};

/// `CormorantGaramond-SemiBold.otf` - semi bold.
#[cfg(feature = "semi-bold")]
pub const CORMORANT_GARAMOND_SEMI_BOLD: EmbeddedFont = EmbeddedFont {
    name: "CormorantGaramond-SemiBold.otf",
    bytes: include_bytes!("../assets/CormorantGaramond-SemiBold.otf"),
};

/// `CormorantGaramond-SemiBoldItalic.otf` - semi bold italic.
#[cfg(feature = "semi-bold-italic")]
pub const CORMORANT_GARAMOND_SEMI_BOLD_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "CormorantGaramond-SemiBoldItalic.otf",
    bytes: include_bytes!("../assets/CormorantGaramond-SemiBoldItalic.otf"),
};

/// All bundled Cormorant Garamond variants.
#[cfg(feature = "all")]
pub const CORMORANT_GARAMOND: EmbeddedFonts = EmbeddedFonts::new(&[
    CORMORANT_GARAMOND_BOLD,
    CORMORANT_GARAMOND_BOLD_ITALIC,
    CORMORANT_GARAMOND_ITALIC,
    CORMORANT_GARAMOND_LIGHT,
    CORMORANT_GARAMOND_LIGHT_ITALIC,
    CORMORANT_GARAMOND_MEDIUM,
    CORMORANT_GARAMOND_MEDIUM_ITALIC,
    CORMORANT_GARAMOND_REGULAR,
    CORMORANT_GARAMOND_SEMI_BOLD,
    CORMORANT_GARAMOND_SEMI_BOLD_ITALIC,
]);
