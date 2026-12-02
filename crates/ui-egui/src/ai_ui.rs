//! Filter > AI Remove: run the local LaMa sidecar on the active selection and add the result as
//! a new layer above the current one. No image leaves the machine and nothing is written to
//! disk; the sidecar exchanges raw pixels over stdin/stdout.

use photocraft_color::{ColorMode, PixelFormat, SampleType};
use photocraft_geom::Rect;
use serde_json::{Value, json};

use crate::PhotocraftApp;

/// Extra context around the selection, in document pixels, so LaMa sees the surrounding texture.
const PADDING: i32 = 64;

pub fn remove(app: &mut PhotocraftApp) -> Result<Value, String> {
    let (width, height, bounds, crop, mask, cover) = {
        let state = app.session.active().ok_or("Open a document first")?;
        let doc = &state.doc;
        let selection = doc.selection.as_ref().ok_or("Select the area to remove first")?;
        let selected = photocraft_compose::bounds::content_bounds(selection);
        if selected.is_empty() {
            return Err("The selection is empty".into());
        }
        let doc_bounds = doc.bounds();
        let bounds = Rect::new(
            (selected.x0 - PADDING).max(doc_bounds.x0),
            (selected.y0 - PADDING).max(doc_bounds.y0),
            (selected.x1 + PADDING).min(doc_bounds.x1),
            (selected.y1 + PADDING).min(doc_bounds.y1),
        );
        let w = bounds.width();
        let h = bounds.height();
        if w < 8 || h < 8 {
            return Err("The selection is too small".into());
        }
        let composite = photocraft_compose::flatten(doc);
        let base = composite.rect;
        let base_w = base.width() as i32;
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        let mut mask = Vec::with_capacity((w * h) as usize);
        let mut selection_rgba = vec![[0u8; 4]; (w * h) as usize];
        selection.read_rgba8_into(bounds, &mut selection_rgba);
        for y in bounds.y0..bounds.y1 {
            for x in bounds.x0..bounds.x1 {
                let i = ((x - base.x0) + (y - base.y0) * base_w) as usize;
                let p = composite.px.get(i).copied().unwrap_or([0.0; 4]);
                let a = p[3].clamp(0.0, 1.0);
                let q = |c: f32| ((c.clamp(0.0, 1.0) * a + (1.0 - a)) * 255.0 + 0.5) as u8;
                rgba.extend_from_slice(&[q(p[0]), q(p[1]), q(p[2]), 255]);
                let m = selection_rgba[((x - bounds.x0) + (y - bounds.y0) * w as i32) as usize][0];
                mask.push(m);
            }
        }
        (w, h, bounds, rgba, mask.clone(), mask)
    };

    let original = crop.clone();
    let service = app.services.ai_remove.as_mut().ok_or(
        "AI Remove is unavailable: build photolight-ai and put models/lama_fp32.onnx beside the executable",
    )?;
    let result = service(crate::AiRemoveRequest { width, height, rgba: crop, mask })?;
    let expected = width as usize * height as usize * 4;
    if result.len() != expected {
        return Err(format!("AI Remove returned {} bytes, expected {expected}", result.len()));
    }

    let mut rgba = result;
    // Match the reconstruction's colour to the pixels just outside the mask, so a large fill on
    // a smooth gradient doesn't show as a rectangle.
    let mut offset = [0.0f32; 3];
    let mut samples = 0u32;
    let w = width as i32;
    let h = height as i32;
    for y in 0..h {
        for x in 0..w {
            let i = (x + y * w) as usize;
            if cover[i] != 0 {
                continue;
            }
            let boundary = (-2i32..=2).any(|dy| {
                (-2i32..=2).any(|dx| {
                    let nx = x + dx;
                    let ny = y + dy;
                    nx >= 0 && ny >= 0 && nx < w && ny < h && cover[(nx + ny * w) as usize] != 0
                })
            });
            if !boundary {
                continue;
            }
            for c in 0..3 {
                offset[c] += original[i * 4 + c] as f32 - rgba[i * 4 + c] as f32;
            }
            samples += 1;
        }
    }
    if samples > 0 {
        for c in 0..3 {
            offset[c] /= samples as f32;
        }
        for pixel in rgba.chunks_exact_mut(4) {
            for c in 0..3 {
                pixel[c] = (pixel[c] as f32 + offset[c]).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    // Feather the selection edge over a few pixels; the AI output then fades into the original
    // instead of ending on a hard rectangle.
    let alpha = feather(&cover, w as usize, h as usize, 4);
    for (i, a) in alpha.iter().enumerate() {
        rgba[i * 4 + 3] = *a;
    }
    let mut patch = photocraft_raster::Surface::new(PixelFormat::new(ColorMode::Rgb, SampleType::U8, true));
    patch.write_interleaved(bounds, &rgba);
    patch.prune();
    app.session.add_raster_layer("AI Remove", patch).map_err(|e| e.to_string())?;
    let _ = app.run("select.deselect", json!({}));
    app.ui.status = "AI Remove: new layer created".into();
    app.ui.status_error = false;
    Ok(json!({"width": width, "height": height, "bounds": [bounds.x0, bounds.y0, bounds.x1, bounds.y1]}))
}

/// Blur an 8-bit mask with a separable box filter, `radius` pixels each way.
fn feather(mask: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    let mut src: Vec<f32> = mask.iter().map(|v| *v as f32).collect();
    let mut tmp = vec![0.0f32; src.len()];
    for _ in 0..2 {
        for y in 0..height {
            for x in 0..width {
                let lo = x.saturating_sub(radius);
                let hi = (x + radius).min(width - 1);
                let n = (hi - lo + 1) as f32;
                tmp[y * width + x] = (lo..=hi).map(|xx| src[y * width + xx]).sum::<f32>() / n;
            }
        }
        for y in 0..height {
            for x in 0..width {
                let lo = y.saturating_sub(radius);
                let hi = (y + radius).min(height - 1);
                let n = (hi - lo + 1) as f32;
                src[y * width + x] = (lo..=hi).map(|yy| tmp[yy * width + x]).sum::<f32>() / n;
            }
        }
    }
    src.into_iter().map(|v| v.round().clamp(0.0, 255.0) as u8).collect()
}
