//! Pure-Rust transport checklist and listing metadata.
//! Listing details are from Google Maps; transport options are SAMPLE content.

pub const NAME: &str = "Tinku ambulance service 24 hours";
pub const CATEGORY: &str = "Ambulance service";
pub const ADDRESS: &str = "MD Block Rd, West Bengal 713205";
pub const PLUS_CODE: &str = "H89M+5P Durgapur, West Bengal";
pub const RATING: &str = "1.5";
pub const REVIEW_COUNT: u32 = 2;

#[derive(Debug, Clone, PartialEq)]
pub struct TransportService {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub note: &'static str,
}

pub const SERVICES: &[TransportService] = &[
    TransportService {
        id: 1,
        name: "Basic Life Support (BLS)",
        category: "Emergency",
        note: "Rapid emergency pickup and hospital transport.",
    },
    TransportService {
        id: 2,
        name: "Oxygen-Equipped Transfer",
        category: "Emergency",
        note: "On-board oxygen cylinder support during transit.",
    },
    TransportService {
        id: 3,
        name: "Hospital-to-Hospital Transfer",
        category: "Patient Transfer",
        note: "Inter-facility patient movement across Durgapur.",
    },
    TransportService {
        id: 4,
        name: "Discharge & Home Drop",
        category: "Patient Transfer",
        note: "Scheduled post-treatment drop to residence.",
    },
    TransportService {
        id: 5,
        name: "Diagnostic & Dialysis Pickup",
        category: "Patient Transfer",
        note: "Routine clinic and scan centre round-trips.",
    },
    TransportService {
        id: 6,
        name: "Stretcher & Wheelchair Assist",
        category: "Support",
        note: "Assisted boarding for limited-mobility patients.",
    },
];

/// Transport services filtered by category; "All" (or empty) returns everything.
pub fn by_category(category: &str) -> Vec<&'static TransportService> {
    SERVICES
        .iter()
        .filter(|s| {
            category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || s.category.eq_ignore_ascii_case(category)
        })
        .collect()
}

/// Counts unique valid service IDs in a comma-separated list, ignoring invalid/unknown IDs.
pub fn checklist_count(ids_csv: &str) -> usize {
    let mut seen: Vec<u32> = Vec::new();
    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if SERVICES.iter().any(|s| s.id == id) && !seen.contains(&id) {
                seen.push(id);
            }
        }
    }
    seen.len()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Hand-rolled JSON array of transport services for a category.
pub fn services_json(category: &str) -> String {
    let rows: Vec<String> = by_category(category)
        .iter()
        .map(|s| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"note\":\"{}\"}}",
                s.id,
                esc(s.name),
                esc(s.category),
                esc(s.note)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_full_list() {
        assert_eq!(by_category("All").len(), SERVICES.len());
        assert_eq!(by_category("").len(), SERVICES.len());
    }

    #[test]
    fn category_filter_case_insensitive() {
        assert_eq!(by_category("emergency").len(), 2);
        assert_eq!(by_category("PATIENT TRANSFER").len(), 3);
        assert!(by_category("unknown").is_empty());
    }

    #[test]
    fn ids_are_unique() {
        for s in SERVICES {
            assert_eq!(SERVICES.iter().filter(|t| t.id == s.id).count(), 1);
        }
    }

    #[test]
    fn checklist_counts_valid_unique_ids() {
        assert_eq!(checklist_count("1,2,2,6"), 3);
        assert_eq!(checklist_count("99,bad,,4"), 1);
        assert_eq!(checklist_count(""), 0);
    }

    #[test]
    fn json_shape() {
        let j = services_json("Support");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("\"name\":\"Stretcher & Wheelchair Assist\""));
        assert_eq!(services_json("none"), "[]");
    }

    #[test]
    fn listing_details_from_maps() {
        assert_eq!(NAME, "Tinku ambulance service 24 hours");
        assert_eq!(RATING, "1.5");
        assert_eq!(REVIEW_COUNT, 2);
        assert!(ADDRESS.contains("MD Block Rd") && ADDRESS.contains("713205"));
    }
}
