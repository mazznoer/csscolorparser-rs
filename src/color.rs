use core::fmt;
use core::str::FromStr;

#[cfg(not(feature = "std"))]
use num_traits::float::Float as _;

#[cfg(feature = "rust-rgb")]
use rgb::{RGB, RGBA};

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor};

use crate::utils;
use crate::utils::{AlphaFmt, FloatFmt, opaque_display};
use crate::{ParseColorError, parse};

#[cfg(feature = "named-colors")]
use crate::NAMED_COLORS;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
/// The color
pub struct Color {
    /// Red
    pub r: f32,
    /// Green
    pub g: f32,
    /// Blue
    pub b: f32,
    /// Alpha
    pub a: f32,
}

impl Color {
    /// Arguments:
    ///
    /// * `r`: Red value [0..1]
    /// * `g`: Green value [0..1]
    /// * `b`: Blue value [0..1]
    /// * `a`: Alpha value [0..1]
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Arguments:
    ///
    /// * `r`: Red value [0..255]
    /// * `g`: Green value [0..255]
    /// * `b`: Blue value [0..255]
    /// * `a`: Alpha value [0..255]
    pub const fn from_rgba8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: a as f32 / 255.0,
        }
    }

    /// Arguments:
    ///
    /// * `r`: Red value [0..1]
    /// * `g`: Green value [0..1]
    /// * `b`: Blue value [0..1]
    /// * `a`: Alpha value [0..1]
    pub fn from_linear_rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self::new(
            utils::linear_to_srgb(r),
            utils::linear_to_srgb(g),
            utils::linear_to_srgb(b),
            a,
        )
    }

    /// Arguments:
    ///
    /// * `r`: Red value [0..255]
    /// * `g`: Green value [0..255]
    /// * `b`: Blue value [0..255]
    /// * `a`: Alpha value [0..255]
    pub fn from_linear_rgba8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self::from_linear_rgba(
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
            a as f32 / 255.0,
        )
    }

    /// Arguments:
    ///
    /// * `h`: Hue angle [0..360]
    /// * `s`: Saturation [0..1]
    /// * `v`: Value [0..1]
    /// * `a`: Alpha [0..1]
    pub const fn from_hsva(h: f32, s: f32, v: f32, a: f32) -> Self {
        let [r, g, b] = utils::hsv_to_rgb(h, s, v);
        Self::new(r, g, b, a)
    }

    /// Arguments:
    ///
    /// * `h`: Hue angle [0..360]
    /// * `s`: Saturation [0..1]
    /// * `l`: Lightness [0..1]
    /// * `a`: Alpha [0..1]
    pub const fn from_hsla(h: f32, s: f32, l: f32, a: f32) -> Self {
        let [r, g, b] = utils::hsl_to_rgb(h, s, l);
        Self::new(r, g, b, a)
    }

    /// Arguments:
    ///
    /// * `h`: Hue angle [0..360]
    /// * `w`: Whiteness [0..1]
    /// * `b`: Blackness [0..1]
    /// * `a`: Alpha [0..1]
    pub const fn from_hwba(h: f32, w: f32, b: f32, a: f32) -> Self {
        let [r, g, b] = utils::hwb_to_rgb(h, w, b);
        Self::new(r, g, b, a)
    }

    /// Arguments:
    ///
    /// * `l`: Perceived lightness
    /// * `a`: How green/red the color is
    /// * `b`: How blue/yellow the color is
    /// * `alpha`: Alpha [0..1]
    pub fn from_oklaba(l: f32, a: f32, b: f32, alpha: f32) -> Self {
        let [r, g, b] = utils::oklab_to_linear_rgb(l, a, b);
        Self::from_linear_rgba(r, g, b, alpha)
    }

    /// Arguments:
    ///
    /// * `l`: Perceived lightness
    /// * `c`: Chroma
    /// * `h`: Hue angle in radians
    /// * `alpha`: Alpha [0..1]
    pub fn from_oklcha(l: f32, c: f32, h: f32, alpha: f32) -> Self {
        Self::from_oklaba(l, c * h.cos(), c * h.sin(), alpha)
    }

    /// Arguments:
    ///
    /// * `l`: Lightness
    /// * `a`: Distance along the `a` axis
    /// * `b`: Distance along the `b` axis
    /// * `alpha`: Alpha [0..1]
    pub fn from_laba(l: f32, a: f32, b: f32, alpha: f32) -> Self {
        let [r, g, b] = utils::lab_to_linear_rgb(l, a, b);
        Self::from_linear_rgba(r, g, b, alpha)
    }

    /// Arguments:
    ///
    /// * `l`: Lightness
    /// * `c`: Chroma
    /// * `h`: Hue angle in radians
    /// * `alpha`: Alpha [0..1]
    pub fn from_lcha(l: f32, c: f32, h: f32, alpha: f32) -> Self {
        Self::from_laba(l, c * h.cos(), c * h.sin(), alpha)
    }

    /// XYZ D50
    pub fn from_xyz_d50(x: f32, y: f32, z: f32, alpha: f32) -> Self {
        let [r, g, b] = utils::xyz_d50_to_linear_rgb(x, y, z);
        Self::from_linear_rgba(r, g, b, alpha)
    }

    /// XYZ D65
    pub fn from_xyz_d65(x: f32, y: f32, z: f32, alpha: f32) -> Self {
        let [r, g, b] = utils::xyz_d65_to_linear_rgb(x, y, z);
        Self::from_linear_rgba(r, g, b, alpha)
    }

    /// Rec 2020
    pub fn from_rec2020(r: f32, g: f32, b: f32, alpha: f32) -> Self {
        let rgb = utils::rec2020_to_srgb(r, g, b);
        Self::new(rgb[0], rgb[1], rgb[2], alpha)
    }

    /// A98 RGB
    pub fn from_a98_rgb(r: f32, g: f32, b: f32, alpha: f32) -> Self {
        let lrgb = utils::a98_to_linear_srgb(r, g, b);
        Self::from_linear_rgba(lrgb[0], lrgb[1], lrgb[2], alpha)
    }

    /// Display P3
    pub fn from_display_p3(r: f32, g: f32, b: f32, alpha: f32) -> Self {
        let lrgb = utils::display_p3_to_linear_srgb(r, g, b);
        Self::from_linear_rgba(lrgb[0], lrgb[1], lrgb[2], alpha)
    }

    /// Display P3 Linear
    pub fn from_display_p3_linear(r: f32, g: f32, b: f32, alpha: f32) -> Self {
        let lrgb = utils::linear_display_p3_to_linear_srgb(r, g, b);
        Self::from_linear_rgba(lrgb[0], lrgb[1], lrgb[2], alpha)
    }

    /// Prophoto RGB
    pub fn from_prophoto_rgb(r: f32, g: f32, b: f32, alpha: f32) -> Self {
        let rgb = utils::prophoto_to_srgb(r, g, b);
        Self::new(rgb[0], rgb[1], rgb[2], alpha)
    }

    /// Create color from CSS color string.
    ///
    /// # Examples
    /// ```
    /// use csscolorparser::Color;
    /// # use core::error::Error;
    /// # fn main() -> Result<(), Box<dyn Error>> {
    ///
    /// let c = Color::from_html("rgb(255,0,0)")?;
    ///
    /// assert_eq!(c.to_array(), [1.0, 0.0, 0.0, 1.0]);
    /// assert_eq!(c.to_rgba8(), [255, 0, 0, 255]);
    /// assert_eq!(c.to_css_hex().to_string(), "#ff0000");
    /// assert_eq!(c.to_css_rgb().to_string(), "rgb(255 0 0)");
    /// # Ok(())
    /// # }
    /// ```
    pub fn from_html<S: AsRef<str>>(s: S) -> Result<Self, ParseColorError> {
        parse(s.as_ref())
    }

    /// Restricts R, G, B, A values to the range [0..1].
    #[must_use = "method returns a new Color and does not mutate the original Color"]
    pub const fn clamp(&self) -> Self {
        Self {
            r: if self.r.is_nan() {
                0.0
            } else {
                self.r.clamp(0.0, 1.0)
            },
            g: if self.g.is_nan() {
                0.0
            } else {
                self.g.clamp(0.0, 1.0)
            },
            b: if self.b.is_nan() {
                0.0
            } else {
                self.b.clamp(0.0, 1.0)
            },
            a: if self.a.is_nan() {
                0.0
            } else {
                self.a.clamp(0.0, 1.0)
            },
        }
    }

    /// Returns name if there is a name for this color.
    ///
    /// **Note:** It ignores transparency (alpha value).
    ///
    /// ```
    /// use csscolorparser::Color;
    ///
    /// assert_eq!(Color::from_rgba8(255, 0, 0, 255).name(), Some("red"));
    /// assert_eq!(Color::from_rgba8(238, 130, 238, 255).name(), Some("violet"));
    /// assert_eq!(Color::from_rgba8(90, 150, 200, 255).name(), None);
    /// ```
    #[cfg(feature = "named-colors")]
    pub fn name(&self) -> Option<&'static str> {
        let rgb = &self.to_rgba8()[0..3];
        for (&k, v) in NAMED_COLORS.entries() {
            if v == rgb {
                return Some(k.as_str());
            }
        }
        None
    }

    /// Returns: `[r, g, b, a]`
    ///
    /// * Red, green, blue and alpha in the range [0..1]
    pub const fn to_array(&self) -> [f32; 4] {
        [
            self.r.clamp(0.0, 1.0),
            self.g.clamp(0.0, 1.0),
            self.b.clamp(0.0, 1.0),
            self.a.clamp(0.0, 1.0),
        ]
    }

    /// Returns: `[r, g, b, a]`
    ///
    /// * Red, green, blue and alpha in the range [0..255]
    pub const fn to_rgba8(&self) -> [u8; 4] {
        [
            (self.r * 255.0 + 0.5) as u8,
            (self.g * 255.0 + 0.5) as u8,
            (self.b * 255.0 + 0.5) as u8,
            (self.a * 255.0 + 0.5) as u8,
        ]
    }

    /// Returns: `[r, g, b, a]`
    ///
    /// * Red, green, blue and alpha in the range [0..65535]
    pub const fn to_rgba16(&self) -> [u16; 4] {
        [
            (self.r * 65535.0 + 0.5) as u16,
            (self.g * 65535.0 + 0.5) as u16,
            (self.b * 65535.0 + 0.5) as u16,
            (self.a * 65535.0 + 0.5) as u16,
        ]
    }

    /// Returns: `[h, s, v, a]`
    ///
    /// * `h`: Hue angle [0..360]
    /// * `s`: Saturation [0..1]
    /// * `v`: Value [0..1]
    /// * `a`: Alpha [0..1]
    pub const fn to_hsva(&self) -> [f32; 4] {
        let [h, s, v] = utils::rgb_to_hsv(
            self.r.clamp(0.0, 1.0),
            self.g.clamp(0.0, 1.0),
            self.b.clamp(0.0, 1.0),
        );
        [
            h,
            s.clamp(0.0, 1.0),
            v.clamp(0.0, 1.0),
            self.a.clamp(0.0, 1.0),
        ]
    }

    /// Returns: `[h, s, l, a]`
    ///
    /// * `h`: Hue angle [0..360]
    /// * `s`: Saturation [0..1]
    /// * `l`: Lightness [0..1]
    /// * `a`: Alpha [0..1]
    pub const fn to_hsla(&self) -> [f32; 4] {
        let [h, s, l] = utils::rgb_to_hsl(
            self.r.clamp(0.0, 1.0),
            self.g.clamp(0.0, 1.0),
            self.b.clamp(0.0, 1.0),
        );
        [
            h,
            s.clamp(0.0, 1.0),
            l.clamp(0.0, 1.0),
            self.a.clamp(0.0, 1.0),
        ]
    }

    /// Returns: `[h, w, b, a]`
    ///
    /// * `h`: Hue angle [0..360]
    /// * `w`: Whiteness [0..1]
    /// * `b`: Blackness [0..1]
    /// * `a`: Alpha [0..1]
    pub const fn to_hwba(&self) -> [f32; 4] {
        let [h, w, b] = utils::rgb_to_hwb(
            self.r.clamp(0.0, 1.0),
            self.g.clamp(0.0, 1.0),
            self.b.clamp(0.0, 1.0),
        );
        [
            h,
            w.clamp(0.0, 1.0),
            b.clamp(0.0, 1.0),
            self.a.clamp(0.0, 1.0),
        ]
    }

    /// Returns: `[r, g, b, a]`
    ///
    /// * Red, green, blue and alpha in the range [0..1]
    pub fn to_linear_rgba(&self) -> [f32; 4] {
        [
            utils::srgb_to_linear(self.r),
            utils::srgb_to_linear(self.g),
            utils::srgb_to_linear(self.b),
            self.a,
        ]
    }

    #[deprecated]
    /// Returns: `[r, g, b, a]`
    ///
    /// * Red, green, blue and alpha in the range [0..255]
    pub fn to_linear_rgba_u8(&self) -> [u8; 4] {
        let [r, g, b, a] = self.to_linear_rgba();
        [
            (r * 255.0).round() as u8,
            (g * 255.0).round() as u8,
            (b * 255.0).round() as u8,
            (a * 255.0).round() as u8,
        ]
    }

    /// Returns: `[l, a, b, alpha]`
    pub fn to_oklaba(&self) -> [f32; 4] {
        let [r, g, b, _] = self.to_linear_rgba();
        let [l, a, b] = utils::linear_rgb_to_oklab(r, g, b);
        [l, a, b, self.a.clamp(0.0, 1.0)]
    }

    /// Returns: `[l, c, h, alpha]`
    pub fn to_oklcha(&self) -> [f32; 4] {
        let [l, a, b, alpha] = self.to_oklaba();
        let c = (a * a + b * b).sqrt();
        let h = utils::hue_from_ab(a, b, c, utils::OKLCH_EPSILON);
        [l, c, h, alpha]
    }

    /// Returns: `[l, a, b, alpha]`
    pub fn to_laba(&self) -> [f32; 4] {
        let [r, g, b, alpha] = self.to_linear_rgba();
        let [l, a, b] = utils::linear_rgb_to_lab(r, g, b);
        [l, a, b, alpha.clamp(0.0, 1.0)]
    }

    /// Returns: `[l, c, h, alpha]`
    pub fn to_lcha(&self) -> [f32; 4] {
        let [l, a, b, alpha] = self.to_laba();
        let c = (a * a + b * b).sqrt();
        let h = utils::hue_from_ab(a, b, c, utils::LCH_EPSILON);
        [l, c, h, alpha.clamp(0.0, 1.0)]
    }

    /// Returns: `[x, y, z, alpha]`
    pub fn to_xyz_d50(&self) -> [f32; 4] {
        let [r, g, b, alpha] = self.to_linear_rgba();
        let [x, y, z] = utils::linear_rgb_to_xyz_d50(r, g, b);
        [x, y, z, alpha]
    }

    /// Returns: `[x, y, z, alpha]`
    pub fn to_xyz_d65(&self) -> [f32; 4] {
        let [r, g, b, alpha] = self.to_linear_rgba();
        let [x, y, z] = utils::linear_rgb_to_xyz_d65(r, g, b);
        [x, y, z, alpha]
    }

    /// Convert to Rec 2020
    pub fn to_rec2020(&self) -> [f32; 4] {
        let [r, g, b] = utils::srgb_to_rec2020(self.r, self.g, self.b);
        [r, g, b, self.a]
    }

    /// Convert to A98 RGB
    pub fn to_a98_rgb(&self) -> [f32; 4] {
        let [r, g, b, alpha] = self.to_linear_rgba();
        let a98 = utils::linear_srgb_to_a98(r, g, b);
        [a98[0], a98[1], a98[2], alpha]
    }

    /// Convert to Display P3
    pub fn to_display_p3(&self) -> [f32; 4] {
        let [r, g, b, alpha] = self.to_linear_rgba();
        let p3 = utils::linear_srgb_to_display_p3(r, g, b);
        [p3[0], p3[1], p3[2], alpha]
    }

    /// Convert to Display P3 Linear
    pub fn to_display_p3_linear(&self) -> [f32; 4] {
        let [r, g, b, alpha] = self.to_linear_rgba();
        let p3 = utils::linear_srgb_to_linear_display_p3(r, g, b);
        [p3[0], p3[1], p3[2], alpha]
    }

    /// Convert to Prophoto RGB
    pub fn to_prophoto_rgb(&self) -> [f32; 4] {
        let [r, g, b] = utils::srgb_to_prophoto(self.r, self.g, self.b);
        [r, g, b, self.a]
    }

    /// Get CSS RGB hexadecimal color representation
    pub const fn to_css_hex(&self) -> impl fmt::Display + fmt::Debug + '_ {
        opaque_display!("{}", self)
    }

    /// Get CSS `rgb()` color representation
    pub const fn to_css_rgb(&self) -> impl fmt::Display + fmt::Debug + '_ {
        let [r, g, b, _] = self.to_rgba8();
        opaque_display!("rgb({r} {g} {b}{})", AlphaFmt(self.a))
    }

    /// Get CSS `hsl()` color representation
    pub fn to_css_hsl(&self) -> impl fmt::Display + fmt::Debug + '_ {
        let [h, s, l, alpha] = self.to_hsla();
        let h = FloatFmt(h);
        let s = FloatFmt(s * 100.0);
        let l = FloatFmt(l * 100.0);
        opaque_display!("hsl({h} {s}% {l}%{})", AlphaFmt(alpha))
    }

    /// Get CSS `hwb()` color representation
    pub fn to_css_hwb(&self) -> impl fmt::Display + fmt::Debug + '_ {
        let [h, w, b, alpha] = self.to_hwba();
        let h = FloatFmt(h);
        let w = FloatFmt(w * 100.0);
        let b = FloatFmt(b * 100.0);
        opaque_display!("hwb({h} {w}% {b}%{})", AlphaFmt(alpha))
    }

    /// Get CSS `oklab()` color representation
    pub fn to_css_oklab(&self) -> impl fmt::Display + fmt::Debug + '_ {
        let [l, a, b, alpha] = self.to_oklaba();
        let l = FloatFmt(l);
        let a = FloatFmt(a);
        let b = FloatFmt(b);
        opaque_display!("oklab({l:.5} {a:.5} {b:.5}{})", AlphaFmt(alpha))
    }

    /// Get CSS `oklch()` color representation
    pub fn to_css_oklch(&self) -> impl fmt::Display + fmt::Debug + '_ {
        let [l, c, h, alpha] = self.to_oklcha();
        let l = FloatFmt(l);
        let c = FloatFmt(c);
        let h = FloatFmt(utils::normalize_angle(h.to_degrees()));
        opaque_display!("oklch({l:.5} {c:.5} {h}{})", AlphaFmt(alpha))
    }

    /// Get CSS `lab()` color representation
    pub fn to_css_lab(&self) -> impl fmt::Display + fmt::Debug + '_ {
        let [l, a, b, alpha] = self.to_laba();
        let l = FloatFmt(l);
        let a = FloatFmt(a);
        let b = FloatFmt(b);
        opaque_display!("lab({l} {a} {b}{})", AlphaFmt(alpha))
    }

    /// Get CSS `lch()` color representation
    pub fn to_css_lch(&self) -> impl fmt::Display + fmt::Debug + '_ {
        let [l, c, h, alpha] = self.to_lcha();
        let l = FloatFmt(l);
        let c = FloatFmt(c);
        let h = FloatFmt(utils::normalize_angle(h.to_degrees()));
        opaque_display!("lch({l} {c} {h}{})", AlphaFmt(alpha))
    }

    /// Get CSS `color(srgb ...)` color representation
    pub const fn to_css_color_srgb(&self) -> impl fmt::Display + fmt::Debug + '_ {
        let r = FloatFmt(self.r);
        let g = FloatFmt(self.g);
        let b = FloatFmt(self.b);
        let a = AlphaFmt(self.a);
        opaque_display!("color(srgb {r} {g} {b}{a})")
    }

    /// Blend this color with the other one, in the RGB color-space. `t` in the range [0..1].
    pub const fn interpolate_rgb(&self, other: &Color, t: f32) -> Self {
        Self {
            r: self.r + t * (other.r - self.r),
            g: self.g + t * (other.g - self.g),
            b: self.b + t * (other.b - self.b),
            a: self.a + t * (other.a - self.a),
        }
    }

    /// Blend this color with the other one, in the linear RGB color-space. `t` in the range [0..1].
    pub fn interpolate_linear_rgb(&self, other: &Color, t: f32) -> Self {
        let [r1, g1, b1, a1] = self.to_linear_rgba();
        let [r2, g2, b2, a2] = other.to_linear_rgba();
        Self::from_linear_rgba(
            r1 + t * (r2 - r1),
            g1 + t * (g2 - g1),
            b1 + t * (b2 - b1),
            a1 + t * (a2 - a1),
        )
    }

    /// Blend this color with the other one, in the HSV color-space. `t` in the range [0..1].
    pub const fn interpolate_hsv(&self, other: &Color, t: f32) -> Self {
        let [h1, s1, v1, a1] = self.to_hsva();
        let [h2, s2, v2, a2] = other.to_hsva();
        let (h1, h2) = utils::fill_powerless_hue((h1, s1), (h2, s2), utils::HSV_ACHROMATIC);
        Self::from_hsva(
            utils::interp_angle(h1, h2, t),
            s1 + t * (s2 - s1),
            v1 + t * (v2 - v1),
            a1 + t * (a2 - a1),
        )
    }

    /// Blend this color with the other one, in the [Oklab](https://bottosson.github.io/posts/oklab/) color-space. `t` in the range [0..1].
    pub fn interpolate_oklab(&self, other: &Color, t: f32) -> Self {
        let [l1, a1, b1, alpha1] = self.to_oklaba();
        let [l2, a2, b2, alpha2] = other.to_oklaba();
        Self::from_oklaba(
            l1 + t * (l2 - l1),
            a1 + t * (a2 - a1),
            b1 + t * (b2 - b1),
            alpha1 + t * (alpha2 - alpha1),
        )
    }

    /// Blend this color with the other one, in the Lab color-space. `t` in the range [0..1].
    pub fn interpolate_lab(&self, other: &Color, t: f32) -> Self {
        let [l1, a1, b1, alpha1] = self.to_laba();
        let [l2, a2, b2, alpha2] = other.to_laba();
        Self::from_laba(
            l1 + t * (l2 - l1),
            a1 + t * (a2 - a1),
            b1 + t * (b2 - b1),
            alpha1 + t * (alpha2 - alpha1),
        )
    }

    /// Blend this color with the other one, in the LCH color-space. `t` in the range [0..1].
    pub fn interpolate_lch(&self, other: &Color, t: f32) -> Self {
        let [l1, c1, h1, alpha1] = self.to_lcha();
        let [l2, c2, h2, alpha2] = other.to_lcha();
        let (h1, h2) = utils::fill_powerless_hue((h1, c1), (h2, c2), utils::LCH_ACHROMATIC);
        Self::from_lcha(
            l1 + t * (l2 - l1),
            c1 + t * (c2 - c1),
            utils::interp_angle_rad(h1, h2, t),
            alpha1 + t * (alpha2 - alpha1),
        )
    }
}

impl Default for Color {
    fn default() -> Self {
        Self {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let [r, g, b, a] = self.to_rgba8();
        write!(f, "#{r:02x}{g:02x}{b:02x}")?;
        if a < 255 {
            write!(f, "{a:02x}")
        } else {
            Ok(())
        }
    }
}

impl core::hash::Hash for Color {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        // `Color` derives `PartialEq`, which uses `f32` equality. Since
        // `0.0 == -0.0`, two colors that differ only in the sign of a zero
        // channel compare equal and must therefore hash equally (the `Hash`
        // contract: `a == b` implies `hash(a) == hash(b)`). Hashing the raw
        // bits directly breaks this because `0.0` and `-0.0` have different
        // bit patterns, so normalize signed zeros before hashing.
        canonical_bits(self.r).hash(state);
        canonical_bits(self.g).hash(state);
        canonical_bits(self.b).hash(state);
        canonical_bits(self.a).hash(state);
    }
}

/// Returns the bit pattern of `x` with `-0.0` normalized to `+0.0`, so that
/// values that compare equal under `PartialEq` hash to the same bits.
#[inline]
fn canonical_bits(x: f32) -> u32 {
    if x == 0.0 { 0 } else { x.to_bits() }
}

impl FromStr for Color {
    type Err = ParseColorError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse(s)
    }
}

impl TryFrom<&str> for Color {
    type Error = ParseColorError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        parse(s)
    }
}

impl From<(f32, f32, f32, f32)> for Color {
    fn from((r, g, b, a): (f32, f32, f32, f32)) -> Self {
        Self { r, g, b, a }
    }
}

impl From<(f32, f32, f32)> for Color {
    fn from((r, g, b): (f32, f32, f32)) -> Self {
        Self { r, g, b, a: 1.0 }
    }
}

impl From<[f32; 4]> for Color {
    fn from([r, g, b, a]: [f32; 4]) -> Self {
        Self { r, g, b, a }
    }
}

impl From<[f32; 3]> for Color {
    fn from([r, g, b]: [f32; 3]) -> Self {
        Self { r, g, b, a: 1.0 }
    }
}

impl From<[f64; 4]> for Color {
    fn from([r, g, b, a]: [f64; 4]) -> Self {
        Self {
            r: r as f32,
            g: g as f32,
            b: b as f32,
            a: a as f32,
        }
    }
}

impl From<[f64; 3]> for Color {
    fn from([r, g, b]: [f64; 3]) -> Self {
        Self {
            r: r as f32,
            g: g as f32,
            b: b as f32,
            a: 1.0,
        }
    }
}

impl From<(u8, u8, u8, u8)> for Color {
    fn from((r, g, b, a): (u8, u8, u8, u8)) -> Self {
        Self::from_rgba8(r, g, b, a)
    }
}

impl From<(u8, u8, u8)> for Color {
    fn from((r, g, b): (u8, u8, u8)) -> Self {
        Self::from_rgba8(r, g, b, 255)
    }
}

impl From<[u8; 4]> for Color {
    fn from([r, g, b, a]: [u8; 4]) -> Self {
        Self::from_rgba8(r, g, b, a)
    }
}

impl From<[u8; 3]> for Color {
    fn from([r, g, b]: [u8; 3]) -> Self {
        Self::from_rgba8(r, g, b, 255)
    }
}

/// Convert rust-rgb's `RGB<f32>` type into `Color`.
#[cfg(feature = "rust-rgb")]
impl From<RGB<f32>> for Color {
    fn from(item: RGB<f32>) -> Self {
        Self::new(item.r, item.g, item.b, 1.0)
    }
}

/// Convert rust-rgb's `RGBA<f32>` type into `Color`.
#[cfg(feature = "rust-rgb")]
impl From<RGBA<f32>> for Color {
    fn from(item: RGBA<f32>) -> Self {
        Self::new(item.r, item.g, item.b, item.a)
    }
}

/// Implement Serde serialization into HEX string
#[cfg(feature = "serde")]
impl Serialize for Color {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// Implement Serde deserialization from string
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(ColorVisitor)
    }
}

#[cfg(feature = "serde")]
struct ColorVisitor;

#[cfg(feature = "serde")]
impl Visitor<'_> for ColorVisitor {
    type Value = Color;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a valid css color")
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        Color::from_str(v).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod t {
    #[cfg(any(feature = "serde", feature = "rust-rgb"))]
    use super::*;

    #[cfg(feature = "rust-rgb")]
    #[test]
    fn rust_rgb() {
        let rgb = RGB::new(0.0, 0.5, 1.0);
        assert_eq!(Color::new(0.0, 0.5, 1.0, 1.0), Color::from(rgb));

        let rgba = RGBA::new(1.0, 0.5, 0.0, 0.5);
        assert_eq!(Color::new(1.0, 0.5, 0.0, 0.5), Color::from(rgba));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_serialize() {
        let test_data = [
            "#000000",
            "#ffffff",
            "#71fe15",
            "#d6e3c9",
            "#ff000000",
            "#ffff8080",
            "#6b9fa203",
            "#0e5e0be6",
            "#84f9a716",
        ];
        for s in test_data {
            let color = parse(s).unwrap();
            serde_test::assert_ser_tokens(&color, &[serde_test::Token::Str(s)]);
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_deserialize() {
        let col = Color::new(0.0, 1.0, 0.0, 1.0);
        serde_test::assert_de_tokens(&col, &[serde_test::Token::Str("#00ff00")]);
        serde_test::assert_de_tokens(&col, &[serde_test::Token::Str("rgb(0 255 0)")]);

        #[cfg(feature = "named-colors")]
        {
            serde_test::assert_de_tokens(&col, &[serde_test::Token::Str("lime")]);

            let col = Color::new(1.0, 0.0, 0.0, 1.0);
            serde_test::assert_de_tokens(&col, &[serde_test::Token::Str("red")]);

            let col = Color::new(1.0, 1.0, 0.0, 1.0);
            serde_test::assert_de_tokens(&col, &[serde_test::Token::Str("yellow")]);
        }
    }
}
