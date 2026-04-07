use image::{ImageBuffer, Rgba};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
    ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, SRCCOPY,
};
use windows::Win32::UI::WindowsAndMessaging::{GetDesktopWindow, GetWindowRect, FindWindowW};
use windows::core::{PCWSTR, HSTRING};

/// Region of the screen to capture (in pixels)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CaptureRegion {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Default for CaptureRegion {
    fn default() -> Self {
        // Default region - user will need to calibrate this to their chat window
        Self {
            x: 0,
            y: 700,
            width: 500,
            height: 300,
        }
    }
}

/// Attempts to find the BDO window and return its position
pub fn find_bdo_window() -> Option<RECT> {
    unsafe {
        let class_name = HSTRING::from("BLACK DESERT");
        let hwnd = FindWindowW(PCWSTR(class_name.as_ptr()), PCWSTR::null()).ok()?;
        if hwnd == HWND::default() {
            return None;
        }
        let mut rect = RECT::default();
        GetWindowRect(hwnd, &mut rect).ok()?;
        Some(rect)
    }
}

/// Captures a region of the screen and returns it as an RGBA image buffer
pub fn capture_region(region: &CaptureRegion) -> Result<ImageBuffer<Rgba<u8>, Vec<u8>>, String> {
    unsafe {
        let desktop = GetDesktopWindow();
        let hdc_screen = GetDC(desktop);
        if hdc_screen.is_invalid() {
            return Err("Failed to get desktop DC".into());
        }

        let hdc_mem = CreateCompatibleDC(hdc_screen);
        if hdc_mem.is_invalid() {
            ReleaseDC(desktop, hdc_screen);
            return Err("Failed to create compatible DC".into());
        }

        let hbm = CreateCompatibleBitmap(hdc_screen, region.width, region.height);
        if hbm.is_invalid() {
            let _ = DeleteDC(hdc_mem);
            ReleaseDC(desktop, hdc_screen);
            return Err("Failed to create bitmap".into());
        }

        let old_bm = SelectObject(hdc_mem, hbm);

        let blt_result = BitBlt(
            hdc_mem,
            0,
            0,
            region.width,
            region.height,
            hdc_screen,
            region.x,
            region.y,
            SRCCOPY,
        );

        if blt_result.is_err() {
            SelectObject(hdc_mem, old_bm);
            let _ = DeleteObject(hbm);
            let _ = DeleteDC(hdc_mem);
            ReleaseDC(desktop, hdc_screen);
            return Err("BitBlt failed".into());
        }

        // Prepare bitmap info for pixel extraction
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: region.width,
                biHeight: -region.height, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [Default::default()],
        };

        let buf_size = (region.width * region.height * 4) as usize;
        let mut buffer: Vec<u8> = vec![0; buf_size];

        let lines = GetDIBits(
            hdc_mem,
            hbm,
            0,
            region.height as u32,
            Some(buffer.as_mut_ptr() as *mut _),
            &bmi as *const _ as *mut _,
            DIB_RGB_COLORS,
        );

        // Cleanup GDI objects
        SelectObject(hdc_mem, old_bm);
        let _ = DeleteObject(hbm);
        let _ = DeleteDC(hdc_mem);
        ReleaseDC(desktop, hdc_screen);

        if lines == 0 {
            return Err("GetDIBits failed".into());
        }

        // Convert BGRA to RGBA
        for chunk in buffer.chunks_exact_mut(4) {
            chunk.swap(0, 2); // swap B and R
        }

        ImageBuffer::from_raw(region.width as u32, region.height as u32, buffer)
            .ok_or_else(|| "Failed to create image buffer".into())
    }
}

/// Preprocesses the captured image for better OCR accuracy on BDO's chat window.
/// - Upscales 2x for small text readability
/// - Enhances contrast
/// - Applies adaptive threshold tuned for light text on dark/transparent bg
pub fn preprocess_for_ocr(
    img: &ImageBuffer<Rgba<u8>, Vec<u8>>,
) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let (width, height) = img.dimensions();

    // Step 1: Upscale 2x using nearest-neighbor for sharper text
    let scale = 2u32;
    let new_w = width * scale;
    let new_h = height * scale;
    let mut scaled = ImageBuffer::new(new_w, new_h);

    for y in 0..new_h {
        for x in 0..new_w {
            let src_x = x / scale;
            let src_y = y / scale;
            scaled.put_pixel(x, y, *img.get_pixel(src_x, src_y));
        }
    }

    // Step 2: Convert to grayscale and apply contrast stretch + threshold
    let mut result = ImageBuffer::new(new_w, new_h);

    // First pass: find the brightness range in the image
    let mut min_gray: u8 = 255;
    let mut max_gray: u8 = 0;
    let mut gray_values: Vec<u8> = Vec::with_capacity((new_w * new_h) as usize);

    for (_x, _y, pixel) in scaled.enumerate_pixels() {
        let r = pixel[0] as f32;
        let g = pixel[1] as f32;
        let b = pixel[2] as f32;
        let gray = (0.299 * r + 0.587 * g + 0.114 * b) as u8;
        gray_values.push(gray);
        if gray < min_gray { min_gray = gray; }
        if gray > max_gray { max_gray = gray; }
    }

    // Use a low threshold since BDO chat text is light on dark bg
    // Anything above ~30% brightness is likely text
    let threshold = if max_gray > 60 {
        // Adaptive: use 35% of the brightness range
        let range = max_gray as f32 - min_gray as f32;
        (min_gray as f32 + range * 0.35) as u8
    } else {
        40u8 // fallback for very dark images
    };

    // Second pass: apply threshold — white text on black bg
    for (i, (_x, _y, _pixel)) in scaled.enumerate_pixels().enumerate() {
        let gray = gray_values[i];
        let val = if gray > threshold { 255 } else { 0 };
        let x = i as u32 % new_w;
        let y = i as u32 / new_w;
        result.put_pixel(x, y, Rgba([val, val, val, 255]));
    }

    result
}

/// Alternative preprocessing: just upscale and enhance without thresholding.
/// Windows OCR sometimes works better on a clean grayscale image.
pub fn preprocess_for_ocr_soft(
    img: &ImageBuffer<Rgba<u8>, Vec<u8>>,
) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let (width, height) = img.dimensions();

    let scale = 2u32;
    let new_w = width * scale;
    let new_h = height * scale;
    let mut result = ImageBuffer::new(new_w, new_h);

    for y in 0..new_h {
        for x in 0..new_w {
            let src_x = x / scale;
            let src_y = y / scale;
            let pixel = img.get_pixel(src_x, src_y);

            let r = pixel[0] as f32;
            let g = pixel[1] as f32;
            let b = pixel[2] as f32;
            let gray = (0.299 * r + 0.587 * g + 0.114 * b) as u8;

            // Contrast stretch: remap to full 0-255 range
            // Invert so dark bg becomes white bg and light text becomes dark text
            // (OCR typically prefers dark text on light background)
            let inverted = 255 - gray;
            let enhanced = (inverted as f32 * 1.5).min(255.0) as u8;

            result.put_pixel(x, y, Rgba([enhanced, enhanced, enhanced, 255]));
        }
    }

    result
}