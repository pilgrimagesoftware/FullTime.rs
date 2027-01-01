## 1. Dependencies

- [x] 1.1 Replace the git dependencies with `gpui-kit = "1.2.0"` and remove unused macOS dependencies
- [x] 1.2 Regenerate `Cargo.lock`
- [x] 1.3 Raise the toolchain to 1.100.1 (`gpui` 0.3.0 doesn't build on 1.99 or older)

## 2. Source

- [x] 2.1 Move imports to `gpui_kit` and fix API changes

## 3. Verification

- [x] 3.1 Clippy, tests and nightly fmt pass
- [x] 3.2 Update `AGENTS.md`, `CLAUDE.md` and `README.md`
- [x] 3.3 Manual UI pass (app launched, each view checked)
