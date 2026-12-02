//! Local LaMa inpainting sidecar for Photolight.
//!
//! The GUI sends a cropped RGBA image and its selection mask over stdin; this process runs the
//! Apache-2.0 LaMa ONNX model and writes the reconstructed crop back over stdout. No image is
//! ever written to disk: the only file involved is the model itself.

use std::io::{Read, Write};

use anyhow::{Context, Result, bail};
use image::{GrayImage, Rgb, RgbImage};
use ndarray::Array4;
use ort::session::Session;

const MODEL_INPUT: u32 = 512;

fn main() {
    if let Err(error) = run() {
        eprintln!("photolight-ai: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut model_path = None;
    let mut runtime_path = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--model" => model_path = args.next(),
            "--runtime" => runtime_path = args.next(),
            other => bail!("unknown argument {other}"),
        }
    }
    let model_path = model_path.ok_or_else(|| anyhow::anyhow!("missing --model <lama.onnx>"))?;
    let runtime_path = match runtime_path {
        Some(path) => std::path::PathBuf::from(path),
        None => std::env::current_exe()?.parent().unwrap_or(std::path::Path::new(".")).join("onnxruntime.dll"),
    };
    let environment = ort::init_from(&runtime_path)
        .map_err(|e| anyhow::anyhow!("cannot load ONNX Runtime from {}: {e}", runtime_path.display()))?
        .build()
        .map_err(|e| anyhow::anyhow!("ONNX Runtime environment: {e}"))?;

    let mut session = Session::builder(&environment)
        .map_err(|e| anyhow::anyhow!("ONNX Runtime session builder: {e}"))?
        .with_optimization_level(ort::session::builder::GraphOptimizationLevel::Level3)
        .map_err(|e| anyhow::anyhow!("ONNX Runtime optimization level: {e}"))?
        .with_intra_threads(4)
        .map_err(|e| anyhow::anyhow!("ONNX Runtime thread count: {e}"))?
        .commit_from_file(&model_path)
        .map_err(|e| anyhow::anyhow!("cannot load {model_path}: {e}"))?;

    let (width, height, rgba, mask) = read_request()?;
    let result = inpaint(&mut session, width, height, &rgba, &mask)?;
    write_response(width, height, &result)?;
    Ok(())
}

fn read_request() -> Result<(u32, u32, Vec<u8>, Vec<u8>)> {
    let mut header = [0u8; 8];
    std::io::stdin().read_exact(&mut header).context("read image size")?;
    let width = u32::from_le_bytes(header[..4].try_into().unwrap_or_default());
    let height = u32::from_le_bytes(header[4..].try_into().unwrap_or_default());
    if width == 0 || height == 0 || width > 8192 || height > 8192 {
        bail!("invalid image size {width}x{height}");
    }
    let pixels = width as usize * height as usize;
    let mut rgba = vec![0u8; pixels * 4];
    let mut mask = vec![0u8; pixels];
    std::io::stdin().read_exact(&mut rgba).context("read RGBA crop")?;
    std::io::stdin().read_exact(&mut mask).context("read mask crop")?;
    Ok((width, height, rgba, mask))
}

fn write_response(width: u32, height: u32, rgba: &[u8]) -> Result<()> {
    let mut out = std::io::stdout().lock();
    out.write_all(&width.to_le_bytes())?;
    out.write_all(&height.to_le_bytes())?;
    out.write_all(rgba)?;
    out.flush()?;
    Ok(())
}

fn inpaint(session: &mut Session, width: u32, height: u32, rgba: &[u8], mask: &[u8]) -> Result<Vec<u8>> {
    let side = width.max(height);
    let pad_x = (side - width) / 2;
    let pad_y = (side - height) / 2;

    // Pad the crop to a square by repeating its edge pixels; the mask stays zero outside it.
    let mut padded = RgbImage::new(side, side);
    for y in 0..side {
        let sy = (y as i64 - pad_y as i64).clamp(0, height as i64 - 1) as u32;
        for x in 0..side {
            let sx = (x as i64 - pad_x as i64).clamp(0, width as i64 - 1) as u32;
            let p = sx as usize * 4 + sy as usize * width as usize * 4;
            padded.put_pixel(x, y, Rgb([rgba[p], rgba[p + 1], rgba[p + 2]]));
        }
    }

    let mut padded_mask = GrayImage::new(side, side);
    for y in 0..height {
        for x in 0..width {
            let m = mask[x as usize + y as usize * width as usize];
            padded_mask.put_pixel(x + pad_x, y + pad_y, image::Luma([m]));
        }
    }

    let image512 = image::imageops::resize(&padded, MODEL_INPUT, MODEL_INPUT, image::imageops::FilterType::Lanczos3);
    let mut mask512 = image::imageops::resize(&padded_mask, MODEL_INPUT, MODEL_INPUT, image::imageops::FilterType::Nearest);
    dilate(&mut mask512, 3);

    let image_tensor = image_to_tensor(&image512);
    let mask_tensor = mask_to_tensor(&mask512);
    let output = run_model(session, image_tensor, mask_tensor)?;
    let inpainted = tensor_to_image(&output);

    let resized = image::imageops::resize(&inpainted, side, side, image::imageops::FilterType::Lanczos3);
    let mut result = vec![255u8; width as usize * height as usize * 4];
    for y in 0..height {
        for x in 0..width {
            let p = resized.get_pixel(x + pad_x, y + pad_y);
            let o = (x as usize + y as usize * width as usize) * 4;
            result[o] = p[0];
            result[o + 1] = p[1];
            result[o + 2] = p[2];
        }
    }
    Ok(result)
}

/// Grow the mask by `radius` 512-px pixels so frame edges and shadows are covered too.
fn dilate(mask: &mut GrayImage, radius: u32) {
    for _ in 0..radius {
        let src = mask.clone();
        for y in 0..mask.height() {
            for x in 0..mask.width() {
                let mut v = src.get_pixel(x, y)[0];
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        if nx >= 0 && ny >= 0 && (nx as u32) < mask.width() && (ny as u32) < mask.height() {
                            v = v.max(src.get_pixel(nx as u32, ny as u32)[0]);
                        }
                    }
                }
                mask.put_pixel(x, y, image::Luma([v]));
            }
        }
    }
}

fn image_to_tensor(img: &RgbImage) -> Array4<f32> {
    let (w, h) = img.dimensions();
    let mut tensor = Array4::<f32>::zeros((1, 3, h as usize, w as usize));
    for y in 0..h {
        for x in 0..w {
            let p = img.get_pixel(x, y);
            tensor[[0, 0, y as usize, x as usize]] = p[0] as f32 / 255.0;
            tensor[[0, 1, y as usize, x as usize]] = p[1] as f32 / 255.0;
            tensor[[0, 2, y as usize, x as usize]] = p[2] as f32 / 255.0;
        }
    }
    tensor
}

fn mask_to_tensor(img: &GrayImage) -> Array4<f32> {
    let (w, h) = img.dimensions();
    let mut tensor = Array4::<f32>::zeros((1, 1, h as usize, w as usize));
    for y in 0..h {
        for x in 0..w {
            tensor[[0, 0, y as usize, x as usize]] = img.get_pixel(x, y)[0] as f32 / 255.0;
        }
    }
    tensor
}

fn run_model(session: &mut Session, image: Array4<f32>, mask: Array4<f32>) -> Result<Array4<f32>> {
    let inputs = ort::inputs![
        "image" => ort::value::Value::from_array(image)?,
        "mask" => ort::value::Value::from_array(mask)?,
    ];
    let outputs = session.run(inputs)?;
    let (shape, data) = outputs[0]
        .try_extract_tensor::<f32>()
        .context("extract LaMa output")?;
    let dims: Vec<usize> = shape.iter().map(|&d| d as usize).collect();
    if dims.len() != 4 {
        bail!("unexpected LaMa output shape {dims:?}");
    }
    let array = ndarray::ArrayD::from_shape_vec(dims.clone(), data.to_vec())?
        .into_shape_with_order((dims[0], dims[1], dims[2], dims[3]))?;
    Ok(array)
}

fn tensor_to_image(tensor: &Array4<f32>) -> RgbImage {
    let h = tensor.shape()[2];
    let w = tensor.shape()[3];
    let max = tensor.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let scale = if max <= 2.0 { 255.0 } else { 1.0 };
    let mut img = RgbImage::new(w as u32, h as u32);
    for y in 0..h {
        for x in 0..w {
            let q = |c: f32| (c * scale).round().clamp(0.0, 255.0) as u8;
            img.put_pixel(
                x as u32,
                y as u32,
                Rgb([q(tensor[[0, 0, y, x]]), q(tensor[[0, 1, y, x]]), q(tensor[[0, 2, y, x]])]),
            );
        }
    }
    img
}
