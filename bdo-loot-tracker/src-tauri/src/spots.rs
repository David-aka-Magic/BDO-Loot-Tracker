use serde::{Deserialize, Serialize};

/// A grind spot definition with its known loot table
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrindSpot {
    pub id: String,
    pub name: String,
    pub region: String,
    /// Known trash loot items at this spot
    pub trash_items: Vec<KnownItem>,
    /// Known rare drops at this spot
    pub rare_items: Vec<KnownItem>,
    /// Silver per trash item (for silver/hr calculation)
    pub silver_per_trash: u64,
}

/// A known item — used to match OCR output against
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnownItem {
    /// The canonical/correct item name
    pub name: String,
    /// Alternative spellings and common OCR misreads
    pub aliases: Vec<String>,
}

impl KnownItem {
    /// Check if an OCR'd name matches this item (fuzzy)
    pub fn matches(&self, ocr_name: &str) -> bool {
        let normalized = normalize(ocr_name);
        let canonical = normalize(&self.name);

        // Exact match on normalized
        if normalized == canonical {
            return true;
        }

        // Check aliases
        for alias in &self.aliases {
            if normalized == normalize(alias) {
                return true;
            }
        }

        // Fuzzy: check if enough of the canonical name's chars are present
        if fuzzy_score(&normalized, &canonical) > 0.55 {
            return true;
        }

        // Check if canonical words appear in OCR output
        let canonical_lower = self.name.to_lowercase();
        let canonical_words: Vec<&str> = canonical_lower
            .split_whitespace()
            .filter(|w| w.len() > 2)
            .collect();

        if canonical_words.len() >= 2 {
            let ocr_lower = ocr_name.to_lowercase();
            let matched_words = canonical_words.iter()
                .filter(|w| ocr_lower.contains(*w))
                .count();
            if matched_words >= canonical_words.len() - 1 {
                return true;
            }
        }

        false
    }
}

fn normalize(s: &str) -> String {
    s.to_lowercase()
        .replace(|c: char| !c.is_alphanumeric(), "")
}

fn fuzzy_score(a: &str, b: &str) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }

    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();

    // Count matching characters (order-aware)
    let mut matches = 0;
    let mut b_used = vec![false; b_chars.len()];

    for ac in &a_chars {
        for (j, bc) in b_chars.iter().enumerate() {
            if !b_used[j] && ac == bc {
                matches += 1;
                b_used[j] = true;
                break;
            }
        }
    }

    let max_len = a_chars.len().max(b_chars.len()) as f64;
    matches as f64 / max_len
}

/// Match an OCR'd item name against a grind spot's known items.
/// Returns the canonical name if matched, or None.
pub fn match_item_name(ocr_name: &str, spot: &GrindSpot) -> Option<(String, bool)> {
    // Check trash items
    for item in &spot.trash_items {
        if item.matches(ocr_name) {
            return Some((item.name.clone(), false));
        }
    }

    // Check rare items
    for item in &spot.rare_items {
        if item.matches(ocr_name) {
            return Some((item.name.clone(), true));
        }
    }

    None
}

// =============================================================================
// Built-in grind spot definitions
// =============================================================================

pub fn get_builtin_spots() -> Vec<GrindSpot> {
    vec![
        GrindSpot {
            id: "abandoned_monastery".into(),
            name: "Abandoned Monastery".into(),
            region: "Calpheon".into(),
            trash_items: vec![
                KnownItem {
                    name: "Faded Bandit Mask".into(),
                    aliases: vec![
                        "faded bandit mask".into(),
                        "fadedbandit mask".into(),
                        "fadedeandit mask".into(),
                        "faded eandit mask".into(),
                        "ff-adedbandit mask".into(),
                        "faded bandlt mask".into(),
                        "faded bandit maskl".into(),
                        "faded banditmask".into(),
                    ],
                },
            ],
            rare_items: vec![],
            silver_per_trash: 12000,
        },
        GrindSpot {
            id: "gyfin_rhasia".into(),
            name: "Gyfin Rhasia Temple (Upper)".into(),
            region: "Kamasylvia".into(),
            trash_items: vec![
                KnownItem {
                    name: "Loot Scroll Fragment".into(),
                    aliases: vec![],
                },
            ],
            rare_items: vec![
                KnownItem {
                    name: "Tungrad Earring".into(),
                    aliases: vec!["tungrad".into()],
                },
            ],
            silver_per_trash: 50000,
        },
        GrindSpot {
            id: "orcs".into(),
            name: "Orc Camp".into(),
            region: "O'dyllita".into(),
            trash_items: vec![
                KnownItem {
                    name: "Orc Trophy".into(),
                    aliases: vec![],
                },
            ],
            rare_items: vec![
                KnownItem {
                    name: "Disto Earring".into(),
                    aliases: vec!["distortion".into(), "disto".into()],
                },
            ],
            silver_per_trash: 28000,
        },
        GrindSpot {
            id: "ash_forest".into(),
            name: "Ash Forest".into(),
            region: "O'dyllita".into(),
            trash_items: vec![
                KnownItem {
                    name: "Ash Halfmoon Kagtunak".into(),
                    aliases: vec!["kagtunak".into()],
                },
            ],
            rare_items: vec![
                KnownItem {
                    name: "Laytenn's Power Stone".into(),
                    aliases: vec!["laytenn".into()],
                },
                KnownItem {
                    name: "Valtarra Eclipsed Belt".into(),
                    aliases: vec!["valtarra".into()],
                },
            ],
            silver_per_trash: 100000,
        },
        GrindSpot {
            id: "thornwood".into(),
            name: "Thornwood Forest".into(),
            region: "O'dyllita".into(),
            trash_items: vec![
                KnownItem {
                    name: "Thornwood Forest Gem Fragment".into(),
                    aliases: vec!["thornwood".into(), "gem fragment".into()],
                },
            ],
            rare_items: vec![
                KnownItem {
                    name: "Disto Earring".into(),
                    aliases: vec!["distortion".into(), "disto".into()],
                },
            ],
            silver_per_trash: 35000,
        },
        GrindSpot {
            id: "custom".into(),
            name: "Custom / Unknown".into(),
            region: "Any".into(),
            trash_items: vec![],
            rare_items: vec![],
            silver_per_trash: 0,
        },
    ]
}