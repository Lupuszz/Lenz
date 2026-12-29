//! Pemetaan kamera ke grup (kategori) untuk filter sidebar Lenz.
//! Satu sumber kebenaran: ubah `GROUP_MAP` untuk menambah / memindahkan kamera.
//! Kamera baru yang belum terdaftar otomatis fallback ke `Group::Indoor`.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Group {
    All,
    Indoor,
    Outdoor,
    Utility,
}

impl Group {
    pub const ALL: [Group; 4] = [Group::All, Group::Indoor, Group::Outdoor, Group::Utility];

    pub fn label(self) -> &'static str {
        match self {
            Group::All => "All Cameras",
            Group::Indoor => "Indoor",
            Group::Outdoor => "Outdoor",
            Group::Utility => "Utility",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Group::All => "all",
            Group::Indoor => "indoor",
            Group::Outdoor => "outdoor",
            Group::Utility => "utility",
        }
    }

    /// Apakah kamera bernama `name` termasuk grup ini.
    pub fn matches(self, name: &str) -> bool {
        self == Group::All || classify(name) == self
    }
}

/// Pemetaan awal nama kamera -> grup (dicocokkan tanpa membedakan huruf besar/kecil).
pub const GROUP_MAP: &[(&str, Group)] = &[
    ("Lobby", Group::Indoor),
    ("Staff Room", Group::Indoor),
    ("Dining 1", Group::Indoor),
    ("Dining 2", Group::Indoor),
    ("Meeting Room", Group::Indoor),
    ("Master Corridor", Group::Indoor),
    ("Dir. Corridor", Group::Indoor),
    ("Front Terrace", Group::Outdoor),
    ("Musholla", Group::Outdoor),
    ("Security", Group::Outdoor),
    ("Panel Room", Group::Utility),
    ("WTP Room", Group::Utility),
];

/// Fallback kamera baru / tidak dikenal: Indoor.
pub fn classify(name: &str) -> Group {
    let n = name.trim();
    GROUP_MAP
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(n))
        .map(|(_, g)| *g)
        .unwrap_or(Group::Indoor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_known_cameras() {
        assert_eq!(classify("Lobby"), Group::Indoor);
        assert_eq!(classify("  front terrace "), Group::Outdoor);
        assert_eq!(classify("WTP Room"), Group::Utility);
        assert_eq!(classify("lobby"), Group::Indoor);
    }

    #[test]
    fn unknown_camera_falls_back_to_indoor() {
        assert_eq!(classify("Kamera Baru 13"), Group::Indoor);
    }

    #[test]
    fn all_matches_everything() {
        assert!(Group::All.matches("Apa saja"));
        assert!(!Group::Outdoor.matches("Lobby"));
    }
}
