//! Basic internationalization (i18n) support for Robrix (English and Simplified Chinese).
//!
//! The active language is resolved once at startup so that `script_mod!` definitions,
//! dynamically created widgets, and background formatters stay consistent throughout the
//! process lifetime. Changing the language in Settings saves the preference and takes effect
//! on the next launch.

use std::sync::OnceLock;

use makepad_widgets::{Cx, error};
use serde::{Deserialize, Serialize};

use crate::persistence;

/// The user's configured UI language preference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    /// Follow the system locale (currently detected via `LC_ALL`, `LC_MESSAGES`, and `LANG`),
    /// falling back to English if unavailable.
    #[default]
    Auto,
    English,
    SimplifiedChinese,
}

impl Language {
    /// Converts a dropdown index to a [`Language`].
    pub fn from_index(index: usize) -> Self {
        match index {
            1 => Self::English,
            2 => Self::SimplifiedChinese,
            _ => Self::Auto,
        }
    }

    /// Converts this [`Language`] to its dropdown index.
    pub fn to_index(self) -> usize {
        match self {
            Self::Auto => 0,
            Self::English => 1,
            Self::SimplifiedChinese => 2,
        }
    }

    /// Resolves `Auto` to a concrete [`ResolvedLanguage`].
    pub fn resolve(self) -> ResolvedLanguage {
        match self {
            Self::Auto => detect_system_language(),
            Self::English => ResolvedLanguage::English,
            Self::SimplifiedChinese => ResolvedLanguage::SimplifiedChinese,
        }
    }
}

/// A concrete UI language active for the current process.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResolvedLanguage {
    #[default]
    English,
    SimplifiedChinese,
}

impl ResolvedLanguage {
    /// Returns the BCP 47 language tag (e.g., for Matrix pushers).
    pub fn bcp47(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::SimplifiedChinese => "zh-CN",
        }
    }

    /// Returns the localized human-readable name of this language.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::SimplifiedChinese => "简体中文",
        }
    }
}

/// A `Cx` global holding the saved [`Language`] preference (which may differ from
/// [`active()`] after the user changes it until the app restarts).
#[derive(Clone, Copy, Default, Debug)]
pub struct LanguageGlobal(pub Language);

static ACTIVE_LANGUAGE: OnceLock<ResolvedLanguage> = OnceLock::new();

/// Initializes the active language for this process.
///
/// Must be called before `App::script_mod` so the first frame uses the saved language.
/// Subsequent calls are ignored.
pub fn init(language: Language) -> ResolvedLanguage {
    *ACTIVE_LANGUAGE.get_or_init(|| language.resolve())
}

/// Returns the active [`ResolvedLanguage`] for this process.
pub fn active() -> ResolvedLanguage {
    *ACTIVE_LANGUAGE.get_or_init(detect_system_language)
}

/// Returns `true` if the active UI language is Simplified Chinese.
pub fn is_zh() -> bool {
    active() == ResolvedLanguage::SimplifiedChinese
}

/// Returns the BCP 47 tag for the active UI language (`"en"` or `"zh-CN"`).
pub fn bcp47() -> &'static str {
    active().bcp47()
}

/// Returns the string matching the active UI language.
pub fn tr<'a>(en: &'a str, zh: &'a str) -> &'a str {
    match active() {
        ResolvedLanguage::English => en,
        ResolvedLanguage::SimplifiedChinese => zh,
    }
}

/// Returns the string matching the given [`ResolvedLanguage`].
pub fn tr_for<'a>(lang: ResolvedLanguage, en: &'a str, zh: &'a str) -> &'a str {
    match lang {
        ResolvedLanguage::English => en,
        ResolvedLanguage::SimplifiedChinese => zh,
    }
}

/// Saves the configured [`Language`] preference for future launches.
///
/// Does not change [`active()`] for the current process; callers should inform the user
/// to restart Robrix if `language.resolve() != active()`.
pub fn set_language(cx: &mut Cx, language: Language) {
    cx.global::<LanguageGlobal>().0 = language;
    if let Err(e) = persistence::save_language(language) {
        error!("Failed to save language. Error: {e}");
    }
}

/// Detects the system language from standard POSIX locale environment variables.
pub fn detect_system_language() -> ResolvedLanguage {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(var)
            && let Some(lang) = parse_locale_tag(&value)
        {
            return lang;
        }
    }
    ResolvedLanguage::English
}

/// Parses a locale tag such as `"zh_CN.UTF-8"`, `"zh-Hans"`, or `"en_US.UTF-8"`.
///
/// Returns `None` for empty, `"C"`, or `"POSIX"` tags so callers can continue checking
/// fallback sources.
fn parse_locale_tag(tag: &str) -> Option<ResolvedLanguage> {
    let trimmed = tag.trim();
    if trimmed.is_empty() {
        return None;
    }
    let normalized = trimmed
        .split(['.', '@'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if normalized.is_empty() || normalized == "c" || normalized == "posix" {
        return None;
    }
    if normalized == "zh" || normalized.starts_with("zh_") || normalized.starts_with("zh-") {
        Some(ResolvedLanguage::SimplifiedChinese)
    } else {
        Some(ResolvedLanguage::English)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropdown_index_roundtrip() {
        for lang in [Language::Auto, Language::English, Language::SimplifiedChinese] {
            assert_eq!(Language::from_index(lang.to_index()), lang);
        }
        assert_eq!(Language::from_index(99), Language::Auto);
    }

    #[test]
    fn parse_locale_tags() {
        assert_eq!(parse_locale_tag(""), None);
        assert_eq!(parse_locale_tag("  "), None);
        assert_eq!(parse_locale_tag("C"), None);
        assert_eq!(parse_locale_tag("C.UTF-8"), None);
        assert_eq!(parse_locale_tag("POSIX"), None);
        assert_eq!(parse_locale_tag("zh_CN.UTF-8"), Some(ResolvedLanguage::SimplifiedChinese));
        assert_eq!(parse_locale_tag("zh-Hans-CN"), Some(ResolvedLanguage::SimplifiedChinese));
        assert_eq!(parse_locale_tag("zh"), Some(ResolvedLanguage::SimplifiedChinese));
        assert_eq!(parse_locale_tag("en_US.UTF-8"), Some(ResolvedLanguage::English));
        assert_eq!(parse_locale_tag("fr_FR.UTF-8"), Some(ResolvedLanguage::English));
    }

    #[test]
    fn bcp47_and_tr_for() {
        assert_eq!(ResolvedLanguage::English.bcp47(), "en");
        assert_eq!(ResolvedLanguage::SimplifiedChinese.bcp47(), "zh-CN");
        assert_eq!(tr_for(ResolvedLanguage::English, "Settings", "设置"), "Settings");
        assert_eq!(tr_for(ResolvedLanguage::SimplifiedChinese, "Settings", "设置"), "设置");
    }
}
