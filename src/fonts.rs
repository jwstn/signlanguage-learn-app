//! Installed font families for the app's typeface setting.
//!
//! Rune only draws fonts registered at startup, so the app registers one small face of every
//! installed family (windowed runs) to make family swaps instant. Headless runs register only the
//! active family, keeping snapshots deterministic.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use rune::Family;

/// Rune's bundled sans face; also the fallback for a missing saved family.
pub const DEFAULT: &str = "Inter";

/// Skip huge collections (CJK): Rune loads those itself as script fallbacks.
const MAX_FACE_BYTES: u64 = 2 * 1024 * 1024;

struct Catalog {
    families: Vec<String>,
    files: HashMap<String, Vec<PathBuf>>,
}

static CATALOG: OnceLock<Catalog> = OnceLock::new();
static INTERNED: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
static FONTS: OnceLock<&'static [&'static [u8]]> = OnceLock::new();

fn catalog() -> &'static Catalog {
    CATALOG.get_or_init(|| {
        let mut families = BTreeMap::<String, String>::new();
        let mut files = BTreeMap::<String, BTreeSet<PathBuf>>::new();

        // Headless runs list only what is bundled, so snapshots don't depend on the host.
        let list = !cfg!(test) && !rune::is_headless();
        if list {
            let mut db = fontdb::Database::new();
            db.load_system_fonts();
            for face in db.faces() {
                let path = match &face.source {
                    fontdb::Source::File(path) | fontdb::Source::SharedFile(path, _) => {
                        Some(path.clone())
                    }
                    fontdb::Source::Binary(_) => None,
                };
                for (family, _) in &face.families {
                    let family = family.trim();
                    if family.is_empty() {
                        continue;
                    }
                    families
                        .entry(family.to_lowercase())
                        .or_insert_with(|| family.to_owned());
                    if let Some(path) = &path {
                        files
                            .entry(family.to_lowercase())
                            .or_default()
                            .insert(path.clone());
                    }
                }
            }
        }

        families
            .entry(DEFAULT.to_lowercase())
            .or_insert_with(|| DEFAULT.to_owned());

        let files: HashMap<String, Vec<PathBuf>> = files
            .into_iter()
            .map(|(family, paths)| (family, paths.into_iter().collect()))
            .collect();
        // Only offer families Rune can actually register: a small, regular face on disk.
        let families = families
            .into_values()
            .filter(|family| {
                family.eq_ignore_ascii_case(DEFAULT)
                    || files
                        .get(&family.to_lowercase())
                        .is_some_and(|paths| registerable_face(paths).is_some())
            })
            .collect();

        Catalog { families, files }
    })
}

/// Every selectable family, bundled Inter included, sorted case-insensitively.
pub fn families() -> &'static [String] {
    &catalog().families
}

pub fn is_installed(name: &str) -> bool {
    name.eq_ignore_ascii_case(DEFAULT) || catalog().files.contains_key(&name.to_lowercase())
}

/// A stable `'static` name for Rune's `Family::Named`.
pub fn intern(name: &str) -> &'static str {
    let mut names = INTERNED
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .expect("the font-name cache is not poisoned");
    if let Some(name) = names.get(name) {
        return name;
    }
    let leaked: &'static str = Box::leak(name.to_owned().into_boxed_str());
    names.insert(name.to_owned(), leaked);
    leaked
}

/// The family to draw with, falling back to Inter when a saved family is gone.
pub fn family(name: &str) -> Family {
    if is_installed(name) {
        Family::Named(intern(name))
    } else {
        Family::Named(intern(DEFAULT))
    }
}

/// Font bytes for startup. Windowed runs register a regular face of every installed family so
/// `Tx::set_font_families` can switch immediately; headless runs register only `active`.
pub fn app_fonts(active: &str) -> &'static [&'static [u8]] {
    FONTS.get_or_init(|| {
        let mut fonts: Vec<&'static [u8]> = Vec::new();
        let mut wanted: Vec<&[PathBuf]> = Vec::new();

        if let Some(paths) = catalog().files.get(&active.to_lowercase()) {
            wanted.push(paths);
        }
        if !rune::is_headless() {
            for paths in catalog().files.values() {
                wanted.push(paths);
            }
        }

        let mut seen = BTreeSet::new();
        for paths in wanted {
            if let Some(path) = registerable_face(paths)
                && seen.insert(path.clone())
                && let Ok(data) = std::fs::read(path)
            {
                fonts.push(Box::leak(data.into_boxed_slice()));
            }
        }
        Box::leak(fonts.into_boxed_slice())
    })
}

fn face_bytes(path: &PathBuf) -> Option<u64> {
    std::fs::metadata(path)
        .ok()
        .map(|m| m.len())
        .filter(|&len| len <= MAX_FACE_BYTES)
}

/// Prefer a Regular/Roman face; fall back to the smallest one.
fn registerable_face(paths: &[PathBuf]) -> Option<&PathBuf> {
    let regular = |path: &PathBuf| {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_lowercase();
        name.contains("regular") || name.contains("-r.") || name.contains("_r.")
    };
    let small = || paths.iter().filter(|p| face_bytes(p).is_some());
    small()
        .find(|p| regular(p))
        .or_else(|| small().min_by_key(|p| face_bytes(p).unwrap_or(u64::MAX)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inter_is_always_available() {
        assert!(is_installed(DEFAULT));
        assert!(families().iter().any(|f| f == DEFAULT));
    }

    #[test]
    fn a_missing_family_falls_back_to_inter() {
        assert!(!is_installed("Definitely Not A Font 123"));
        assert_eq!(
            family("Definitely Not A Font 123"),
            Family::Named(intern(DEFAULT))
        );
    }
}
