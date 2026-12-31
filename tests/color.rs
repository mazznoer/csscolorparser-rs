use csscolorparser::Color;

#[test]
fn basic() {
    let c = Color::new(1.0, 0.0, 0.0, 1.0);
    assert_eq!(c.to_array(), [1.0, 0.0, 0.0, 1.0]);
    assert_eq!(c.to_rgba8(), [255, 0, 0, 255]);
    assert_eq!(c.to_rgba16(), [65535, 0, 0, 65535]);
    assert_eq!(c.to_rgba8(), [255, 0, 0, 255]);
    assert_eq!(c.to_css_hex().to_string(), "#ff0000");
    assert_eq!(c.to_css_rgb().to_string(), "rgb(255 0 0)");
    assert_eq!(c.to_string(), "#ff0000");
    assert_eq!(c.to_hsva(), [0.0, 1.0, 1.0, 1.0]);
    assert_eq!(c.to_hsla(), [0.0, 1.0, 0.5, 1.0]);
    assert_eq!(c.to_hwba(), [0.0, 0.0, 0.0, 1.0]);
    assert_eq!(c.to_linear_rgba(), [1.0, 0.0, 0.0, 1.0]);

    let c = Color::new(1.0, 0.0, 0.0, 0.5);
    assert_eq!(c.to_rgba8(), [255, 0, 0, 128]);
    assert_eq!(c.to_css_hex().to_string(), "#ff000080");
    assert_eq!(c.to_css_rgb().to_string(), "rgb(255 0 0 / 50%)");
    assert_eq!(c.to_string(), "#ff000080");

    let c = Color::new(0.0, 1.0, 0.0, 1.0);
    assert_eq!(c.to_hsva(), [120.0, 1.0, 1.0, 1.0]);
    assert_eq!(c.to_hsla(), [120.0, 1.0, 0.5, 1.0]);
    assert_eq!(c.to_hwba(), [120.0, 0.0, 0.0, 1.0]);

    let c = Color::new(0.0, 0.0, 1.0, 1.0);
    assert_eq!(c.to_hsva(), [240.0, 1.0, 1.0, 1.0]);
    assert_eq!(c.to_hsla(), [240.0, 1.0, 0.5, 1.0]);
    assert_eq!(c.to_hwba(), [240.0, 0.0, 0.0, 1.0]);

    let c = Color::new(0.0, 0.0, 0.6, 1.0);
    assert_eq!(c.to_hsva(), [240.0, 1.0, 0.6, 1.0]);
    assert_eq!(c.to_hsla(), [240.0, 1.0, 0.3, 1.0]);
    //assert_eq!(c.to_hwba(), [240.0, 0.0, 0.4, 1.0]);

    let c = Color::new(0.5, 0.5, 0.5, 1.0);
    assert_eq!(c.to_hsva(), [0.0, 0.0, 0.5, 1.0]);
    assert_eq!(c.to_hsla(), [0.0, 0.0, 0.5, 1.0]);
    assert_eq!(c.to_hwba(), [0.0, 0.5, 0.5, 1.0]);

    let c = Color::from_laba(0.0, 0.0, 0.0, 1.0);
    assert_eq!(c.to_rgba8(), [0, 0, 0, 255]);

    let c = Color::from_laba(100.0, 0.0, 0.0, 1.0);
    assert_eq!(c.to_rgba8(), [255, 255, 255, 255]);

    let c = Color::from_lcha(0.0, 0.0, 0.0, 1.0);
    assert_eq!(c.to_rgba8(), [0, 0, 0, 255]);

    let c = Color::from_lcha(100.0, 0.0, 0.0, 1.0);
    assert_eq!(c.to_rgba8(), [255, 255, 255, 255]);

    assert_eq!(Color::default().to_rgba8(), [0, 0, 0, 255]);

    assert_eq!(
        Color::try_from("#f00").unwrap().to_rgba8(),
        [255, 0, 0, 255]
    );

    assert_eq!(
        Color::from((1.0, 0.0, 0.0, 0.5)).to_rgba8(),
        [255, 0, 0, 128]
    );
    assert_eq!(Color::from((1.0, 0.0, 0.0)).to_rgba8(), [255, 0, 0, 255]);

    assert_eq!(Color::from((255, 0, 0, 128)).to_rgba8(), [255, 0, 0, 128]);
    assert_eq!(Color::from((255, 0, 0)).to_rgba8(), [255, 0, 0, 255]);

    assert_eq!(
        Color::from([1.0, 0.0, 0.0, 0.5]).to_rgba8(),
        [255, 0, 0, 128]
    );
    assert_eq!(Color::from([1.0, 0.0, 0.0]).to_rgba8(), [255, 0, 0, 255]);

    assert_eq!(Color::from([255, 0, 0, 128]).to_rgba8(), [255, 0, 0, 128]);
    assert_eq!(Color::from([255, 0, 0]).to_rgba8(), [255, 0, 0, 255]);

    assert_eq!(
        Color::from([0.0_f32, 1.0, 0.5, 1.0]).to_rgba8(),
        [0, 255, 128, 255]
    );
    assert_eq!(
        Color::from([0.0_f32, 1.0, 0.5]).to_rgba8(),
        [0, 255, 128, 255]
    );

    // clamping

    let c = Color::new(1.23, 0.5, -0.01, 1.01);
    assert_eq!([c.r, c.g, c.b, c.a], [1.23, 0.5, -0.01, 1.01]);
    assert_eq!(c.to_array(), [1.0, 0.5, 0.0, 1.0]);
    assert_eq!(c.to_rgba8(), [255, 128, 0, 255]);
    assert_eq!(c.to_rgba16(), [65535, 32768, 0, 65535]);

    let c = Color::new(1.23, 0.5, -0.01, 1.01).clamp();
    assert_eq!([c.r, c.g, c.b, c.a], [1.0, 0.5, 0.0, 1.0]);

    // NaN converted to zero
    let c = Color::new(f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.7093).clamp();
    assert_eq!([c.r, c.g, c.b, c.a], [0.0, 1.0, 0.0, 0.7093]);
}

#[test]
fn parser() {
    use core::str::FromStr;
    let test_data = ["#71fe15", "#d6e3c9", "#2a7719", "#b53717", "#5b0b8d"];
    for s in test_data {
        let c = Color::from_str(s).unwrap();
        assert_eq!(c.to_string(), s);

        let c = Color::try_from(s).unwrap();
        assert_eq!(c.to_string(), s);
    }
}

#[test]
fn convert_colors() {
    let colors = [
        //Color::new(1.0, 0.7, 0.1, 1.0), //
        Color::from_rgba8(255, 179, 26, 255),
        Color::from_rgba8(10, 255, 125, 0),
        Color::from_linear_rgba(0.1, 0.9, 1.0, 1.0),
        Color::from_hwba(0.0, 0.0, 0.0, 1.0),
        //Color::from_hwba(300.0, 0.1, 0.3, 1.0),
        Color::from_hsva(120.0, 0.3, 0.2, 0.1),
        Color::from_hsla(120.0, 0.3, 0.2, 1.0),
    ];
    for (i, col) in colors.iter().enumerate() {
        println!("{i} -> {col}, {}", col.to_css_rgb());

        let [a, b, c, d] = col.to_linear_rgba();
        let x = Color::from_linear_rgba(a, b, c, d);
        assert_eq!(col.to_string(), x.to_string());

        let [a, b, c, d] = col.to_oklaba();
        let x = Color::from_oklaba(a, b, c, d);
        assert_eq!(col.to_string(), x.to_string());
    }

    let data = [
        "#000000",
        "#ffffff",
        "#999999",
        "#7f7f7f",
        "#ff0000",
        "#fa8072",
        "#87ceeb",
        "#ff6347",
        "#ee82ee",
        "#9acd32",
        "#0aff7d",
        "#09ff7d",
        "#ffb31a",
        "#0aff7d",
        "#09ff7d",
        "#825dfa6d",
        "#abc5679b",
    ];
    for s in data {
        let col = csscolorparser::parse(s).unwrap();
        assert_eq!(s, col.to_string());

        let [a, b, c, d] = col.to_rgba8();
        let x = Color::from_rgba8(a, b, c, d);
        assert_eq!(s, x.to_string());

        let [a, b, c, d] = col.to_hsva();
        let x = Color::from_hsva(a, b, c, d);
        assert_eq!(s, x.to_string());

        let [a, b, c, d] = col.to_hsla();
        let x = Color::from_hsla(a, b, c, d);
        assert_eq!(s, x.to_string());

        let [a, b, c, d] = col.to_hwba();
        let x = Color::from_hwba(a, b, c, d);
        assert_eq!(s, x.to_string());

        let [a, b, c, d] = col.to_linear_rgba();
        let x = Color::from_linear_rgba(a, b, c, d);
        assert_eq!(s, x.to_string());

        let [a, b, c, d] = col.to_oklaba();
        let x = Color::from_oklaba(a, b, c, d);
        assert_eq!(s, x.to_string());

        let [a, b, c, d] = col.to_laba();
        let x = Color::from_laba(a, b, c, d);
        assert_eq!(s, x.to_string());

        let [a, b, c, d] = col.to_lcha();
        let x = Color::from_lcha(a, b, c, d);
        assert_eq!(s, x.to_string());
    }
}

#[test]
fn red() {
    let data = [
        Color::new(1.0, 0.0, 0.0, 1.0),
        Color::from_rgba8(255, 0, 0, 255),
        Color::from_linear_rgba(1.0, 0.0, 0.0, 1.0),
        Color::from_linear_rgba8(255, 0, 0, 255),
        Color::from_hsva(0.0, 1.0, 1.0, 1.0),
        Color::from_hsla(360.0, 1.0, 0.5, 1.0),
        Color::from_hwba(0.0, 0.0, 0.0, 1.0),
        Color::from_oklaba(
            0.6279151939969809,
            0.2249032308661071,
            0.12580287012451802,
            1.0,
        ),
        Color::from_html("#f00").unwrap(),
        Color::from_html("hsv(360,100%,100%)").unwrap(),
    ];
    for c in data {
        assert_eq!(c.to_rgba8(), [255, 0, 0, 255]);
    }
}

#[test]
fn interpolate() {
    let a = Color::new(0.0, 1.0, 0.0, 1.0);
    let b = Color::new(0.0, 0.0, 1.0, 1.0);

    assert_eq!(a.interpolate_rgb(&b, 0.0).to_rgba8(), [0, 255, 0, 255]);
    assert_eq!(a.interpolate_rgb(&b, 0.5).to_rgba8(), [0, 128, 128, 255]);
    assert_eq!(a.interpolate_rgb(&b, 1.0).to_rgba8(), [0, 0, 255, 255]);

    assert_eq!(b.interpolate_rgb(&a, 0.0).to_rgba8(), [0, 0, 255, 255]);
    assert_eq!(b.interpolate_rgb(&a, 0.5).to_rgba8(), [0, 128, 128, 255]);
    assert_eq!(b.interpolate_rgb(&a, 1.0).to_rgba8(), [0, 255, 0, 255]);

    assert_eq!(
        a.interpolate_linear_rgb(&b, 0.0).to_rgba8(),
        [0, 255, 0, 255]
    );
    assert_eq!(
        a.interpolate_linear_rgb(&b, 0.5).to_rgba8(),
        [0, 188, 188, 255]
    );
    assert_eq!(
        a.interpolate_linear_rgb(&b, 1.0).to_rgba8(),
        [0, 0, 255, 255]
    );

    assert_eq!(a.interpolate_hsv(&b, 0.0).to_rgba8(), [0, 255, 0, 255]);
    assert_eq!(a.interpolate_hsv(&b, 0.5).to_rgba8(), [0, 255, 255, 255]);
    assert_eq!(a.interpolate_hsv(&b, 1.0).to_rgba8(), [0, 0, 255, 255]);

    assert_eq!(a.interpolate_oklab(&b, 0.0).to_rgba8(), [0, 255, 0, 255]);
    assert_eq!(a.interpolate_oklab(&b, 0.5).to_rgba8(), [0, 170, 191, 255]);
    assert_eq!(a.interpolate_oklab(&b, 1.0).to_rgba8(), [0, 0, 255, 255]);

    assert_eq!(a.interpolate_lab(&b, 0.0).to_rgba8(), [0, 255, 0, 255]);
    assert_eq!(a.interpolate_lab(&b, 1.0).to_rgba8(), [0, 0, 255, 255]);

    assert_eq!(a.interpolate_lch(&b, 0.0).to_rgba8(), [0, 255, 0, 255]);
    assert_eq!(a.interpolate_lch(&b, 1.0).to_rgba8(), [0, 0, 255, 255]);
}

#[test]
fn interpolate_achromatic() {
    fn hex(c: Color) -> String {
        c.to_css_hex().to_string()
    }

    let c = |s: &str| s.parse::<Color>().unwrap();

    // white, gray and black have no hue, the hue of the other color is used
    // expected values are from coloraide 'hsv' and 'lch' interpolation
    let test_data = [
        ("#ffffff", "#0000ff", "#8080ff", "#af89ff"),
        ("#000000", "#0000ff", "#404080", "#221078"),
        ("#777777", "#ffff00", "#bbbb5e", "#bcb85c"),
        ("#808080", "#ffffff", "#c0c0c0", "#bdbdbd"),
    ];
    for (a, b, hsv, lch) in test_data {
        let (a, b) = (c(a), c(b));
        assert_eq!(hex(a.interpolate_hsv(&b, 0.5)), hsv);
        assert_eq!(hex(b.interpolate_hsv(&a, 0.5)), hsv);
        assert_eq!(hex(a.interpolate_lch(&b, 0.5)), lch);
        assert_eq!(hex(b.interpolate_lch(&a, 0.5)), lch);
    }
}

#[test]
fn const_fn() {
    #![allow(dead_code)]

    const C: Color = Color::new(1.0, 0.0, 0.0, 1.0);
    const _: Color = Color::from_rgba8(255, 0, 0, 255);
    const _: Color = Color::from_hsla(0.0, 1.0, 1.0, 1.0);
    const _: Color = Color::from_hsva(0.0, 1.0, 1.0, 1.0);
    const _: Color = Color::from_hwba(0.0, 0.0, 0.3, 1.0);

    const _: Color = C.clamp();

    const _: [f32; 4] = C.to_array();
    const _: [u8; 4] = C.to_rgba8();
    const _: [u16; 4] = C.to_rgba16();
    const _: [f32; 4] = C.to_hsla();
    const _: [f32; 4] = C.to_hsva();
    const _: [f32; 4] = C.to_hwba();

    const A: Color = Color::new(0.0, 0.0, 0.0, 1.0);

    const _: Color = A.interpolate_rgb(&C, 0.75);
    const _: Color = A.interpolate_hsv(&C, 0.75);
}

#[test]
fn hash_matches_eq_for_signed_zero() {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    fn hash(c: &Color) -> u64 {
        let mut hasher = DefaultHasher::new();
        c.hash(&mut hasher);
        hasher.finish()
    }

    // `0.0 == -0.0`, so these colors compare equal and must hash equally.
    let pos = Color::new(0.0, 0.0, 0.0, 1.0);
    let neg = Color::new(-0.0, -0.0, -0.0, 1.0);
    assert_eq!(pos, neg);
    assert_eq!(hash(&pos), hash(&neg));

    // A single negative-zero channel must not change the hash either.
    let mixed = Color::new(-0.0, 0.0, 0.0, 1.0);
    assert_eq!(pos, mixed);
    assert_eq!(hash(&pos), hash(&mixed));

    // Distinct colors should still hash distinctly here.
    let other = Color::new(0.0, 0.0, 1.0, 1.0);
    assert_ne!(pos, other);
    assert_ne!(hash(&pos), hash(&other));
}

#[test]
fn css_output_round_trip() {
    let c = Color::from_rgba8(127, 127, 127, 254);
    assert_eq!(c.to_css_rgb().to_string(), "rgb(127 127 127 / 99.608%)");
    assert_eq!(c.to_css_hsl().to_string(), "hsl(0 0% 49.804% / 99.608%)");
    assert_eq!(
        c.to_css_hwb().to_string(),
        "hwb(0 49.804% 50.196% / 99.608%)"
    );

    // Whole percentages have no decimals
    let c = Color::new(1.0, 0.0, 0.0, 0.5);
    assert_eq!(c.to_css_hsl().to_string(), "hsl(0 100% 50% / 50%)");
    assert_eq!(c.to_css_hwb().to_string(), "hwb(0 0% 0% / 50%)");

    let steps = [0, 1, 2, 51, 76, 127, 128, 200, 253, 254, 255];
    for r in steps {
        for g in steps {
            for b in steps {
                for a in [0, 1, 127, 128, 254, 255] {
                    let c = Color::from_rgba8(r, g, b, a);
                    for s in [
                        c.to_css_rgb().to_string(),
                        c.to_css_hsl().to_string(),
                        c.to_css_hwb().to_string(),
                    ] {
                        let parsed = csscolorparser::parse(&s).unwrap();
                        assert_eq!(parsed.to_rgba8(), [r, g, b, a], "{s}");
                    }
                }
            }
        }
    }
}

#[test]
fn achromatic_hue() {
    for i in 0..=255 {
        let c = Color::from_rgba8(i, i, i, 255);
        assert_eq!(c.to_oklcha()[2], 0.0, "{c}");
        assert_eq!(c.to_lcha()[2], 0.0, "{c}");
    }

    let white = Color::from_rgba8(255, 255, 255, 255);
    assert_eq!(white.to_css_oklch().to_string(), "oklch(1 0 0)");

    let test_data = [
        ("oklch(from #fff 0.7 0.2 h)", "oklch(0.7 0.2 0)"),
        ("oklch(from #808080 0.7 0.2 h)", "oklch(0.7 0.2 0)"),
        ("lch(from #333 60 50 h)", "lch(60 50 0)"),
    ];
    for (a, b) in test_data {
        let a = csscolorparser::parse(a).unwrap();
        let b = csscolorparser::parse(b).unwrap();
        assert_eq!(a.to_rgba8(), b.to_rgba8());
    }

    // The closest colors to gray keep their hue
    for [r, g, b] in [[1, 0, 0], [128, 128, 127], [255, 254, 255]] {
        let c = Color::from_rgba8(r, g, b, 255);
        assert_ne!(c.to_oklcha()[2], 0.0, "{c}");
        assert_ne!(c.to_lcha()[2], 0.0, "{c}");
    }
}
