# AGENTS.md — working on Photolight

Photolight is a deliberately reduced fork of PhotoCraft, a native Rust image editor. Read
`README.md` and `NOTICE` before changing anything.

## Scope

The product is the small surface described in the README:

- the **Image** and **Filter** menus;
- the **Move**, marquee, lasso, object/quick selection, magic wand, Hand and Zoom tools;
- the **Layers** panel;
- open/save/undo/copy/paste through the Home screen and their normal shortcuts.

Do not reintroduce the rest of the Photoshop shell (File/Edit/Layer/Type/Select/View/Window/Help
menus, painting tools, colour panels, type, paths, crop, shapes, channels, history, scripting UI).
That is a product decision, not a missing feature.

## Build

```bash
cargo build --release -p photolight
```

Requires Rust 1.95+ and, on Windows, the MSVC C++ build tools. The binary is
`target/release/photolight.exe`. Add `portable.txt` beside it for portable data under
`PhotolightData/`.

## Rules

- Keep the upstream dual license and attribution: MIT OR Apache-2.0. New files are under the same
  terms.
- Never add ArtCraft or PhotoCraft brand assets. The app icon in `assets/app-icon/` is original
  Photolight artwork. Do not copy assets from `docs/brand` or the upstream PhotoCraft icon.
- Do not add telemetry, analytics, auto-update or any network request that carries user data.
- Do not put machine-specific paths, tokens or personal data in the repository.
- The Photolight UI is intentionally minimal: keep preferences, dialogs and panels out unless the
  README's scope explicitly calls for them.

## Tests

The upstream PhotoCraft test suite targets the full editor; parts of it assert UI that Photolight
removes on purpose. `cargo build --release -p photolight` is the release gate. Run focused tests
for any crate you touch when they still describe Photolight's behaviour. Never weaken a test just
to make it pass; delete or rewrite the ones that assert deliberately removed UI.
