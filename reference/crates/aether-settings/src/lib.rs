//! `AetherOS` Settings, Accessibility, Localization, & Multi-Profile UX Store.

#![allow(missing_docs)]

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AccessibilitySettings {
    pub high_contrast: bool,
    pub screen_reader: bool,
    pub text_scale_percent: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemSettings {
    pub locale: String,
    pub timezone: String,
    pub accessibility: AccessibilitySettings,
}

impl Default for SystemSettings {
    fn default() -> Self {
        Self {
            locale: "en-US".into(),
            timezone: "UTC".into(),
            accessibility: AccessibilitySettings {
                high_contrast: false,
                screen_reader: false,
                text_scale_percent: 100,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_are_accessible_and_localized() {
        let s = SystemSettings::default();
        assert_eq!(s.locale, "en-US");
        assert_eq!(s.accessibility.text_scale_percent, 100);
    }
}
