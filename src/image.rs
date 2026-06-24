use std::path::Path;

use anyhow::{Context, Result};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;

const MAX_IMAGE_BYTES: usize = 20 * 1024 * 1024;

const SUPPORTED_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "tiff", "tif", "svg",
];

pub struct ImageData {
    pub base64: String,
    pub mime_type: String,
}

pub fn load_image_from_path(path: &str) -> Result<ImageData> {
    let p = Path::new(path);

    if !p.exists() {
        anyhow::bail!("Image file not found: {}", path);
    }

    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    if !SUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
        anyhow::bail!(
            "Unsupported image format '{}'. Supported: {:?}",
            ext,
            SUPPORTED_EXTENSIONS
        );
    }

    let data = std::fs::read(p).with_context(|| format!("Failed to read image file: {}", path))?;

    if data.len() > MAX_IMAGE_BYTES {
        anyhow::bail!(
            "Image file too large: {} bytes (max {} bytes)",
            data.len(),
            MAX_IMAGE_BYTES
        );
    }

    let mime_type = mime_guess::from_ext(&ext)
        .first_or_octet_stream()
        .to_string();

    let b64 = BASE64.encode(&data);

    Ok(ImageData {
        base64: b64,
        mime_type,
    })
}

pub fn decode_base64_image(b64: &str, mime_type: Option<&str>) -> Result<ImageData> {
    let clean = b64.trim();
    let clean = if let Some(idx) = clean.find(',') {
        &clean[idx + 1..]
    } else {
        clean
    };

    let data = BASE64.decode(clean).context("Invalid base64 image data")?;

    if data.len() > MAX_IMAGE_BYTES {
        anyhow::bail!(
            "Image data too large: {} bytes (max {} bytes)",
            data.len(),
            MAX_IMAGE_BYTES
        );
    }

    let detected_mime = detect_mime_from_bytes(&data);
    let mime = mime_type.map(|m| m.to_string()).unwrap_or(detected_mime);

    Ok(ImageData {
        base64: clean.to_string(),
        mime_type: mime,
    })
}

fn detect_mime_from_bytes(data: &[u8]) -> String {
    if data.len() >= 8 && data[0] == 0x89 && data[1] == 0x50 && data[2] == 0x4E && data[3] == 0x47 {
        return "image/png".to_string();
    }
    if data.len() >= 3 && data[0] == 0xFF && data[1] == 0xD8 && data[2] == 0xFF {
        return "image/jpeg".to_string();
    }
    if data.len() >= 4 && data[0] == 0x47 && data[1] == 0x49 && data[2] == 0x46 {
        return "image/gif".to_string();
    }
    if data.len() >= 4 && data[0] == 0x52 && data[1] == 0x49 && data[2] == 0x46 && data[3] == 0x46 {
        return "image/webp".to_string();
    }
    if data.len() >= 2 && data[0] == 0x42 && data[1] == 0x4D {
        return "image/bmp".to_string();
    }
    "application/octet-stream".to_string()
}
