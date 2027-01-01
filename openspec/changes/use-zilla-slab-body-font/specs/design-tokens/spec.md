## MODIFIED Requirements

### Requirement: Style A typography tokens
The system SHALL provide Style A typography tokens: heading font family (`Sora`), body font family (`Zilla Slab`), and a type scale covering brand text, hero title, section title, score display, and body text sizes, matching the mockup's Style A scale.

#### Scenario: Font selections resolve to Style A families
- **WHEN** `FontSelections` is constructed
- **THEN** the heading font family is `Sora` and the body font family is `Zilla Slab`

#### Scenario: Type scale covers all named sizes
- **WHEN** the type scale is queried for brand, hero-title, section-title, score, and body sizes
- **THEN** each returns a distinct pixel size consistent with the mockup's Style A scale (body text in the 12.5-13.5px range, score at 44px, hero title at 34px)

### Requirement: Embedded font assets
The system SHALL embed the Sora and Zilla Slab font files as compiled-in binary assets and register them with GPUI's text system during app startup, before any window is created, so the `heading_font` (`Sora`) and `body_font` (`Zilla Slab`) tokens in `FontSelections` render using the vendored fonts rather than depending on fonts installed on the host OS.

#### Scenario: Fonts render without OS-level installation
- **WHEN** the app starts on a machine with no Sora or Zilla Slab fonts installed at the OS level
- **THEN** text rendered with the `heading_font` or `body_font` family uses the app's embedded Sora/Zilla Slab glyphs, not a substituted system font

#### Scenario: Font registration happens before first render
- **WHEN** the app's startup sequence runs
- **THEN** the embedded fonts are registered with the text system before the first window's first frame is drawn

#### Scenario: Font registration failure is not silent
- **WHEN** an embedded font file fails to register with the text system
- **THEN** app startup fails loudly (returns/propagates the error) rather than continuing with a mismatched fallback font
