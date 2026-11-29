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

## Level

Immutable. Stores the Map, the reference solution, the generation parameters and the win condition.

- `map`: the generated `Map`.
- `reference_solution`: buildings of the reference solution, placed on `map`.
- `seed` and `difficulty`: the generator inputs.
- `target_item` and `target_per_minute`: the win condition.
- `target_item` is an `Item` (`src/items`).

## Blueprint

Stores buildings placed by the player + Map.

- `Blueprint::new(map)` starts with no buildings.
- `map` is read-only, `buildings` is public.
