use chrono::{DateTime, Local};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

/// A single parsed loot event from the system chat
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum LootEvent {
    TrashDrop {
        item_name: String,
        quantity: u64,
        timestamp: DateTime<Local>,
    },
    RareDrop {
        item_name: String,
        quantity: u64,
        timestamp: DateTime<Local>,
    },
    SilverEarned {
        amount: u64,
        source: String,
        timestamp: DateTime<Local>,
    },
}

/// Aggregated session statistics
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionStats {
    pub total_trash: u64,
    pub total_silver: u64,
    pub rare_drops: Vec<RareDropEntry>,
    pub trash_items: std::collections::HashMap<String, u64>,
    pub start_time: Option<DateTime<Local>>,
    pub elapsed_seconds: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RareDropEntry {
    pub item_name: String,
    pub quantity: u64,
    pub timestamp: DateTime<Local>,
}

impl SessionStats {
    pub fn trash_per_hour(&self) -> f64 {
        if self.elapsed_seconds <= 0.0 {
            return 0.0;
        }
        (self.total_trash as f64) / (self.elapsed_seconds / 3600.0)
    }

    pub fn silver_per_hour(&self) -> f64 {
        if self.elapsed_seconds <= 0.0 {
            return 0.0;
        }
        (self.total_silver as f64) / (self.elapsed_seconds / 3600.0)
    }
}

// =============================================================================
// BDO System Chat Patterns
// =============================================================================
// These regex patterns match the typical BDO system chat messages.
// You may need to adjust these based on your game language/region.
//
// Common BDO loot messages (as seen by OCR):
//   OCR often dumps all lines into one big string. We need to split on
//   repeating patterns first, then parse each entry.
//   Typical OCR output:
//     "Iou have obtained [Faded Bandit Maskl x6. Iou have obtained [Faded Bandit Maskl x4_"
//   OCR quirks: Y→I/l, ]→l, [→I/E/{, .→_, obtained→obcalned/obtalned
// =============================================================================

static RE_OBTAINED_ITEM: LazyLock<Regex> = LazyLock::new(|| {
    // Matches a single loot entry from the OCR blob
    // Captures: (1) item name, (2) quantity
    Regex::new(r"(?i)(?:system\s+)?(?:[IlY\{]?ou|you)\s+have\s+\w+\s+(?:\S\s*)?[\[\|IlE\{]([^\]\|lx]+?)[\]\|l]\s*x\s*(\d+)")
        .expect("Failed to compile obtained item regex")
});

static RE_SILVER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(\d[\d,]*)\s*silver")
        .expect("Failed to compile silver regex")
});

static RE_RARE_DROP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:rare|special)\s*(?:drop|item)\s*:?\s*[\[\|IlE\{]\s*(.+?)\s*[\]\|l]\s*x?\s*(\d+)?")
        .expect("Failed to compile rare drop regex")
});

/// Regex to find individual loot entries within an OCR blob
static RE_ENTRY_FINDER: LazyLock<Regex> = LazyLock::new(|| {
    // Match each "you have obtained ... xN" entry individually
    // Handles OCR quirks: Y/I/l/{/( as first char, various misspellings of "obtained"
    Regex::new(r"(?i)(?:system\s+)?[IlY\{\(]?(?:ou|you)\s+have\s+\w+\s+[^\d]+?x\s*\d+[._]?")
        .expect("Failed to compile entry finder regex")
});

fn split_ocr_blob(text: &str) -> Vec<String> {
    let entries: Vec<String> = RE_ENTRY_FINDER
        .find_iter(text)
        .map(|m| m.as_str().trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    if entries.is_empty() {
        vec![text.to_string()]
    } else {
        entries
    }
}

/// Public wrapper for split_ocr_blob (used by test_scan debug)
pub fn split_ocr_blob_public(text: &str) -> Vec<String> {
    split_ocr_blob(text)
}

/// List of known rare items in BDO (add more as needed)
/// Used as a fallback to identify rare drops even without the "rare drop" prefix
const KNOWN_RARE_ITEMS: &[&str] = &[
    "tungrad",
    "narc",
    "laytenn",
    "eye of the ruins ring",
    "orkinrad",
    "disto",
    "distortion",
    "map piece",
    "compass piece",
    "pot piece",
    "flame of despair",
    "dawn of earth",
    "embers",
    "kagtunak",
    "elkarr",
    "dehkia",
    "fallen god",
    "vaha",
    "jetina",
    "ominous ring",
    "ring of crescent",
    "sicil",
    "ogre ring",
    "serap",
    "basilisk",
    "centaurus",
    "scroll written in ancient language",
    "pity",
];

/// Cleans up an item name from OCR artifacts
fn clean_item_name(raw: &str) -> String {
    raw.trim()
        // Remove leading/trailing brackets, pipes, I/l that are bracket artifacts
        .trim_start_matches(|c: char| matches!(c, '[' | ']' | '|' | 'I' | 'l') && !c.is_alphabetic())
        .trim_end_matches(|c: char| matches!(c, '[' | ']' | '|'))
        // Remove leading icon artifacts (emoji-like chars OCR might pick up)
        .trim_start_matches(|c: char| !c.is_ascii_alphanumeric() && c != '\'')
        .trim()
        .to_string()
}

/// Parses a single line of OCR text and returns any loot events found
pub fn parse_line(line: &str) -> Vec<LootEvent> {
    let mut events = Vec::new();
    let now = Local::now();
    let line_trimmed = line.trim();

    if line_trimmed.is_empty() {
        return events;
    }

    // Check for rare drop prefix first
    if let Some(caps) = RE_RARE_DROP.captures(line_trimmed) {
        let item_name = clean_item_name(caps.get(1).map(|m| m.as_str()).unwrap_or_default());
        let quantity = caps
            .get(2)
            .and_then(|m| m.as_str().parse::<u64>().ok())
            .unwrap_or(1);

        if !item_name.is_empty() {
            events.push(LootEvent::RareDrop {
                item_name,
                quantity,
                timestamp: now,
            });
            return events;
        }
    }

    // Check for silver
    if let Some(caps) = RE_SILVER.captures(line_trimmed) {
        let amount_str = caps.get(1).map(|m| m.as_str()).unwrap_or("0");
        let amount = amount_str.replace(',', "").parse::<u64>().unwrap_or(0);

        if amount > 0 {
            events.push(LootEvent::SilverEarned {
                amount,
                source: line_trimmed.to_string(),
                timestamp: now,
            });
        }
    }

    // Check for obtained items
    if let Some(caps) = RE_OBTAINED_ITEM.captures(line_trimmed) {
        let item_name = clean_item_name(caps.get(1).map(|m| m.as_str()).unwrap_or_default());
        let quantity = caps
            .get(2)
            .and_then(|m| m.as_str().parse::<u64>().ok())
            .unwrap_or(1);

        if !item_name.is_empty() {
            let is_rare = is_known_rare_item(&item_name);

            if is_rare {
                events.push(LootEvent::RareDrop {
                    item_name,
                    quantity,
                    timestamp: now,
                });
            } else {
                events.push(LootEvent::TrashDrop {
                    item_name,
                    quantity,
                    timestamp: now,
                });
            }
        }
    }

    events
}

/// Checks if an item name matches any known rare items
fn is_known_rare_item(item_name: &str) -> bool {
    let lower = item_name.to_lowercase();
    KNOWN_RARE_ITEMS.iter().any(|rare| lower.contains(rare))
}

/// Parses multiple lines of OCR output, splitting any blobs into individual entries first
pub fn parse_ocr_output(lines: &[String]) -> Vec<LootEvent> {
    lines.iter()
        .flat_map(|line| split_ocr_blob(line))
        .flat_map(|segment| parse_line(&segment))
        .collect()
}

/// Fingerprint of a parsed loot entry — used to compare between scans.
/// We compare these instead of raw OCR text since OCR is inconsistent.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LootFingerprint {
    /// Normalized item name (lowercase, stripped of OCR artifacts)
    pub name_normalized: String,
    /// Quantity
    pub quantity: u64,
}

impl LootFingerprint {
    fn from_event(event: &LootEvent) -> Self {
        match event {
            LootEvent::TrashDrop { item_name, quantity, .. } => Self {
                name_normalized: normalize_name(item_name),
                quantity: *quantity,
            },
            LootEvent::RareDrop { item_name, quantity, .. } => Self {
                name_normalized: normalize_name(item_name),
                quantity: *quantity,
            },
            LootEvent::SilverEarned { amount, .. } => Self {
                name_normalized: "silver".to_string(),
                quantity: *amount,
            },
        }
    }
}

/// Normalize item name for fuzzy comparison
fn normalize_name(name: &str) -> String {
    name.to_lowercase()
        .replace(|c: char| !c.is_alphanumeric() && c != ' ', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Tracks BDO's non-clearing chat by comparing parsed loot fingerprints
/// between scans to detect only new entries.
///
/// Strategy: BDO chat is a fixed-size scrolling window. New entries appear
/// at the bottom, old ones scroll off the top. We keep the fingerprint list
/// from the previous scan and find where the current scan's entries overlap
/// with it. Everything after the overlap is new.
pub struct SmartChatTracker {
    /// Fingerprints from the previous scan, in order (top to bottom)
    prev_fingerprints: Vec<LootFingerprint>,
    /// Whether we've done the initial baseline scan
    initialized: bool,
}

impl SmartChatTracker {
    pub fn new() -> Self {
        Self {
            prev_fingerprints: Vec::new(),
            initialized: false,
        }
    }

    /// Process OCR lines from a scan.
    /// Returns only the NEW loot events that weren't in the previous scan.
    pub fn process_scan(&mut self, lines: &[String]) -> Vec<LootEvent> {
        // Split OCR blob into individual entries and parse them
        let segments: Vec<String> = lines.iter()
            .flat_map(|line| split_ocr_blob(line))
            .collect();

        let all_events: Vec<LootEvent> = segments.iter()
            .flat_map(|seg| parse_line(seg))
            .collect();

        if all_events.is_empty() {
            return Vec::new();
        }

        let current_fingerprints: Vec<LootFingerprint> = all_events.iter()
            .map(LootFingerprint::from_event)
            .collect();

        // First scan: set baseline, don't emit
        if !self.initialized {
            self.prev_fingerprints = current_fingerprints;
            self.initialized = true;
            log::info!(
                "Baseline set: {} entries on screen",
                self.prev_fingerprints.len()
            );
            return Vec::new();
        }

        // Find overlap: look for the longest suffix of prev_fingerprints
        // that matches a prefix of current_fingerprints.
        // This tells us where the "old" entries end and "new" ones begin.
        let new_start = find_new_entries_start(&self.prev_fingerprints, &current_fingerprints);

        let new_events: Vec<LootEvent> = if new_start < all_events.len() {
            all_events[new_start..].to_vec()
        } else {
            Vec::new()
        };

        if !new_events.is_empty() {
            log::info!(
                "Detected {} new entries (overlap at index {})",
                new_events.len(),
                new_start
            );
        }

        // Update state
        self.prev_fingerprints = current_fingerprints;

        new_events
    }

    /// Reset the tracker (e.g., when starting a new session)
    pub fn reset(&mut self) {
        self.prev_fingerprints.clear();
        self.initialized = false;
    }
}

/// Find where new entries start in the current scan by finding overlap
/// with the previous scan.
///
/// BDO chat scrolls: if prev was [A,B,C,D,E,F,G,H] and current is
/// [D,E,F,G,H,I,J,K], we need to find that D,E,F,G,H overlap and
/// I,J,K are new (return index 5).
fn find_new_entries_start(
    prev: &[LootFingerprint],
    current: &[LootFingerprint],
) -> usize {
    if prev.is_empty() {
        return 0;
    }

    // Try to find the longest suffix of `prev` that appears as a
    // contiguous subsequence starting from some position in `current`.
    // We search from the longest possible overlap down to 1.

    let max_overlap = prev.len().min(current.len());

    for overlap_len in (1..=max_overlap).rev() {
        // Take the last `overlap_len` items from prev
        let prev_suffix = &prev[prev.len() - overlap_len..];

        // Check if current starts with this suffix (allowing for fuzzy matching)
        if current.len() >= overlap_len {
            let current_prefix = &current[..overlap_len];

            if fingerprints_match(prev_suffix, current_prefix) {
                // Found overlap! New entries start after the overlap.
                return overlap_len;
            }
        }
    }

    // No overlap found — this could mean the chat scrolled completely,
    // or OCR was very different. To be safe, treat everything as new
    // BUT cap it to avoid massive over-counting.
    // If current has way more entries than we'd expect as "new", 
    // it's probably a full refresh — return all as baseline.
    if current.len() > 3 {
        log::warn!(
            "No overlap found with previous scan. Treating as new baseline to avoid over-counting."
        );
        current.len() // return len = no new entries (reset baseline)
    } else {
        0 // small number, probably all new
    }
}

/// Check if two fingerprint slices match (with fuzzy name comparison)
fn fingerprints_match(a: &[LootFingerprint], b: &[LootFingerprint]) -> bool {
    if a.len() != b.len() {
        return false;
    }

    a.iter().zip(b.iter()).all(|(fa, fb)| {
        // Quantities must match exactly
        if fa.quantity != fb.quantity {
            return false;
        }
        // Names must be similar (fuzzy match to handle OCR inconsistency)
        fuzzy_name_match(&fa.name_normalized, &fb.name_normalized)
    })
}

/// Fuzzy string comparison for OCR'd item names.
/// Returns true if the names are "close enough" to be the same item.
fn fuzzy_name_match(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }

    // Check if one contains the other (handles partial OCR reads)
    if a.contains(b) || b.contains(a) {
        return true;
    }

    // Simple character overlap ratio
    let a_chars: std::collections::HashSet<char> = a.chars().collect();
    let b_chars: std::collections::HashSet<char> = b.chars().collect();
    let intersection = a_chars.intersection(&b_chars).count();
    let union = a_chars.union(&b_chars).count();

    if union == 0 {
        return false;
    }

    let similarity = intersection as f64 / union as f64;
    similarity > 0.6
}

#[cfg(test)]

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_obtained_trash() {
        let events = parse_line("You have obtained [Black Stone Fragment] x3");
        assert_eq!(events.len(), 1);
        if let LootEvent::TrashDrop { quantity, .. } = &events[0] {
            assert_eq!(*quantity, 3);
        } else {
            panic!("Expected TrashDrop, got {:?}", events[0]);
        }
    }

    #[test]
    fn test_parse_bdo_ocr_output() {
        // This is what OCR actually produces from BDO
        let events = parse_line("System You have Obtained I Faded Bandit Maskl x 6.");
        assert!(!events.is_empty(), "Should parse OCR output from BDO");
    }

    #[test]
    fn test_parse_system_prefix() {
        let events = parse_line("System You have obtained [Faded Bandit Mask] x6.");
        assert_eq!(events.len(), 1);
        if let LootEvent::TrashDrop { quantity, .. } = &events[0] {
            assert_eq!(*quantity, 6);
        } else {
            panic!("Expected TrashDrop, got {:?}", events[0]);
        }
    }

    #[test]
    fn test_parse_silver() {
        let events = parse_line("You have obtained 1,500,000 Silver");
        assert!(!events.is_empty());
        if let LootEvent::SilverEarned { amount, .. } = &events[0] {
            assert_eq!(*amount, 1_500_000);
        } else {
            panic!("Expected SilverEarned");
        }
    }

    #[test]
    fn test_parse_rare_drop() {
        let events = parse_line("Rare drop: [Tungrad Earring] x1");
        assert_eq!(events.len(), 1);
        if let LootEvent::RareDrop { item_name, .. } = &events[0] {
            assert_eq!(item_name, "Tungrad Earring");
        } else {
            panic!("Expected RareDrop");
        }
    }

    #[test]
    fn test_known_rare_detection() {
        let events = parse_line("You have obtained [Distortion Earring] x1");
        assert_eq!(events.len(), 1);
        assert!(matches!(&events[0], LootEvent::RareDrop { .. }));
    }

    #[test]
    fn test_smart_tracker_baseline() {
        let mut tracker = SmartChatTracker::new();

        // First scan: baseline, nothing counted
        let lines1 = vec![
            "ou have obtained [Faded Bandit Maskl x6. ou have obtained [Faded Bandit Maskl x4. ou have obtained [Faded Bandit Maskl x4.".to_string()
        ];
        let events1 = tracker.process_scan(&lines1);
        assert_eq!(events1.len(), 0, "First scan should be baseline");
    }

    #[test]
    fn test_smart_tracker_detects_new() {
        let mut tracker = SmartChatTracker::new();

        // Baseline: [mask x6, mask x4, mask x4]
        let lines1 = vec![
            "ou have obtained [Faded Bandit Maskl x6. ou have obtained [Faded Bandit Maskl x4. ou have obtained [Faded Bandit Maskl x4.".to_string()
        ];
        tracker.process_scan(&lines1);

        // New scan: old entries scrolled up, 2 new at bottom
        // [mask x4, mask x4, mask x4, mask x6, mask x4]
        // overlap: mask x4, mask x4 from previous bottom
        // new: mask x4, mask x6, mask x4
        let lines2 = vec![
            "ou have obtained [Faded Bandit Maskl x4. ou have obtained [Faded Bandit Maskl x4. ou have obtained [Faded Bandit Maskl x4. ou have obtained [Faded Bandit Maskl x6. ou have obtained [Faded Bandit Maskl x4.".to_string()
        ];
        let events2 = tracker.process_scan(&lines2);
        assert!(!events2.is_empty(), "Should detect new entries after scroll");
    }
}