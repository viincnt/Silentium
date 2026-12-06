//! From what the user chose (a profile) to what the terminal asks for.

use crate::{settings::Profile, terminal::Launch};

/// What an empty field means is decided here, once: no shell is `$SHELL`,
/// no directory is where the app was opened.
pub(super) fn launch_for(profile: &Profile) -> Launch {
    let text = |value: &str| {
        let value = value.trim();
        (!value.is_empty()).then(|| value.to_owned())
    };
    Launch {
        program: text(&profile.shell),
        args: profile.args.clone(),
        dir: text(&profile.dir),
        env: profile
            .env
            .iter()
            .filter(|var| !var.name.trim().is_empty())
            .map(|var| (var.name.trim().to_owned(), var.value.clone()))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_fields_mean_the_defaults() {
        let launch = launch_for(&Profile::default());
        assert_eq!(launch, Launch::default());

        let profile = Profile {
            shell: " /bin/fish ".into(),
            dir: "~/src".into(),
            args: Vec::new(),
            ..Profile::default()
        };
        let launch = launch_for(&profile);
        assert_eq!(launch.program.as_deref(), Some("/bin/fish"));
        assert_eq!(launch.dir.as_deref(), Some("~/src"));
        assert!(launch.args.is_empty());
    }
}
