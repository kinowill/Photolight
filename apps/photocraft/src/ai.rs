//! Local AI inpainting bridge: spawn `photolight-ai.exe`, send the crop and mask as raw bytes,
//! and read the reconstructed RGBA crop back. No temporary image is written anywhere.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use photocraft_ui_egui::AiRemoveRequest;

pub fn remove(request: AiRemoveRequest) -> Result<Vec<u8>, String> {
    let exe = std::env::current_exe().map_err(|e| format!("current executable: {e}"))?;
    let dir = exe.parent().ok_or("the executable has no parent directory")?;
    let sidecar = std::env::var_os("PHOTOLIGHT_AI_SIDECAR").map(PathBuf::from).unwrap_or_else(|| dir.join("photolight-ai.exe"));
    if !sidecar.is_file() {
        return Err(format!("AI sidecar not found at {}", sidecar.display()));
    }
    let runtime = std::env::var_os("PHOTOLIGHT_ORT_DLL")
        .map(PathBuf::from)
        .unwrap_or_else(|| dir.join("onnxruntime.dll"));
    if !runtime.is_file() {
        return Err(format!("ONNX Runtime not found at {}", runtime.display()));
    }
    let model = model_path(dir)?;

    let mut command = Command::new(&sidecar);
    command
        .arg("--model")
        .arg(&model)
        .arg("--runtime")
        .arg(&runtime)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = command.spawn().map_err(|e| format!("cannot start {}: {e}", sidecar.display()))?;
    {
        let stdin = child.stdin.as_mut().ok_or("AI sidecar has no stdin")?;
        stdin.write_all(&request.width.to_le_bytes()).map_err(|e| e.to_string())?;
        stdin.write_all(&request.height.to_le_bytes()).map_err(|e| e.to_string())?;
        stdin.write_all(&request.rgba).map_err(|e| e.to_string())?;
        stdin.write_all(&request.mask).map_err(|e| e.to_string())?;
    }
    drop(child.stdin.take());
    let output = child.wait_with_output().map_err(|e| format!("AI sidecar: {e}"))?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(format!("AI sidecar failed: {}", error.trim()));
    }
    if output.stdout.len() < 8 {
        return Err("AI sidecar returned no image".into());
    }
    let width = u32::from_le_bytes(output.stdout[..4].try_into().unwrap_or_default());
    let height = u32::from_le_bytes(output.stdout[4..8].try_into().unwrap_or_default());
    if width != request.width || height != request.height {
        return Err(format!("AI sidecar returned {width}x{height}, expected {}x{}", request.width, request.height));
    }
    let pixels = width as usize * height as usize * 4;
    if output.stdout.len() != 8 + pixels {
        return Err(format!("AI sidecar returned {} bytes, expected {}", output.stdout.len(), 8 + pixels));
    }
    Ok(output.stdout[8..].to_vec())
}

fn model_path(dir: &std::path::Path) -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("PHOTOLIGHT_LAMA_MODEL").map(PathBuf::from)
        && path.is_file()
    {
        return Ok(path);
    }
    let beside = dir.join("models").join("lama_fp32.onnx");
    if beside.is_file() {
        return Ok(beside);
    }
    if let Some(config) = crate::services::config_dir() {
        let path = config.join("models").join("lama_fp32.onnx");
        if path.is_file() {
            return Ok(path);
        }
    }
    Err(format!(
        "LaMa model not found. Put lama_fp32.onnx in {} or set PHOTOLIGHT_LAMA_MODEL.",
        dir.join("models").join("lama_fp32.onnx").display()
    ))
}
