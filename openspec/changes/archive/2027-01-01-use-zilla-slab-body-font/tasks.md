# Tasks

## 1. Font Assets

- [x] 1.1 Download upstream `google/fonts` `ofl/zillaslab` static TTFs (`ZillaSlab-Regular.ttf`, `ZillaSlab-Medium.ttf`, `ZillaSlab-SemiBold.ttf`, `ZillaSlab-Bold.ttf`, `ZillaSlab-Italic.ttf`, `ZillaSlab-BoldItalic.ttf`) and `OFL.txt` into `crates/fulltime-ui/assets/fonts/zilla-slab/`.
- [x] 1.2 Remove `crates/fulltime-ui/assets/fonts/manrope/` (`Manrope-Variable.ttf` and `OFL.txt`).

## 2. Theme & Startup Registration

- [x] 2.1 Update `DEFAULT_BODY_FONT` to `"Zilla Slab"` and update doc comments in `crates/fulltime-ui/src/data/theme.rs` (keep `DEFAULT_HEADING_FONT = "Sora"`).
- [x] 2.2 Embed all six vendored Zilla Slab TTFs alongside `Sora-Variable.ttf` in `crates/fulltime-ui/src/util/init.rs`, register them via `cx.text_system().add_fonts(...)`, and update doc comments and panic message.
- [x] 2.3 Update or add unit tests verifying `FontSelections::default()` resolves to `heading_font == "Sora"` and `body_font == "Zilla Slab"` and that embedded font bytes are non-empty / valid.

## 3. Verification

- [x] 3.1 Confirm zero remaining `Manrope` references in `crates/fulltime-ui/`.
- [x] 3.2 Run `make all` (`fmt-check`, `size-check`, `declared-check`, `pins-check`, `lint`, `test`, `build`) and confirm all checks pass with zero warnings.
