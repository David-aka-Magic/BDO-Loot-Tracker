use image::{ImageBuffer, Rgba};
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};
use windows::Globalization::Language;
use windows::core::HSTRING;

/// Performs OCR on a preprocessed RGBA image buffer using the Windows OCR API.
/// Returns the recognized text as a Vec of lines.
pub fn recognize_text(img: &ImageBuffer<Rgba<u8>, Vec<u8>>) -> Result<Vec<String>, String> {
    let (width, height) = img.dimensions();

    // Create a SoftwareBitmap from our image data
    let bitmap = SoftwareBitmap::Create(
        BitmapPixelFormat::Rgba8,
        width as i32,
        height as i32,
    )
    .map_err(|e| format!("Failed to create SoftwareBitmap: {}", e))?;

    // Copy pixel data into the bitmap
    // We need to use the buffer directly
    let raw_pixels: Vec<u8> = img.as_raw().clone();

    bitmap
        .CopyFromBuffer(&create_buffer_from_bytes(&raw_pixels)?)
        .map_err(|e| format!("Failed to copy pixels to bitmap: {}", e))?;

    // Create OCR engine (English)
    let lang = Language::CreateLanguage(&HSTRING::from("en-US"))
        .map_err(|e| format!("Failed to create language: {}", e))?;

    let engine = OcrEngine::TryCreateFromLanguage(&lang)
        .map_err(|e| format!("Failed to create OCR engine: {}", e))?;

    // Run OCR
    let result = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| format!("Failed to start OCR: {}", e))?
        .get()
        .map_err(|e| format!("OCR recognition failed: {}", e))?;

    // Extract full text and split into lines
    let full_text: HSTRING = result
        .Text()
        .map_err(|e| format!("Failed to get OCR text: {}", e))?;

    let text_lines: Vec<String> = full_text
        .to_string_lossy()
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();

    Ok(text_lines)
}

/// Creates an IBuffer from a byte slice for use with SoftwareBitmap
fn create_buffer_from_bytes(
    bytes: &[u8],
) -> Result<windows::Storage::Streams::IBuffer, String> {
    let stream = InMemoryRandomAccessStream::new()
        .map_err(|e| format!("Failed to create stream: {}", e))?;

    let writer = DataWriter::CreateDataWriter(&stream)
        .map_err(|e| format!("Failed to create data writer: {}", e))?;

    writer
        .WriteBytes(bytes)
        .map_err(|e| format!("Failed to write bytes: {}", e))?;

    let buffer = writer
        .DetachBuffer()
        .map_err(|e| format!("Failed to detach buffer: {}", e))?;

    Ok(buffer)
}