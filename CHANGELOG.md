# Changelog

## [Unreleased](https://github.com/mazznoer/csscolorparser-rs/compare/v0.9.2...HEAD)

### Fixed

- `h` in relative `lch()` and `oklch()` is in the range `[0, 360)`, not `(-180, 180]`.
- `to_css_oklab()` and `to_css_oklch()` print L, a, b and C with 5 decimal places, so the output parses back to the same color.
- `color(rec2020 ...)` uses the 2.4 gamma transfer function from CSS Color 4, not the BT.2020 camera curve.
- `to_css_hsl()`, `to_css_hwb()` and the alpha in all `to_css_*()` methods print percentages with up to 3 decimal places, so the output parses back to the same color.
- `interpolate_hsv()` and `interpolate_lch()` from or to white, gray or black keep the hue of the other color.
- White, grays and black have hue 0 in `lch()` and `oklch()`, also in relative colors. It was the angle of a rounding error, such as 90 for white.

## [0.9.2]

### Added

- `Hash` trait for `Color`.

### Fixed

- Parse angle in relative formats.
- Clamp lightness in `lab`, `lch`, `oklab`, `oklch`.

## [0.9.1]

### Added

- Supports for:
    - `color(a98-rgb ...)`
    - `color(display-p3 ...)`
    - `color(display-p3-linear ...)`
    - `color(prophoto-rgb ...)`
    - `color(rec2020 ...)`
    - `color(from ... a98-rgb ...)`
    - `color(from ... display-p3 ...)`
    - `color(from ... display-p3-linear ...)`
    - `color(from ... prophoto-rgb ...)`
    - `color(from ... rec2020 ...)`
- Supports for percentange value in relative format.
- More advanced `calc()` interpreter.
- Scientific notation (e.g. `1e2`) in `calc()` expressions.

## [0.9.0]

### Added

- `parse_colors()` for parsing string containing multiple colors separated by comma.
- Supports for:
    - `color(srgb ...)`
    - `color(srgb-linear ...)`
    - `color(xyz ...)`
    - `color(xyz-d50 ...)`
    - `color(xyz-d65 ...)`
    - `color(from ... srgb ...)`
    - `color(from ... srgb-linear ...)`
    - `color(from ... xyz ...)`
    - `color(from ... xyz-d50 ...)`
    - `color(from ... xyz-d65 ...)`
- `Color::from_xyz_d50()`
- `Color::from_xyz_d65()`
- `Color.to_xyz_d50()`
- `Color.to_xyz_d65()`
- `Color.to_css_color_srgb()`

### Changed

- `Color` is now `Copy`
- `Color.to_css_*()` return `impl fmt::Display + fmt::Debug`
- `Color.clamp()`: converts NaN to zero.
- Deprecate `Color.to_linear_rgba_u8()`
- Set Rust edition to 2024

### Fixed

- `lab()`, `lch()`, `hsl()`, `hwb()` parsing.

### Removed

- Old deprecated methods.

## [0.8.4]

### Fixed

- Reject invalid hex format with plus sign.
- Reject NaN and infinite values.
- Limit relative color depth to 32.

## [0.8.3]

### Changed

- Set Rust version in Cargo.toml to 1.85.

## [0.8.2]

### Changed

- Parse `none` value in absolute color format.
- Changed `impl Display` for `Color` to hex color format.
- Remove unnecessary allocations.

## [0.8.1](https://github.com/mazznoer/csscolorparser-rs/compare/v0.8.0...v0.8.1)

### Changed

- Improvements in parser code.
- improvements of `calc()` parser for relative color format.

### Fixed

- Require `phf` only if needed.

## [0.8.0](https://github.com/mazznoer/csscolorparser-rs/compare/v0.7.2...v0.8.0)

### Added

- Support `no_std`.
- Support parsing relative color format.

### Changed

- Support for parsing lab format is always enabled now. Remove the `lab` cargo feature.
- Using `phf::OrderedMap` and `uncased` to store named colors.

## [0.7.2](https://github.com/mazznoer/csscolorparser-rs/compare/v0.7.1...v0.7.2)

### Added

- `Color::to_oklcha()`
- `Color::to_css_hex()`
- `Color::to_css_rgb()`
- `Color::to_css_hsl()`
- `Color::to_css_hwb()`
- `Color::to_css_lab()`
- `Color::to_css_lch()`
- `Color::to_css_oklab()`
- `Color::to_css_oklch()`

### Changed

- Deprecate `Color::to_hex_string()` and `Color::to_rgb_string()`

## [0.7.1](https://github.com/mazznoer/csscolorparser-rs/compare/v0.7.0...v0.7.1)

### Changed

- Remove some unnecessary allocations on parser code.

## [0.7.0](https://github.com/mazznoer/csscolorparser-rs/compare/v0.6.2...v0.7.0)

### Added

- `Color::from_oklcha()`
- Support parsing `oklab()` and `oklch()` color format.
- `Color::{from,to}_{laba,lcha}()`

### Changed

- `f64` -> `f32`
- Return type for `Color::to_{hsva,hsla,hwba,lab,lch,oklaba,linear_rgba}()` changed from tuple to array.
- Deprecate `Color::{from,to}_{lab,lch}()`, use `Color::{from,to}_{laba,lcha}()` instead.
- `NAMED_COLORS` is now public

### Removed

### Fixed

- Fix parsing `lab()` and `lch()` color format.
- Update `oklab` formula.

