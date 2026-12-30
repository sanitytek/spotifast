//! What keeps this fork apart from an installed Spotifast. These run against
//! the library as the app uses it, not the unit-test build, where
//! `fork::UPDATES` is on for the original's own tests.

use spotifast::{fork, i18n, paths, settings, theme, updates};

#[test]
fn it_never_updates_itself() {
    const { assert!(!fork::UPDATES) };
    assert!(updates::updater(&settings::ProxyConfig::Off).is_err());
    assert!(!updates::install_kept(true, None, Vec::new()));
}

#[test]
fn it_shares_no_folder_with_the_original() {
    let Some(original) = directories::ProjectDirs::from("me", "paolino", "spotifast") else {
        return;
    };
    let ours = paths::AppDirs::installed();
    for folder in [&ours.config, &ours.state, &ours.cache] {
        assert!(folder.to_string_lossy().contains(fork::ID), "{folder:?}");
        for theirs in [
            original.config_dir(),
            original.data_dir(),
            original.data_local_dir(),
            original.cache_dir(),
        ] {
            assert!(!folder.starts_with(theirs), "{folder:?} is in {theirs:?}");
        }
    }
    assert_ne!(
        paths::installed_window_file(),
        eframe::storage_dir("spotifast").map(|dir| dir.join("app.ron"))
    );
}

#[test]
fn its_own_name_is_in_translated_sentences() {
    for locale in [i18n::Locale::English, i18n::Locale::French] {
        let text = i18n::gettext(locale, "Register Spotifast");
        assert!(
            text.contains(fork::NAME) && !text.contains("Spotifast"),
            "{text}"
        );
    }
}

fn luminance(color: egui::Color32) -> f32 {
    let [r, g, b, _] = egui::Rgba::from(color).to_array();
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast(a: egui::Color32, b: egui::Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Pairs under 4.5 that the files from WireTheme have today. They need a
/// change of colour there, not here. A pair that is not listed fails.
const WEAK: [&str; 14] = [
    "Wire Cloud.json: danger on surface_active",
    "Wire Cloud.json: dim on surface_active",
    "Wire Cloud.json: warning on panel",
    "Wire Cloud.json: warning on surface_active",
    "Wire Day.json: warning on panel",
    "Wire Day.json: warning on surface",
    "Wire Day.json: warning on surface_active",
    "Wire Day.json: warning on surface_hover",
    "Wire Night.json: dim on surface_active",
    "Wire Slate.json: accent on surface_active",
    "Wire Slate.json: danger on surface_active",
    "Wire Slate.json: dim on surface_active",
    "Wire Slate.json: secondary on surface_active",
    "Wire Slate.json: warning on surface_active",
];

#[test]
fn the_four_themes_read_and_only_known_pairs_lack_contrast() {
    let mut weak = Vec::new();
    for (name, _) in fork::THEMES {
        let p: theme::Palette = fork::theme(name).expect(name).palette;
        let inks = [
            ("text", p.text),
            ("secondary", p.secondary),
            ("dim", p.dim),
            ("accent", p.accent),
            ("danger", p.danger),
            ("warning", p.warning),
        ];
        let grounds = [
            ("window", p.window),
            ("panel", p.panel),
            ("surface", p.surface),
            ("surface_hover", p.surface_hover),
            ("surface_active", p.surface_active),
            ("overlay", p.overlay),
        ];
        for (ink, color) in inks {
            for (ground, behind) in grounds {
                if contrast(color, behind) < 4.5 {
                    weak.push(format!("{name}: {ink} on {ground}"));
                }
            }
        }
        assert!(contrast(p.on_accent, p.accent) >= 4.5, "{name}: on_accent");
    }
    weak.sort();
    assert_eq!(weak, WEAK);
}

#[test]
fn themes_are_written_once_and_never_over_a_changed_file() {
    let folder = std::env::temp_dir().join(format!("wiretune-themes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    fork::install_themes(&folder).unwrap();
    let mine = folder.join("Wire Day.json");
    std::fs::write(&mine, "mine").unwrap();
    fork::install_themes(&folder).unwrap();
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 4);
    assert_eq!(std::fs::read_to_string(&mine).unwrap(), "mine");
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_first_start_follows_the_system_with_wire_day_and_night() {
    let mut first = settings::Settings::default();
    fork::first_start(&mut first);
    let names: Vec<_> = first.theme_pair.filenames().collect();
    assert_eq!(names, ["Wire Day.json", "Wire Night.json"]);
    assert!(!first.accent_from_art);
}

/// Writes the icon's pixels for `packaging/windows/wiretune.ico`, by hand:
/// `cargo test --test fork -- --ignored the_icons_pixels`.
#[test]
#[ignore = "writes files for the packaged icon"]
fn the_icons_pixels() {
    std::fs::create_dir_all("target/icon").unwrap();
    for size in [16, 20, 24, 32, 40, 48, 64, 128, 256] {
        let pixels = spotifast::wire::icon_rgba(size);
        std::fs::write(format!("target/icon/{size}.rgba"), pixels).unwrap();
    }
}
