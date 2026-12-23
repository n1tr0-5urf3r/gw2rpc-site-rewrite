//! The maps on which positions may be shared. The map page uses the same file.

use serde::Deserialize;
use std::collections::HashMap;

const MAPS: &str = include_str!("../../site/data/live-maps.json");

#[derive(Deserialize)]
struct Map {
    /// West, north, east and south border in continent coordinates.
    rect: [f64; 4],
}

/// Clients round positions before they send them, which can move them slightly beyond the border.
const TOLERANCE: f64 = 48.0;

pub struct Maps(HashMap<u32, Map>);

impl Maps {
    pub fn load() -> Self {
        Self(serde_json::from_str(MAPS).expect("live-maps.json is checked by a test"))
    }

    /// Whether sharing is allowed on this map and the position lies on it.
    pub fn contains(&self, map: u32, x: f64, y: f64) -> bool {
        self.0.get(&map).is_some_and(|Map { rect: [west, north, east, south] }| {
            (west - TOLERANCE..=east + TOLERANCE).contains(&x) && (north - TOLERANCE..=south + TOLERANCE).contains(&y)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_positions_on_open_world_maps() {
        let maps = Maps::load();

        assert!(maps.contains(15, 44000.0, 29000.0), "Queensdale");
        assert!(maps.contains(15, 42600.0, 30480.0), "rounded beyond the corner of Queensdale");
        assert!(!maps.contains(15, 10.0, 29000.0), "outside of Queensdale");
        assert!(!maps.contains(15, f64::NAN, 29000.0));
        assert!(!maps.contains(38, 10000.0, 14000.0), "Eternal Battlegrounds");
        assert!(!maps.contains(1062, 36664.0, 29917.0), "Spirit Vale");
        assert!(!maps.contains(1215, 58000.0, 43000.0), "Windswept Haven, a guild hall");
    }
}
