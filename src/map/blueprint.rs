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
    pub fn add_building(&mut self, building: Building) -> Result<(), String> {
        let pos = building.position();
        let dir = building.direction();
        let id = self.buildings.len();
        let all_positions = building.has_building();

        //checks if building inside grid
        if all_positions
            .iter()
            .any(|pos| pos.x >= self.map.width || pos.y >= self.map.height)
        {
            return Err("Can't place out of bounds".to_string());
        }
        //checks if overlap with positions occupied by existing building
        let overlaps = self.buildings.iter().any(|existing| {
            all_positions
                .iter()
                .any(|pos| existing.has_building().contains(pos))
        });
        if overlaps {
            return Err("Building overlaps another building".to_string());
        }
        //doesn't allow placing on DeliveryPoint
        if all_positions.iter().any(|pos| {
            self.map
                .tiles
                .iter()
                .any(|tile| tile.pos == *pos && tile.kind == TileKind::DeliveryPoint)
        }) {
            return Err("Can't place on deliverypoint".to_string());
        }

        //doesn't allow placing on rock
        if all_positions.iter().any(|pos| {
            self.map
                .tiles
                .iter()
                .any(|tile| tile.pos == *pos && tile.kind == TileKind::Rock)
        }) {
            return Err("Can't place on rock".to_string());
        }

        //Placement of Miner has to have ore tile
        if let Building::Miner(_) = &building
            && !all_positions.iter().any(|pos| {
                self.map
                    .tiles
                    .iter()
                    .any(|tile| tile.pos == *pos && matches!(tile.kind, TileKind::Ore(_)))
            })
        {
            return Err("Can't place on deliverypoint".to_string());
        }

        self.buildings.push(building);
        println!("id: {}, x: {}, y: {}, dir: {:#?}", id, pos.x, pos.y, dir);
        Ok(())
    }

    pub fn remove_building(&mut self, pos: Position) -> Result<(), String> {
        if pos.x >= self.map.width || pos.y >= self.map.height {
            return Err("attempt to remove outside of grid".to_string());
        }
        //check if position has building to remove
        if let Some(index) = self
            .buildings
            .iter()
            .position(|building| building.has_building().contains(&pos))
        {
            self.buildings.remove(index);
            Ok(())
        } else {
            return Err("No building at position".to_string());
        }
    }
}
