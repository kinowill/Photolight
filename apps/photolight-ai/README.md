# photolight-ai

Headless local inpainting sidecar for Photolight. It is not meant to be launched by itself:
Photolight starts it, sends an RGBA crop and a selection mask over stdin, and reads the
reconstructed RGBA crop from stdout. No image is written to disk.

## Runtime files

Place these next to `photolight.exe` (or in `models/`):

- `photolight-ai.exe` — this sidecar;
- `onnxruntime.dll`, `onnxruntime_providers_shared.dll` — Microsoft ONNX Runtime;
- `models/lama_fp32.onnx` — the LaMa inpainting model.

`PHOTOLIGHT_AI_SIDECAR`, `PHOTOLIGHT_ORT_DLL` and `PHOTOLIGHT_LAMA_MODEL` override the paths.

## Model

LaMa, "Resolution-robust Large Mask Inpainting with Fourier Convolutions" (WACV 2022),
Apache-2.0. The ONNX export used here is
[`Carve/LaMa-ONNX`](https://huggingface.co/Carve/LaMa-ONNX) (`lama_fp32.onnx`, fixed 512×512,
opset 18). Download it from Hugging Face and keep its license file with the release.

Build with:

```bash
cargo build --release -p photolight-ai
```
