# Photolight

![Photolight: Image and Filter menus, Move and selection tools, Layers panel](docs/photolight.png)

Photolight is a deliberately small, native image editor built in Rust. It keeps only what a
focused photo workflow needs:

- **Image** and **Filter** menus
- **Move** and **selection** tools (marquee, lasso, object/quick selection, magic wand)
- **Hand** and **Zoom** for navigation
- the **Layers** panel
- open/save through the Home screen, drag and drop, and the usual shortcuts

Everything else — painting, brushes, colour panels, type, pen and paths, shapes, crop, retouching,
channels, actions, scripting UI and the rest of the Photoshop-style shell — is intentionally gone.

Photolight is a fork of [PhotoCraft](https://github.com/storytold/photocraft), the open-source
native image editor by the ArtCraft team. The image engine, document model, filters and layer
system come from that project. Photolight is not affiliated with or endorsed by ArtCraft, and it
does not ship ArtCraft or PhotoCraft branding.

## Status

Early alpha, based on PhotoCraft 0.7.0. Built and tested on Windows x64. The UI surface is small
and deliberately opinionated; treat it as a focused tool, not a general Photoshop replacement.

## Build

Requirements:

- Rust 1.95 or newer (`rustup` stable is fine)
- on Windows, the MSVC C++ build tools (Visual Studio Build Tools with the C++ workload)

```bash
git clone https://github.com/kinowill/Photolight.git
cd Photolight
cargo build --release -p photolight
```

The executable is `target/release/photolight.exe` (or `photolight` on Linux/macOS). Put
`portable.txt` next to it to keep preferences, autosaves and logs in a `PhotolightData` folder
beside the executable; otherwise they live in the platform config directory
(`%APPDATA%\Photolight` on Windows).

## Local AI (optional)

The AI build adds **Filter > AI Remove**. Select an object, run it, and the result is added on a
new layer above the current one. It uses [LaMa](https://github.com/advimman/lama) (Apache-2.0)
through a small local sidecar and Microsoft ONNX Runtime; no pixel leaves the machine, and no
temporary image is written to disk.

The model (208 MB) and ONNX Runtime are release assets, not Git objects. Put them beside the
executable:

```
photolight.exe
photolight-ai.exe
onnxruntime.dll
onnxruntime_providers_shared.dll
models/lama_fp32.onnx
```

Each action starts a short-lived sidecar and loads the model, so expect a few seconds before the
result (longer on CPU). If the model is missing, the menu reports the expected path instead of
doing anything.

## Privacy

Photolight writes an image only when you explicitly **Save** or **Export** it. It keeps:

- **no recent-file list**, in memory or on disk;
- **no autosave, recovery copy or backup** of any document;
- **no thumbnail cache** and no log file that records document names or paths.

Preferences (window layout, tool settings) are stored in `PhotolightData` or the platform config
folder. The open document and its undo history live in RAM only and disappear when the document
or the application closes.

## Everyday shortcuts

| Action | Shortcut |
|---|---|
| Open | `Ctrl+O` |
| New document | `Ctrl+N` |
| Save | `Ctrl+S` |
| Save As | `Ctrl+Shift+S` |
| Undo / Redo | `Ctrl+Z` / `Ctrl+Shift+Z` |
| Copy / Paste | `Ctrl+C` / `Ctrl+V` |
| Move / marquee / lasso | `V` / `M` / `L` |
| Hand / Zoom | `H` / `Z` |

The Home screen also has **New** and **Open** buttons; dropping an image on the canvas opens it.

## License

Photolight is distributed under the same dual license as PhotoCraft: MIT OR Apache-2.0, at your
option. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE).

The upstream code and assets remain copyright (c) 2026 ArtCraft Team and the PhotoCraft
contributors. Photolight's modifications are copyright (c) 2026 the Photolight contributors.
Third-party assets and their licenses are listed in [ATTRIBUTION.md](ATTRIBUTION.md).
