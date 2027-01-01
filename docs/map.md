## Overview

```
Map ── width, height: u16
    └─ tiles: Vec<Tile>        Tile { kind: TileKind, pos: Position }

Level ── map: Map                           generated, immutable
      ├─ reference_solution: Vec<Building>
      ├─ seed: String
      ├─ difficulty: Difficulty
      ├─ target_item: Item
      └─ target_per_minute: u16

Blueprint ── map: Map        what the player edits
          └─ buildings: Vec<Building>

Building ── position: Position       top-left tile
         ├─ direction: Direction
         └─ kind: BuildingKind       Miner { output_ore, production_ticks } | Belt | Assembler { recipe }
```

`Level` is the generator's output. `Blueprint` is the player's working state, started from a `Map`.

## Map

Immutable. Stores the terrain: its size and tiles.

- Tiles are stored sparsely. A position without a tile is empty.
- `TileKind`: `Rock`, `DeliveryPoint` or `Ore(Ore)`.
- All `DeliveryPoint` tiles should act as the same delivery point (even if not connected).
- `Map::new(width, height, tiles)` returns `Err(String)` if:
    - a tile is out of bounds,
    - two tiles share a position,
    - there is no delivery tile.
- `tiles_at(top_left, width, height)` returns the tiles in that area. Positions without a tile are skipped.

## Level

Immutable. Stores the Map, the reference solution, the generation parameters and the win condition.

- `map`: the generated `Map`.
- `reference_solution`: buildings of the reference solution, placed on `map`.
- `seed` and `difficulty`: the generator inputs.
- `target_item` and `target_per_minute`: the win condition.
- `target_item` is an `Item` (`src/items`).

## Building

Something the player places. Created with `Building::belt(position, direction)`,
`Building::miner(position, direction, tiles)` or `Building::assembler(position, direction, recipe)`.

- `position` is the top-left tile of its footprint, `direction` is the way it faces.
- `size()` is the side length of its square footprint: 1 for a belt, 2 for a miner or assembler. `occupied_tiles()`
  lists the tiles it covers.
- `output_tile()` is the tile it passes its items to: one step in front of the right-hand tile of its front edge
  (looking in its direction).
- `input_tile()` is the tile it takes its items through: the left-hand tile of its back edge (looking in its
  direction). Only assemblers take items.
- `Building::miner` takes the map tiles under the miner (see `Map::tiles_at`). It returns `Err(String)` if they hold no
  ore or more than one ore type. Otherwise the miner mines that ore.
- An assembler crafts its `Recipe` (`src/items/recipe.rs`): `inputs` (an item and an amount each), one `output` and the
  `ticks` a craft takes.

## Blueprint

Stores buildings placed by the player + Map.

- `Blueprint::new(map)` starts with no buildings.
- `map` is read-only, `buildings` is public.
- `add_building(building)` returns `Err(String)` if the building:
    - is (partly) out of bounds,
    - overlaps another building,
    - covers a `Rock` or `DeliveryPoint` tile.
- `remove_building(pos)` removes the building covering the tile `pos`. It returns `Err(String)` if `pos` is out of
  bounds or no building covers it.
