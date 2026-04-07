mod capture;
mod ocr;
mod parser;
mod spots;
mod tracker;

use capture::CaptureRegion;
use parser::SmartChatTracker;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};
use tracker::SessionTracker;

/// App state managed by Tauri
pub struct AppState {
    pub tracker: SessionTracker,
    pub capture_region: Mutex<CaptureRegion>,
    pub scan_interval_ms: Mutex<u64>,
    pub is_scanning: Mutex<bool>,
    pub active_spot: Mutex<Option<spots::GrindSpot>>,
}

// =============================================================================
// Tauri Commands
// =============================================================================

/// Start a grind session and begin the OCR scan loop
#[tauri::command]
fn start_session(state: State<AppState>, app: AppHandle) -> Result<String, String> {
    state.tracker.start_session();
    *state.is_scanning.lock().unwrap() = true;

    // Clone what we need for the async scan loop
    let region = state.capture_region.lock().unwrap().clone();
    let interval = *state.scan_interval_ms.lock().unwrap();

    // Spawn the scan loop on a background thread
    let app_handle = app.clone();
    std::thread::spawn(move || {
        scan_loop(app_handle, region, interval);
    });

    Ok("Session started".into())
}

/// Stop the current grind session
#[tauri::command]
fn stop_session(state: State<AppState>) -> Result<String, String> {
    state.tracker.stop_session();
    *state.is_scanning.lock().unwrap() = false;
    Ok("Session stopped".into())
}

/// Get current session stats
#[tauri::command]
fn get_stats(state: State<AppState>) -> Result<parser::SessionStats, String> {
    Ok(state.tracker.get_stats())
}

/// Reset session counters
#[tauri::command]
fn reset_session(state: State<AppState>) -> Result<String, String> {
    state.tracker.reset();
    Ok("Session reset".into())
}

/// Update the capture region (for calibration)
#[tauri::command]
fn set_capture_region(
    state: State<AppState>,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> Result<String, String> {
    let mut region = state.capture_region.lock().unwrap();
    *region = CaptureRegion {
        x,
        y,
        width,
        height,
    };
    Ok(format!(
        "Capture region set to ({}, {}, {}x{})",
        x, y, width, height
    ))
}

/// Get current capture region
#[tauri::command]
fn get_capture_region(state: State<AppState>) -> Result<CaptureRegion, String> {
    Ok(state.capture_region.lock().unwrap().clone())
}

/// Set the OCR scan interval in milliseconds
#[tauri::command]
fn set_scan_interval(state: State<AppState>, ms: u64) -> Result<String, String> {
    *state.scan_interval_ms.lock().unwrap() = ms;
    Ok(format!("Scan interval set to {}ms", ms))
}

/// Get all available grind spots
#[tauri::command]
fn get_grind_spots() -> Result<Vec<spots::GrindSpot>, String> {
    Ok(spots::get_builtin_spots())
}

/// Set the active grind spot
#[tauri::command]
fn set_grind_spot(state: State<AppState>, spot_id: String) -> Result<String, String> {
    let all_spots = spots::get_builtin_spots();
    let spot = all_spots.into_iter().find(|s| s.id == spot_id);
    let name = spot.as_ref().map(|s| s.name.clone()).unwrap_or("None".into());
    *state.active_spot.lock().unwrap() = spot;
    Ok(format!("Active spot set to: {}", name))
}

/// Get the active grind spot
#[tauri::command]
fn get_active_spot(state: State<AppState>) -> Result<Option<spots::GrindSpot>, String> {
    Ok(state.active_spot.lock().unwrap().clone())
}

/// Check if BDO window is found
#[tauri::command]
fn check_bdo_window() -> Result<bool, String> {
    Ok(capture::find_bdo_window().is_some())
}

/// Perform a single test scan and return the OCR text (for debugging/calibration)
#[tauri::command]
fn test_scan(state: State<AppState>) -> Result<Vec<String>, String> {
    let region = state.capture_region.lock().unwrap().clone();

    let mut debug_lines: Vec<String> = Vec::new();
    debug_lines.push(format!("Region: x={}, y={}, {}x{}", region.x, region.y, region.width, region.height));

    // Step 1: Capture
    let img = match capture::capture_region(&region) {
        Ok(img) => {
            debug_lines.push(format!("✓ Captured image: {}x{}", img.width(), img.height()));
            img
        }
        Err(e) => {
            debug_lines.push(format!("✗ Capture failed: {}", e));
            return Ok(debug_lines);
        }
    };

    // Save raw capture for debugging
    let debug_dir = std::env::temp_dir().join("bdo-tracker-debug");
    let _ = std::fs::create_dir_all(&debug_dir);

    let raw_path = debug_dir.join("capture_raw.png");
    match img.save(&raw_path) {
        Ok(_) => debug_lines.push(format!("✓ Raw capture saved: {}", raw_path.display())),
        Err(e) => debug_lines.push(format!("⚠ Could not save raw: {}", e)),
    }

    // Step 2: Preprocess
    let processed = capture::preprocess_for_ocr(&img);

    let proc_path = debug_dir.join("capture_processed.png");
    match processed.save(&proc_path) {
        Ok(_) => debug_lines.push(format!("✓ Processed capture saved: {}", proc_path.display())),
        Err(e) => debug_lines.push(format!("⚠ Could not save processed: {}", e)),
    }

    // Check if processed image is all black or all white
    let pixel_count = processed.width() as u64 * processed.height() as u64;
    let white_pixels: u64 = processed.pixels().filter(|p| p[0] == 255).count() as u64;
    let white_pct = if pixel_count > 0 { (white_pixels * 100) / pixel_count } else { 0 };
    debug_lines.push(format!("Processed: {}% white pixels (text)", white_pct));

    if white_pct == 0 {
        debug_lines.push("⚠ Image is all black after threshold — threshold too high, no text detected".into());
        debug_lines.push("Try lowering the threshold in capture.rs (currently 140)".into());
    } else if white_pct > 90 {
        debug_lines.push("⚠ Image is mostly white — threshold too low".into());
    }

    // Step 3: OCR (try without preprocessing too)
    debug_lines.push("--- OCR on processed image ---".into());
    match ocr::recognize_text(&processed) {
        Ok(lines) => {
            if lines.is_empty() {
                debug_lines.push("✗ OCR returned no text from processed image".into());
            } else {
                debug_lines.push(format!("✓ OCR found {} lines:", lines.len()));
                for line in &lines {
                    debug_lines.push(format!("  > {}", line));
                }
            }
        }
        Err(e) => {
            debug_lines.push(format!("✗ OCR error (processed): {}", e));
        }
    }

    // Also try OCR on the raw (unprocessed) image
    debug_lines.push("--- OCR on raw image (no preprocessing) ---".into());
    match ocr::recognize_text(&img) {
        Ok(lines) => {
            if lines.is_empty() {
                debug_lines.push("✗ OCR returned no text from raw image".into());
            } else {
                debug_lines.push(format!("✓ OCR found {} lines:", lines.len()));
                for line in &lines {
                    debug_lines.push(format!("  > {}", line));
                }
            }
        }
        Err(e) => {
            debug_lines.push(format!("✗ OCR error (raw): {}", e));
        }
    }

    // Try soft preprocessing (inverted grayscale, no hard threshold)
    let soft = capture::preprocess_for_ocr_soft(&img);
    let soft_path = debug_dir.join("capture_soft.png");
    let _ = soft.save(&soft_path);

    debug_lines.push("--- OCR on soft-processed image (inverted + enhanced) ---".into());
    match ocr::recognize_text(&soft) {
        Ok(lines) => {
            if lines.is_empty() {
                debug_lines.push("✗ OCR returned no text from soft-processed image".into());
            } else {
                debug_lines.push(format!("✓ OCR found {} lines:", lines.len()));
                for line in &lines {
                    debug_lines.push(format!("  > {}", line));
                }
            }
        }
        Err(e) => {
            debug_lines.push(format!("✗ OCR error (soft): {}", e));
        }
    }

    debug_lines.push(format!("Debug images saved to: {}", debug_dir.display()));

    // Step 4: Test the full parsing pipeline on raw OCR
    debug_lines.push("--- PARSING TEST (raw OCR → split → parse) ---".into());
    match ocr::recognize_text(&img) {
        Ok(ocr_lines) => {
            let segments: Vec<String> = ocr_lines.iter()
                .flat_map(|line| parser::split_ocr_blob_public(line))
                .collect();
            debug_lines.push(format!("Split into {} segments:", segments.len()));
            for (i, seg) in segments.iter().enumerate() {
                debug_lines.push(format!("  [{}] {}", i, seg));
            }

            let events = parser::parse_ocr_output(&ocr_lines);
            debug_lines.push(format!("Parsed {} loot events:", events.len()));
            for event in &events {
                match event {
                    parser::LootEvent::TrashDrop { item_name, quantity, .. } => {
                        debug_lines.push(format!("  🗑️ Trash: {} x{}", item_name, quantity));
                    }
                    parser::LootEvent::RareDrop { item_name, quantity, .. } => {
                        debug_lines.push(format!("  ⭐ Rare: {} x{}", item_name, quantity));
                    }
                    parser::LootEvent::SilverEarned { amount, .. } => {
                        debug_lines.push(format!("  💰 Silver: {}", amount));
                    }
                }
            }
        }
        Err(e) => {
            debug_lines.push(format!("✗ Could not run parsing test: {}", e));
        }
    }

    Ok(debug_lines)
}

/// Capture the full screen and return it as a base64-encoded PNG for the region selector
#[tauri::command]
fn capture_screenshot() -> Result<String, String> {
    use image::codecs::png::PngEncoder;
    use image::ImageEncoder;

    // Get full screen dimensions
    let (screen_w, screen_h) = unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
        (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN))
    };

    let region = CaptureRegion {
        x: 0,
        y: 0,
        width: screen_w,
        height: screen_h,
    };

    let img = capture::capture_region(&region)?;

    // Encode as PNG
    let mut png_bytes: Vec<u8> = Vec::new();
    let encoder = PngEncoder::new(&mut png_bytes);
    encoder
        .write_image(
            img.as_raw(),
            img.width(),
            img.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| format!("Failed to encode PNG: {}", e))?;

    // Return as base64
    use std::io::Write;
    let mut base64_str = String::from("data:image/png;base64,");
    let engine = base64_encode(&png_bytes);
    base64_str.push_str(&engine);

    Ok(base64_str)
}

/// Simple base64 encoder (avoiding an extra dependency)
fn base64_encode(input: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        result.push(CHARS[((triple >> 18) & 0x3F) as usize] as char);
        result.push(CHARS[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            result.push(CHARS[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
        if chunk.len() > 2 {
            result.push(CHARS[(triple & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
    }
    result
}

// =============================================================================
// Background scan loop
// =============================================================================

fn scan_loop(app: AppHandle, region: CaptureRegion, interval_ms: u64) {
    let mut chat_tracker = SmartChatTracker::new();

    loop {
        // Check if we should stop
        let state = app.state::<AppState>();
        if !*state.is_scanning.lock().unwrap() {
            break;
        }

        // Get active grind spot for item normalization
        let active_spot = state.active_spot.lock().unwrap().clone();

        // Capture → OCR (raw, no preprocessing) → Smart Parse → Normalize → Track
        match capture::capture_region(&region) {
            Ok(img) => {
                match ocr::recognize_text(&img) {
                    Ok(lines) => {
                        if !lines.is_empty() {
                            let mut new_events = chat_tracker.process_scan(&lines);

                            // Normalize item names using grind spot if available
                            if let Some(ref spot) = active_spot {
                                new_events = new_events.into_iter().filter_map(|event| {
                                    match event {
                                        parser::LootEvent::TrashDrop { item_name, quantity, timestamp } => {
                                            if let Some((canonical, is_rare)) = spots::match_item_name(&item_name, spot) {
                                                if is_rare {
                                                    Some(parser::LootEvent::RareDrop { item_name: canonical, quantity, timestamp })
                                                } else {
                                                    Some(parser::LootEvent::TrashDrop { item_name: canonical, quantity, timestamp })
                                                }
                                            } else {
                                                // Doesn't match any known item — probably OCR garbage
                                                log::debug!("Ignoring unrecognized item: {}", item_name);
                                                None
                                            }
                                        }
                                        parser::LootEvent::RareDrop { item_name, quantity, timestamp } => {
                                            if let Some((canonical, _)) = spots::match_item_name(&item_name, spot) {
                                                Some(parser::LootEvent::RareDrop { item_name: canonical, quantity, timestamp })
                                            } else {
                                                Some(parser::LootEvent::RareDrop { item_name, quantity, timestamp })
                                            }
                                        }
                                        other => Some(other),
                                    }
                                }).collect();
                            }

                            if !new_events.is_empty() {
                                log::info!("Detected {} new loot events", new_events.len());
                                state.tracker.process_events(new_events);
                            }
                            // Always emit stats so the timer stays updated
                            let stats = state.tracker.get_stats();

                            // Add silver from trash if spot has silver_per_trash
                            // (This is handled separately from the silver OCR since
                            //  most silver comes from selling trash)
                            let _ = app.emit("stats-update", &stats);
                        }
                    }
                    Err(e) => {
                        log::warn!("OCR error: {}", e);
                    }
                }
            }
            Err(e) => {
                log::warn!("Capture error: {}", e);
            }
        }

        std::thread::sleep(std::time::Duration::from_millis(interval_ms));
    }

    log::info!("Scan loop stopped");
}

// =============================================================================
// App setup
// =============================================================================

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState {
            tracker: SessionTracker::new(),
            capture_region: Mutex::new(CaptureRegion::default()),
            scan_interval_ms: Mutex::new(1000), // 1 second default
            is_scanning: Mutex::new(false),
            active_spot: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            start_session,
            stop_session,
            get_stats,
            reset_session,
            set_capture_region,
            get_capture_region,
            set_scan_interval,
            get_grind_spots,
            set_grind_spot,
            get_active_spot,
            check_bdo_window,
            test_scan,
            capture_screenshot,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
} 