//! The places a portal picture may lie in.
//!
//! Pattern: Value Object + Policy - the list is made once from folders that are not too wide; a path is judged only after it is made
//! canonical. Nothing in these places is ever deleted: the portal's document store is a view of the person's real files, so an unlink there
//! could remove a picture of the person.

use std::path::{Path, PathBuf};

/// The expected places of a portal picture (canonical folders).
#[derive(Clone, Debug, Default)]
pub struct Places {
    roots: Vec<PathBuf>,
}

impl Places {
    /// The folders given by the caller. A folder that is not there, or is the root of the system or the home folder, is left out (too wide).
    #[must_use]
    pub fn new(folders: &[PathBuf]) -> Self {
        let home =
            std::env::var_os("HOME").and_then(|home| PathBuf::from(home).canonicalize().ok());
        let roots = folders
            .iter()
            .filter_map(|folder| folder.canonicalize().ok())
            .filter(|folder| folder.parent().is_some() && Some(folder) != home.as_ref())
            .collect();
        Self { roots }
    }

    /// The places of this session: the portal's document store, the cache folder and the Pictures folder (as `user-dirs.dirs` names it).
    #[must_use]
    pub fn from_environment() -> Self {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let absolute = |name: &str| {
            std::env::var_os(name)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
        };
        let config =
            absolute("XDG_CONFIG_HOME").or_else(|| home.as_ref().map(|home| home.join(".config")));
        let mut folders = Vec::new();
        if let Some(runtime) = absolute("XDG_RUNTIME_DIR") {
            folders.push(runtime.join("doc"));
        }
        if let Some(cache) =
            absolute("XDG_CACHE_HOME").or_else(|| home.as_ref().map(|home| home.join(".cache")))
        {
            folders.push(cache);
        }
        let listed = config
            .and_then(|config| std::fs::read_to_string(config.join("user-dirs.dirs")).ok())
            .zip(home.clone())
            .and_then(|(text, home)| pictures_from_user_dirs(&text, &home));
        if let Some(pictures) = listed.or_else(|| home.map(|home| home.join("Pictures"))) {
            folders.push(pictures);
        }
        Self::new(&folders)
    }

    /// The folder a canonical path lies in and the path below it, or `None` outside every expected place.
    #[must_use]
    pub fn locate<'a>(&'a self, canonical: &Path) -> Option<(&'a Path, PathBuf)> {
        self.roots.iter().find_map(|root| {
            let below = canonical.strip_prefix(root).ok()?;
            (!below.as_os_str().is_empty()).then(|| (root.as_path(), below.to_path_buf()))
        })
    }
}

/// The Pictures folder as `user-dirs.dirs` writes it (`XDG_PICTURES_DIR="$HOME/Bilder"`): only an absolute value or one that starts with
/// `$HOME/`. Anything else is `None`.
#[must_use]
pub fn pictures_from_user_dirs(text: &str, home: &Path) -> Option<PathBuf> {
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("XDG_PICTURES_DIR="))?;
    let value = line.split_once('=')?.1.trim().trim_matches('"');
    if let Some(rest) = value.strip_prefix("$HOME/") {
        return (!rest.is_empty() && !rest.contains("..")).then(|| home.join(rest));
    }
    let path = PathBuf::from(value);
    (path.is_absolute() && !value.contains("..")).then_some(path)
}

/// The path of a `file://` URI with an empty host: percent-decoded, absolute, no NUL. Anything else is `None`.
#[must_use]
pub fn path_of_uri(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    if !rest.starts_with('/') {
        return None;
    }
    let mut bytes = Vec::with_capacity(rest.len());
    let mut input = rest.bytes();
    while let Some(byte) = input.next() {
        if byte == b'%' {
            let high = hex(input.next()?)?;
            let low = hex(input.next()?)?;
            bytes.push(high * 16 + low);
        } else {
            bytes.push(byte);
        }
    }
    if bytes.contains(&0) {
        return None;
    }
    let text = String::from_utf8(bytes).ok()?;
    Some(PathBuf::from(text))
}

const fn hex(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        b'A'..=b'F' => Some(digit - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod rows {
    use super::*;

    #[test]
    fn the_pictures_folder_follows_user_dirs() {
        let home = Path::new("/home/anna");
        let german = "XDG_DESKTOP_DIR=\"$HOME/Schreibtisch\"\nXDG_PICTURES_DIR=\"$HOME/Bilder\"\n";
        assert_eq!(
            pictures_from_user_dirs(german, home),
            Some(PathBuf::from("/home/anna/Bilder"))
        );
        assert_eq!(
            pictures_from_user_dirs("XDG_PICTURES_DIR=\"/data/pics\"", home),
            Some(PathBuf::from("/data/pics"))
        );
        for bad in [
            "XDG_PICTURES_DIR=\"$HOME/\"",
            "XDG_PICTURES_DIR=\"$HOME/../x\"",
            "XDG_PICTURES_DIR=\"rel/x\"",
            "nothing",
        ] {
            assert_eq!(pictures_from_user_dirs(bad, home), None, "{bad}");
        }
    }

    #[test]
    fn a_place_as_wide_as_the_system_or_the_home_folder_is_left_out() {
        let home = std::env::var_os("HOME").map(PathBuf::from).expect("HOME");
        let places = Places::new(&[PathBuf::from("/"), home]);
        assert!(places.locate(Path::new("/usr/share/x.png")).is_none());
        assert_eq!(places.roots.len(), 0);
    }
}
