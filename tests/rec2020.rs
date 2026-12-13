use csscolorparser::{Color, parse};

// CSS Color 4 (section 10.8): rec2020 uses a pure 2.4 gamma (ITU-R BT.1886).
#[test]
fn transfer_function() {
    // WPT css/css-color/rec2020-gamma-001.html
    let c = parse("color(rec2020 0.1264752 0.1264752 0.1264752)").unwrap();
    assert_eq!(c.to_css_hex().to_string(), "#141414");

    // 0.1 ^ 2.4 = 0.00398 linear = 0.0505 sRGB
    let c = parse("color(rec2020 10% 10% 10%)").unwrap();
    assert_eq!(c.to_css_hex().to_string(), "#0d0d0d");

    let [r, g, b, _] = Color::from_rgba8(20, 20, 20, 255).to_rec2020();
    for v in [r, g, b] {
        assert!((v - 0.1264752).abs() < 1e-4, "{v}");
    }
}

#[test]
fn absolute() {
    #[rustfmt::skip]
    let test_data = [
        // none
        ["#00000000", "color(rec2020 none none none / none)"],

        // bare number
        ["#660014", "color(rec2020 0.352 0.075 0.133)"],
        ["#00d527", "color(rec2020 0.096 0.801 0.332)"],
        ["#b72ca1", "color(rec2020 0.622 0.309 0.628)"],
        ["#78009d", "color(rec2020 0.428 0.137 0.61)"],
        ["#c97d9f", "color(rec2020 0.716 0.545 0.638)"],
        ["#c16a99", "color(rec2020 0.679 0.48 0.612)"],
        ["#6900c0", "color(rec2020 0.397 0.15 0.734)"],
        ["#96261c", "color(rec2020 0.511 0.26 0.183)"],
        ["#00817f", "color(rec2020 0.174 0.507 0.519)"],
        ["#5d9800", "color(rec2020 0.478 0.601 0.017)"],
        ["#aeb18e", "color(rec2020 0.697 0.707 0.596)"],
        ["#004abe", "color(rec2020 0.087 0.318 0.729)"],
        ["#00c480", "color(rec2020 0.185 0.745 0.55)"],
        ["#008f08", "color(rec2020 0.239 0.558 0.215)"],
        ["#7d00c9", "color(rec2020 0.452 0.098 0.766)"],
        ["#00606a", "color(rec2020 0.016 0.389 0.437)"],
        ["#fd00e8", "color(rec2020 0.822 0.066 0.878)"],
        ["#bafb8d", "color(rec2020 0.829 0.968 0.631)"],
        ["#00c3b5", "color(rec2020 0.033 0.74 0.722)"],
        ["#00a5b5", "color(rec2020 0.091 0.634 0.712)"],
        ["#007416", "color(rec2020 0.097 0.458 0.201)"],
        ["#d65505", "color(rec2020 0.719 0.428 0.198)"],
        ["#00ffd5", "color(rec2020 0.091 0.964 0.85)"],
        ["#dd9f00", "color(rec2020 0.788 0.659 0.222)"],
        ["#5820dc", "color(rec2020 0.378 0.225 0.831)"],

        // percentage
        ["#ff6773", "color(rec2020 99% 54% 50%)"],
        ["#dc3db1", "color(rec2020 74% 38% 69%)"],
        ["#0058ec", "color(rec2020 8% 37% 89%)"],
        ["#c4c4bb", "color(rec2020 78% 78% 75%)"],
        ["#ff2fb0", "color(rec2020 92% 41% 69%)"],
        //["#8cff00", "color(rec2020 71% 99% 3%)"],
        ["#003a5e", "color(rec2020 16% 26% 39%)"],
        ["#00f6b2", "color(rec2020 20% 92% 73%)"],
        ["#d2c400", "color(rec2020 80% 78% 21%)"],
        ["#00885d", "color(rec2020 3% 53% 41%)"],
        ["#9b7e71", "color(rec2020 59% 53% 48%)"],
        ["#00ba50", "color(rec2020 25% 71% 40%)"],
        ["#162bf2", "color(rec2020 29% 24% 91%)"],
        ["#375a3d", "color(rec2020 31% 38% 29%)"],
        ["#5f00cb", "color(rec2020 37% 1% 77%)"],
        ["#ff5cb4", "color(rec2020 93% 50% 71%)"],
        ["#f9cf00", "color(rec2020 91% 83% 33%)"],
        ["#f40065", "color(rec2020 78% 0% 42%)"],
        ["#ff698d", "color(rec2020 88% 52% 58%)"],
        ["#00d784", "color(rec2020 1% 81% 57%)"],
        ["#ff8ee1", "color(rec2020 90% 63% 87%)"],
        ["#81a997", "color(rec2020 59% 67% 62%)"],
        ["#009100", "color(rec2020 11% 56% 8%)"],
        ["#52d600", "color(rec2020 58% 82% 6%)"],
        ["#004a9c", "color(rec2020 21% 32% 61%)"],
    ];

    for [hex, s] in test_data {
        let c = parse(s);
        assert!(c.is_ok(), "{s:?}");
        assert_eq!(hex, c.unwrap().to_string(), "{s:?}");
    }
}

#[test]
fn relative() {
    #[rustfmt::skip]
    let test_data = [
        // none
        ["#00000000", "color(from #bad455 rec2020 none none none / none)"],

        // bare number
        ["#009eee", "color(from #fff rec2020 0.038 0.611 0.908)"],
        ["#bfe100", "color(from #fff rec2020 0.793 0.877 0.32)"],
        ["#caceaa", "color(from #fff rec2020 0.803 0.814 0.698)"],
        ["#d5a162", "color(from #fff rec2020 0.773 0.664 0.457)"],
        ["#ff3c9f", "color(from #fff rec2020 0.905 0.426 0.632)"],
        ["#f0005a", "color(from #fff rec2020 0.77 0.133 0.385)"],
        ["#8500fd", "color(from #fff rec2020 0.489 0.048 0.949)"],
        ["#00bbc1", "color(from #fff rec2020 0.102 0.711 0.759)"],
        ["#463300", "color(from #fff rec2020 0.286 0.248 0.086)"],
        ["#ff8726", "color(from #fff rec2020 0.897 0.604 0.302)"],
        ["#ff00ff", "color(from #fff rec2020 0.865 0.321 0.979)"],
        ["#ff0000", "color(from #fff rec2020 0.912 0.342 0.041)"],
        ["#c07830", "color(from #fff rec2020 0.679 0.523 0.291)"],
        ["#da11ae", "color(from #fff rec2020 0.725 0.307 0.676)"],
        ["#d6fefc", "color(from #fff rec2020 0.906 0.987 0.989)"],

        // percentage
        ["#b2eb00", "color(from #fff rec2020 78% 91% 20%)"],
        ["#30324d", "color(from #fff rec2020 24% 24% 33%)"],
        ["#b996b6", "color(from #fff rec2020 70% 62% 72%)"],
        ["#de4fe1", "color(from #fff rec2020 76% 43% 86%)"],
        ["#dc9f47", "color(from #fff rec2020 79% 66% 38%)"],
        ["#85debf", "color(from #fff rec2020 69% 86% 77%)"],
        ["#006cb8", "color(from #fff rec2020 27% 44% 71%)"],
        ["#be0043", "color(from #fff rec2020 62% 14% 30%)"],
        ["#cdd88c", "color(from #fff rec2020 82% 85% 61%)"],
        ["#8b00a3", "color(from #fff rec2020 48% 13% 63%)"],
        ["#009bc1", "color(from #fff rec2020 4% 60% 75%)"],
        ["#003eb1", "color(from #fff rec2020 16% 28% 68%)"],
        ["#79ffa1", "color(from #fff rec2020 73% 98% 69%)"],
        ["#cb005a", "color(from #fff rec2020 66% 14% 38%)"],
        ["#004e4e", "color(from #fff rec2020 17% 33% 34%)"],

        // keywords
        ["#bad455", "color(from #bad455 rec2020 r g b)"],
        ["#f851c6", "color(from #bad455 rec2020 g b r / alpha)"],

        // calc(...)
        ["#bad455", "color(from #bad455 rec2020 calc(r) calc(g) calc(b))"],
        ["#f851c6", "color(from #bad455 rec2020 calc(g) calc(b) calc(r))"],
        ["#adcc32", "color(from #fff rec2020 calc(0.171859 + 1.108344 / 2) calc(34.011256 / 4 - 30.810532 / 4) calc(0.182522 / 2 / 0.25))"],
        ["#adcc32", "color(from #fff rec2020 calc((12.594612 - 8.964457) / (50 / 10)) calc(8.00181 / (3.038692 + 6.961308)) calc(4.298763 + 0.988034 - 9.843506 * 0.5))"],
        ["#adcc32", "color(from #fff rec2020 calc(0.352145 + 0.284037 + 4.872375 - 4.782526) calc(2 * 0.800181 * 0.125 / 0.25) calc(0.022994 + 0.063973 + 1.390385 / 5))"],
        ["#adcc32", "color(from #fff rec2020 calc(0.726031 * 4 * 0.25) calc(0.25 * 27.54364 - 30.428645 / 5) calc((2.902179 - 2.172091) * (0.304968 + 0.195032)))"],
        ["#adcc32", "color(from #fff rec2020 calc((0.596186 + 6.664124) / (5 / 0.5)) calc(0.189427 + 0.028022 + 0.582732) calc(0.25 * 0.766716 + 0.173365))"],
        ["#cae400", "color(from #9f58ea rec2020 calc((r - 0.025892) * (0.154006 + 1.298056)) calc(g + 0.235659 * 2) calc(0.582106 + 1.347409 - (0.697347 + b)))"],
        ["#46fa49", "color(from #44bd6c rec2020 calc(11.71817 / 10 - r) calc((g - 0.436027) * 3.200724) calc(6.003976 / 2 - (3.045807 - b)))"],
        ["#c1e530", "color(from #87584a rec2020 calc(r + 0.230658 + 0.077564) calc(g + 0.496962) calc((1.21911 + b) * (0.007595 + 0.242405)))"],
        ["#99cc4f", "color(from #97f494 rec2020 calc(2.904124 * 0.177257 / r) calc(1.600362 / (g + 1.07399)) calc(b - 0.369854 + 4.424428 - 4.275512))"],
        ["#b3df5f", "color(from #2e91d9 rec2020 calc((1.096895 + r) * (0.397948 + 0.102052)) calc(g + 0.270747 + 0.018761) calc(20 / 5 * (b - 0.712954)))"],
    ];

    for [hex, s] in test_data {
        let c = parse(s);
        assert!(c.is_ok(), "{s:?}");
        assert_eq!(hex, c.unwrap().to_string(), "{s:?}");
    }
}
