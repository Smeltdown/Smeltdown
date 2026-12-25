use crate::buildings::Building;
use crate::buildings::BuildingKind;
use crate::map::grid::Position;
use crate::map::{Map, TileKind};

/// A map plus what the player built on it.
#[readonly::make]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blueprint {
    /// Read-only generated Map
    #[readonly]
    pub map: Map,
    pub buildings: Vec<Building>,
}

impl Blueprint {
    pub fn new(map: Map) -> Self {
        Self {
            map,
            buildings: Vec::new(),
        }
    }
    /// Places a building. Fails if it is out of bounds, overlaps another building or sits on
    /// rock or the delivery point. A miner needs ore under it and takes its ore type from there.
    pub fn add_building(&mut self, mut building: Building) -> Result<(), String> {
        let footprint = building.occupied_tiles();

        // Must lie inside the grid
        if footprint
            .iter()
            .any(|pos| pos.x >= self.map.width || pos.y >= self.map.height)
        {
            return Err("Can't place out of bounds".to_string());
        }
        // Must not overlap an existing building
        let overlaps = self.buildings.iter().any(|existing| {
            let existing_footprint = existing.occupied_tiles();
            footprint
                .iter()
                .any(|tile| existing_footprint.contains(tile))
        });
        if overlaps {
            return Err("Building overlaps another building".to_string());
        }
        let mut ore_under = None;
        for pos in &footprint {
            let tile = self.map.tiles.iter().find(|tile| tile.pos == *pos);

            match tile.map(|tile| &tile.kind) {
                Some(TileKind::DeliveryPoint) => {
                    return Err("Can't place on deliverypoint".to_string());
                }
                Some(TileKind::Rock) => return Err("Can't place on rock".to_string()),
                Some(TileKind::Ore(ore)) => ore_under = Some(*ore),
                None => {}
            }
        }

        // A miner mines the ore it stands on
        if let BuildingKind::Miner { output_ore, .. } = &mut building.kind {
            *output_ore = ore_under.ok_or("Need to place on ore".to_string())?;
        }

        println!(
            "id: {}, x: {}, y: {}, dir: {:#?}",
            self.buildings.len(),
            building.position.x,
            building.position.y,
            building.direction
        );
        self.buildings.push(building);
        Ok(())
    }

    pub fn remove_building(&mut self, pos: Position) -> Result<(), String> {
        if pos.x >= self.map.width || pos.y >= self.map.height {
            return Err("attempt to remove outside of grid".to_string());
        }

        // The building covering this tile
        let index = self
            .buildings
            .iter()
            .position(|building| building.occupied_tiles().contains(&pos))
            .ok_or("No building at position")?;
        {
            self.buildings.remove(index);
            Ok(())
        }
    }
}
