use crate::buildings::{self, Building};
use crate::map::blueprint::Building::Miner;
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
    pub fn add_building(&mut self, mut building: Building) -> Result<(), String> {
        let pos = building.position();
        let all_positions = building.occupied_positions();

        // checks if building inside grid
        if all_positions
            .iter()
            .any(|pos| pos.x >= self.map.width || pos.y >= self.map.height)
        {
            return Err("Can't place out of bounds".to_string());
        }
        // checks if overlap with positions occupied by existing building
        let overlaps = self.buildings.iter().any(|existing| {
            all_positions
                .iter()
                .any(|pos| existing.occupied_positions().contains(pos))
        });
        if overlaps {
            return Err("Building overlaps another building".to_string());
        }
        let mut ore = None;
        for pos in &all_positions {
            let tile = self.map.tiles.iter().find(|tile| tile.pos == *pos);

            match tile.map(|tile| &tile.kind) {
                Some(TileKind::DeliveryPoint) => {
                    return Err("Can't place on deliverypoint".to_string());
                }
                Some(TileKind::Rock) => return Err("Can't place on rock".to_string()),
                Some(TileKind::Ore(oretype)) => ore = Some(*oretype),
                None => {}
            }
        }

        // Placement of Miner has to have ore tile
        if let Building::Miner(minerconfig) = &mut building {
            minerconfig.produce = ore.ok_or("Need to place on ore".to_string())?;
        }

        println!(
            "id: {}, x: {}, y: {}, dir: {:#?}",
            self.buildings.len(),
            pos.x,
            pos.y,
            building.direction()
        );
        self.buildings.push(building);
        Ok(())
    }

    pub fn remove_building(&mut self, pos: Position) -> Result<(), String> {
        if pos.x >= self.map.width || pos.y >= self.map.height {
            return Err("attempt to remove outside of grid".to_string());
        }

        // checks if position has building to remove
        if let Some(index) = self
            .buildings
            .iter()
            .position(|building| building.occupied_positions().contains(&pos))
        {
            self.buildings.remove(index);
            Ok(())
        } else {
            return Err("No building at position".to_string());
        }
    }
}
