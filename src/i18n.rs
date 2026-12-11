//! Lyn's interface in twelve languages.
//!
//! Every visible string is written in English in the code and passed through [`t`] (or
//! [`tf`] when it has `{placeholders}`). The translations live in `i18n/<language>.json`,
//! one map per language from the English text to the translated text, so a string that a
//! language doesn't have yet simply shows in English. The same files become the Swift
//! side's `Localizable.strings` and the bundle's `InfoPlist.strings` (see
//! `scripts/bundle.sh`), so Rust, SwiftUI and macOS's own menu items agree on one language.
//!
//! The language is the first of the user's preferred languages (AppleLanguages) that Lyn speaks, which
//! includes a per-app choice under System Settings › General › Language & Region, and
//! `-AppleLanguages '(ja)'` on the command line.

use std::collections::HashMap;
use std::sync::OnceLock;

/// The languages Lyn speaks, as macOS names their `.lproj` folders. English first.
pub const LANGUAGES: [&str; 12] = [
    "en", "da", "ja", "de", "fr", "es", "ko", "it", "nl", "sv", "nb", "pt-BR",
];

/// Each translation, compiled in so `cargo run` and the bundle behave alike.
const TABLES: [(&str, &str); 11] = [
    ("da", include_str!("../i18n/da.json")),
    ("ja", include_str!("../i18n/ja.json")),
    ("de", include_str!("../i18n/de.json")),
    ("fr", include_str!("../i18n/fr.json")),
    ("es", include_str!("../i18n/es.json")),
    ("ko", include_str!("../i18n/ko.json")),
    ("it", include_str!("../i18n/it.json")),
    ("nl", include_str!("../i18n/nl.json")),
    ("sv", include_str!("../i18n/sv.json")),
    ("nb", include_str!("../i18n/nb.json")),
    ("pt-BR", include_str!("../i18n/pt-BR.json")),
];

struct Catalog {
    language: &'static str,
    strings: HashMap<String, String>,
}

static CATALOG: OnceLock<Catalog> = OnceLock::new();

fn catalog() -> &'static Catalog {
    CATALOG.get_or_init(|| {
        let language = std::env::var("LYN_LANGUAGE")
            .ok()
            .and_then(|code| LANGUAGES.iter().copied().find(|l| *l == code))
            .unwrap_or_else(preferred);
        let strings = TABLES
            .iter()
            .find(|(code, _)| *code == language)
            .and_then(|(_, json)| serde_json::from_str(json).ok())
            .unwrap_or_default();
        Catalog { language, strings }
    })
}

/// The language Lyn shows its interface in, one of [`LANGUAGES`].
pub fn language() -> &'static str {
    catalog().language
}

/// `english` in the interface language, or `english` itself when there is no translation.
pub fn t(english: &'static str) -> &'static str {
    match catalog().strings.get(english) {
        Some(text) if !text.is_empty() => text.as_str(),
        _ => english,
    }
}

/// [`t`], then each `{name}` replaced by its value.
pub fn tf(english: &'static str, values: &[(&str, &str)]) -> String {
    let mut text = t(english).to_owned();
    for (name, value) in values {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

/// The first of [`LANGUAGES`] that macOS prefers for this app; English when none matches.
fn preferred() -> &'static str {
    // Unit tests compare English text, whatever the Mac running them speaks.
    if cfg!(test) {
        return "en";
    }
    #[cfg(target_os = "macos")]
    {
        return choose(&macos::preferred_languages());
    }
    #[allow(unreachable_code)]
    "en"
}

/// The first of the user's languages, in their order, that Lyn speaks; English when none.
/// "da-DK" matches Danish, any Portuguese matches Brazilian Portuguese, and Norwegian
/// ("no", "nn") matches Bokmål.
fn choose(preferred: &[String]) -> &'static str {
    for language in preferred {
        let base = language
            .split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let code = match base.as_str() {
            "pt" => "pt-BR",
            "no" | "nn" => "nb",
            other => other,
        };
        if let Some(found) = LANGUAGES.iter().copied().find(|l| *l == code) {
            return found;
        }
    }
    "en"
}

#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::{CStr, c_char, c_void};

    type CFTypeRef = *const c_void;
    const UTF8: u32 = 0x0800_0100;

    #[link(name = "objc", kind = "dylib")]
    unsafe extern "C" {
        fn objc_getClass(name: *const c_char) -> *mut c_void;
        fn sel_registerName(name: *const c_char) -> *mut c_void;
        fn objc_msgSend();
    }
    #[link(name = "Foundation", kind = "framework")]
    unsafe extern "C" {}
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringCreateWithCString(
            alloc: CFTypeRef,
            text: *const c_char,
            encoding: u32,
        ) -> CFTypeRef;
        fn CFGetTypeID(object: CFTypeRef) -> usize;
        fn CFArrayGetTypeID() -> usize;
        fn CFStringGetTypeID() -> usize;
        fn CFArrayGetCount(array: CFTypeRef) -> isize;
        fn CFArrayGetValueAtIndex(array: CFTypeRef, index: isize) -> CFTypeRef;
        fn CFStringGetCString(
            text: CFTypeRef,
            buffer: *mut c_char,
            size: isize,
            encoding: u32,
        ) -> u8;
        fn CFRelease(object: CFTypeRef);
    }

    /// The user's languages in order, as NSUserDefaults sees `AppleLanguages`: the app's own
    /// choice in System Settings, `-AppleLanguages '(ja)'` on the command line, then the
    /// system order.
    pub fn preferred_languages() -> Vec<String> {
        let mut languages = Vec::new();
        // SAFETY: objc_msgSend is called with the exact signatures of +standardUserDefaults
        // and -objectForKey:. The returned array is autoreleased and only read here; the key
        // string created here is released.
        unsafe {
            let class = objc_getClass(c"NSUserDefaults".as_ptr());
            if class.is_null() {
                return languages;
            }
            let send: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const c_void);
            let send_with: unsafe extern "C" fn(*mut c_void, *mut c_void, CFTypeRef) -> CFTypeRef =
                std::mem::transmute(objc_msgSend as *const c_void);
            let defaults = send(class, sel_registerName(c"standardUserDefaults".as_ptr()));
            if defaults.is_null() {
                return languages;
            }
            let key = CFStringCreateWithCString(std::ptr::null(), c"AppleLanguages".as_ptr(), UTF8);
            let array = send_with(defaults, sel_registerName(c"objectForKey:".as_ptr()), key);
            CFRelease(key);
            if array.is_null() || CFGetTypeID(array) != CFArrayGetTypeID() {
                return languages;
            }
            for i in 0..CFArrayGetCount(array) {
                let item = CFArrayGetValueAtIndex(array, i);
                let mut buffer = [0 as c_char; 64];
                if CFGetTypeID(item) == CFStringGetTypeID()
                    && CFStringGetCString(item, buffer.as_mut_ptr(), buffer.len() as isize, UTF8)
                        != 0
                {
                    languages.push(
                        CStr::from_ptr(buffer.as_ptr())
                            .to_string_lossy()
                            .into_owned(),
                    );
                }
            }
        }
        languages
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(text: &str) -> Vec<String> {
        let mut names: Vec<String> = text
            .split('{')
            .skip(1)
            .filter_map(|rest| rest.split_once('}').map(|(name, _)| name.to_owned()))
            .collect();
        names.sort();
        names
    }

    /// Every table parses, and every translation keeps its English text's placeholders.
    #[test]
    fn tables_parse_and_keep_placeholders() {
        for (code, json) in TABLES {
            let table: HashMap<String, String> =
                serde_json::from_str(json).unwrap_or_else(|e| panic!("i18n/{code}.json: {e}"));
            for (english, text) in &table {
                assert_eq!(
                    placeholders(english),
                    placeholders(text),
                    "i18n/{code}.json changes the placeholders of {english:?}"
                );
            }
        }
    }

    /// Every language translates the same strings as Danish, the most complete table.
    #[test]
    fn tables_have_the_same_keys() {
        let keys = |json: &str| {
            let table: HashMap<String, String> = serde_json::from_str(json).unwrap();
            let mut keys: Vec<String> = table.into_keys().collect();
            keys.sort();
            keys
        };
        let reference = keys(TABLES[0].1);
        for (code, json) in TABLES {
            let these = keys(json);
            let missing: Vec<_> = reference.iter().filter(|k| !these.contains(k)).collect();
            let extra: Vec<_> = these.iter().filter(|k| !reference.contains(k)).collect();
            assert!(
                missing.is_empty() && extra.is_empty(),
                "i18n/{code}.json: missing {missing:?}, extra {extra:?}"
            );
        }
    }

    #[test]
    fn picks_the_first_language_lyn_speaks() {
        let pick = |list: &[&str]| choose(&list.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(pick(&["da-DK", "en-US"]), "da");
        assert_eq!(pick(&["zh-Hans-CN", "ja-JP"]), "ja");
        assert_eq!(pick(&["pt-PT"]), "pt-BR");
        assert_eq!(pick(&["no"]), "nb");
        assert_eq!(pick(&["en-GB", "da"]), "en");
        assert_eq!(pick(&["zh-Hans"]), "en");
        assert_eq!(pick(&[]), "en");
    }

    #[test]
    fn untranslated_text_falls_back_to_english() {
        assert_eq!(t("A string no table has"), "A string no table has");
        assert!(tf("Lyn {version}", &[("version", "9.9")]).contains("9.9"));
    }
}
