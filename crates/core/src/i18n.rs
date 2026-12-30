use crate::config::AppLanguage;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedLang {
    ZhCn,
    ZhTw,
    EnUs,
}

static ACTIVE_LANG: AtomicU8 = AtomicU8::new(0);

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

impl ResolvedLang {
    pub fn detect_system() -> Self {
        #[cfg(windows)]
        {
            let lang_id = unsafe { GetUserDefaultUILanguage() };
            let primary = lang_id & 0x03FF;
            let sub = (lang_id >> 10) & 0x3F;
            if primary == 0x04 {
                // SUBLANG_CHINESE_TRADITIONAL (0x01), HONGKONG (0x03), MACAU (0x05)
                if sub == 0x01 || sub == 0x03 || sub == 0x05 {
                    return Self::ZhTw;
                }
                return Self::ZhCn;
            }
            Self::EnUs
        }
        #[cfg(not(windows))]
        {
            Self::ZhCn
        }
    }

    pub fn from_pref(pref: AppLanguage) -> Self {
        match pref {
            AppLanguage::System => Self::detect_system(),
            AppLanguage::ZhCn => Self::ZhCn,
            AppLanguage::ZhTw => Self::ZhTw,
            AppLanguage::EnUs => Self::EnUs,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::ZhTw => "zh-TW",
            Self::EnUs => "en-US",
        }
    }

    fn to_u8(self) -> u8 {
        match self {
            Self::ZhCn => 1,
            Self::ZhTw => 2,
            Self::EnUs => 3,
        }
    }

    fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(Self::ZhCn),
            2 => Some(Self::ZhTw),
            3 => Some(Self::EnUs),
            _ => None,
        }
    }
}

/// Synchronizes the global process-wide active UI language (used by UI and backend messages).
pub fn set_active_lang(lang: ResolvedLang) {
    ACTIVE_LANG.store(lang.to_u8(), Ordering::Relaxed);
}

/// Reads the current active UI language (falling back to OS system language before initialization).
#[inline]
pub fn active_lang() -> ResolvedLang {
    ResolvedLang::from_u8(ACTIVE_LANG.load(Ordering::Relaxed))
        .unwrap_or_else(ResolvedLang::detect_system)
}

/// Concise zero-allocation trilingual selector (`zh-CN`, `zh-TW`, `en-US`).
#[inline]
pub fn tr(lang: ResolvedLang, zh_cn: &'static str, zh_tw: &'static str, en: &'static str) -> &'static str {
    match lang {
        ResolvedLang::ZhCn => zh_cn,
        ResolvedLang::ZhTw => zh_tw,
        ResolvedLang::EnUs => en,
    }
}

/// Trilingual selector using the currently active global language.
#[inline]
pub fn t_cur(zh_cn: &'static str, zh_tw: &'static str, en: &'static str) -> &'static str {
    tr(active_lang(), zh_cn, zh_tw, en)
}

/// Convenience helper for dynamic formatted text.
#[inline]
pub fn tr_owned(lang: ResolvedLang, zh_cn: String, zh_tw: String, en: String) -> String {
    match lang {
        ResolvedLang::ZhCn => zh_cn,
        ResolvedLang::ZhTw => zh_tw,
        ResolvedLang::EnUs => en,
    }
}

/// Dynamic formatted trilingual selector using the currently active global language.
#[inline]
pub fn t_cur_owned(zh_cn: String, zh_tw: String, en: String) -> String {
    tr_owned(active_lang(), zh_cn, zh_tw, en)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tr_selects_expected_locale() {
        assert_eq!(tr(ResolvedLang::ZhCn, "设置", "設定", "Settings"), "设置");
        assert_eq!(tr(ResolvedLang::ZhTw, "设置", "設定", "Settings"), "設定");
        assert_eq!(tr(ResolvedLang::EnUs, "设置", "設定", "Settings"), "Settings");
    }

    #[test]
    fn from_pref_maps_explicit_values() {
        assert_eq!(ResolvedLang::from_pref(AppLanguage::ZhCn), ResolvedLang::ZhCn);
        assert_eq!(ResolvedLang::from_pref(AppLanguage::ZhTw), ResolvedLang::ZhTw);
        assert_eq!(ResolvedLang::from_pref(AppLanguage::EnUs), ResolvedLang::EnUs);
    }

    #[test]
    fn active_lang_updates_t_cur_immediately() {
        set_active_lang(ResolvedLang::EnUs);
        assert_eq!(active_lang(), ResolvedLang::EnUs);
        assert_eq!(t_cur("简体", "繁體", "English"), "English");

        set_active_lang(ResolvedLang::ZhTw);
        assert_eq!(active_lang(), ResolvedLang::ZhTw);
        assert_eq!(t_cur("简体", "繁體", "English"), "繁體");

        set_active_lang(ResolvedLang::ZhCn);
        assert_eq!(active_lang(), ResolvedLang::ZhCn);
        assert_eq!(t_cur("简体", "繁體", "English"), "简体");
    }
}
