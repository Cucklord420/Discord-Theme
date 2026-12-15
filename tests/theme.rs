// SPDX-License-Identifier: AGPL-3.0-only
//! Offline checks for this override sheet. Prettier checks CSS syntax separately.
const CSS: &str = include_str!("../theme.css");

fn declarations() -> String {
    let mut css = String::new();
    let mut rest = CSS;
    while let Some((before, comment)) = rest.split_once("/*") {
        css.push_str(before);
        rest = comment
            .split_once("*/")
            .expect("unterminated CSS comment")
            .1;
    }
    css.push_str(rest);
    css.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn imports_and_image_sources_match_the_reviewed_inventory() {
    let css = declarations();
    let pin = "https://raw.githubusercontent.com/ClearVision/ClearVision-v7/f4dababa725309de554ad1aa46291003406a3d1e";
    let imports = format!(r#"@import url("{pin}/main.css"); @import url("{pin}/vencord.css");"#);
    assert!(
        css.starts_with(&imports),
        "review the pinned import pair and order"
    );
    assert_eq!(css.matches("@import").count(), 2);
    for (property, id) in [
        ("background-image", "XSOBwhH"),
        ("user-popout-image", "Vba2eQh"),
        ("user-modal-image", "gGlA6Od"),
        ("home-icon", "mg6Y8LT"),
    ] {
        let expected = format!(r#"--{property}: url("https://i.imgur.com/{id}.jpg");"#);
        assert!(
            css.contains(&expected),
            "review --{property} and its source"
        );
    }
    assert_eq!(css.matches("url(").count(), 6);
}

#[test]
fn only_the_pinned_credit_pseudo_elements_are_suppressed() {
    let css = declarations();
    let mut selectors = Vec::new();
    for rule in css.split('}') {
        let Some((selector, properties)) = rule.rsplit_once('{') else {
            continue;
        };
        if properties.contains("content: none") {
            assert_eq!(properties.trim(), "content: none !important;");
            selectors.extend(selector.split(',').map(str::trim));
        }
    }
    selectors.sort_unstable();
    assert_eq!(
        selectors,
        [
            "#app-mount .info_C_Rpm7::after",
            "#app-mount .leading_3zSH5d::after",
            "#app-mount .leading_3zSH5d::before",
        ]
    );
    assert!(!css.to_ascii_lowercase().contains("[href*=\"clearvision\"]"));
    assert!(!css
        .to_ascii_lowercase()
        .contains("[class*=\"clearvision\"]"));
}

#[test]
fn modal_overlay_distinguishes_the_app_backdrop_from_the_header() {
    let css = declarations().replace(' ', "");
    assert!(
        css.contains("#app-mount:has(.backdrop__78332,[class*=\"backdrop-\"])::after{opacity:1;")
    );
    assert!(!css.contains("backdrop_Y0eJLL"));
    let (_, overlay) = css.split_once("#app-mount::after{").unwrap();
    let (properties, _) = overlay.split_once('}').unwrap();
    assert!(properties.contains("pointer-events:none;"));
    assert!(properties.contains("opacity:0;"));
}
