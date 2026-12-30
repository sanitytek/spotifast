//! What makes this copy a fork of Spotifast: its name, its own folders and
//! sign-in, no updater, and the Wire themes.
//!
//! The rest of the code only points here, so merging the original stays a
//! matter of a few one-line conflicts. The crate, the command and the names in
//! comments stay "spotifast" for the same reason.

use std::borrow::Cow;
use std::path::Path;

use crate::settings::Settings;
use crate::theme::{CustomTheme, Palette};

/// The name in the window title, the tray, the mixer and on Spotify's devices.
pub const NAME: &str = "WireTune";

/// The name of the folders, the window file and the login registration.
/// Changing it makes the app start with empty settings.
pub const ID: &str = "wiretune";

/// The entries in the system's credential store.
pub const CREDENTIALS: &str = "io.github.sanitytek.WireTune";

/// Under the version in Settings, so the original gets no reports of ours.
pub const ABOUT: &str =
    "A restyled fork of Spotifast. Report its problems to the fork, not to the original.";

/// The updater installs the original's releases, which would replace this
/// fork, so it is off. The original's own unit tests still cover it, to keep
/// them mergeable; `tests/fork.rs` checks the real build.
pub const UPDATES: bool = cfg!(test);

/// The themes from github.com/sanitytek/WireTheme, unchanged.
pub const THEMES: [(&str, &str); 4] = [
    (DAY, include_str!("../assets/themes/Wire Day.json")),
    (
        "Wire Cloud.json",
        include_str!("../assets/themes/Wire Cloud.json"),
    ),
    (
        "Wire Slate.json",
        include_str!("../assets/themes/Wire Slate.json"),
    ),
    (NIGHT, include_str!("../assets/themes/Wire Night.json")),
];
const DAY: &str = "Wire Day.json";
const NIGHT: &str = "Wire Night.json";

/// Puts this fork's name into a sentence of the original's, in any language.
pub fn rename(text: Cow<'static, str>) -> Cow<'static, str> {
    // The original's unit tests compare whole sentences.
    if cfg!(test) || !text.contains("Spotifast") {
        return text;
    }
    Cow::Owned(text.replace("Spotifast", NAME))
}

/// Writes the Wire themes a themes folder does not have yet. A file that is
/// already there is the listener's and stays as it is.
pub fn install_themes(folder: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    for (name, text) in THEMES {
        match std::fs::File::create_new(folder.join(name)) {
            Ok(mut file) => std::io::Write::write_all(&mut file, text.as_bytes())?,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

/// The look of a first start: Wire Day and Wire Night with the system's
/// appearance, without the album art tinting them.
pub fn first_start(settings: &mut Settings) {
    use fastframe_theme::Base;
    for (base, wanted) in [(Base::Light, DAY), (Base::Dark, NIGHT)] {
        settings.theme_pair.set(base, theme(wanted).as_ref());
    }
    settings.accent_from_art = false;
}

/// One of the [`THEMES`], read.
pub fn theme(filename: &str) -> Option<CustomTheme> {
    let (name, text) = THEMES.iter().find(|(name, _)| *name == filename)?;
    Some(CustomTheme {
        filename: (*name).to_owned(),
        palette: fastframe_theme::parse_palette::<Palette>(text).ok()?,
    })
}
