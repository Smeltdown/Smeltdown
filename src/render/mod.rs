pub mod buildings;
pub mod colors;
pub mod game_state;
pub mod items;
pub mod map;

/// 100 physical pixels as size per map tile
pub const TILE_SIZE: f32 = 100.0;
pub const ITEM_SIZE: f32 = TILE_SIZE / 6.0;
