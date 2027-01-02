use gpui_kit::App;

use crate::data::preferences::PreferencesStore;
use crate::data::theme::FullTimeTheme;
use crate::i18n;

/// Sora (upstream variable font) and Zilla Slab (upstream static faces; it
/// has no variable font) — see
/// `openspec/changes/use-zilla-slab-body-font/design.md`.
const EMBEDDED_FONTS: [&[u8]; 7] = [include_bytes!("../../assets/fonts/sora/Sora-Variable.ttf"),
                                    include_bytes!("../../assets/fonts/zilla-slab/ZillaSlab-Regular.ttf"),
                                    include_bytes!("../../assets/fonts/zilla-slab/ZillaSlab-Medium.ttf"),
                                    include_bytes!("../../assets/fonts/zilla-slab/ZillaSlab-SemiBold.ttf"),
                                    include_bytes!("../../assets/fonts/zilla-slab/ZillaSlab-Bold.ttf"),
                                    include_bytes!("../../assets/fonts/zilla-slab/ZillaSlab-Italic.ttf"),
                                    include_bytes!("../../assets/fonts/zilla-slab/ZillaSlab-BoldItalic.ttf")];

/// Detects the system locale and activates it, then registers GPUI app-level
/// globals.
///
/// The theme comes from the [`PreferencesStore`] if one is installed, so the
/// window opens in the saved theme; otherwise the default. Fonts aren't
/// persisted.
///
/// Must be called before any view renders.
///
/// # Panics
///
/// Panics if the embedded Sora/Zilla Slab font bytes fail to register with
/// GPUI's text system. This is a fatal startup error rather than a silent
/// fallback to a mismatched system font, since that fallback is the exact
/// bug this embedding fixes.
#[allow(clippy::expect_used)]
pub fn init_globals(cx: &mut App) {
    i18n::init();
    cx.text_system()
      .add_fonts(EMBEDDED_FONTS.map(Into::into).to_vec())
      .expect("failed to register embedded Sora/Zilla Slab fonts");
    cx.set_global(saved_theme(cx));
}

/// The theme saved in the [`PreferencesStore`], or the default without one.
pub(crate) fn saved_theme(cx: &App) -> FullTimeTheme {
    let key = cx.try_global::<PreferencesStore>()
                .map(|store| store.preferences().theme)
                .unwrap_or_default();
    FullTimeTheme::for_key(key)
}

#[cfg(test)]
mod tests {
    use super::EMBEDDED_FONTS;

    #[test]
    fn embedded_fonts_are_truetype() {
        for font in EMBEDDED_FONTS {
            assert!(font.starts_with(&[0, 1, 0, 0]));
        }
    }
}
