## Overview

```
Blueprint ──synthesize──▶ FlowGraph ──┐
                                      ├─ simulate ──▶ SimulationHandle ──▶ events (see simulation_api.md)
Level ────────────────────────────────┘

FlowGraph    static, built once per run
├─ machines: Vec<Machine>
├─ lanes: Vec<Lane>
└─ lane_order: Vec<u16>

FlowState    per-tick state, changes during a run
├─ machines: Vec<MachineState>
└─ lanes: Vec<LaneState>

FlowView     UI-facing view of a FlowState, sent to the app after every tick
├─ machines: Vec<MachineView>
└─ lanes: Vec<LaneView>
```

Pipeline: the player's `Blueprint` is converted once into an abstract `FlowGraph`. `simulate` runs that graph against
the `Level`'s win condition. `FlowGraph` holds the structure and constants; `FlowState` holds everything that changes
per tick.

## API (`src/simulation/mod.rs`)

- `synthesize(&Blueprint) -> FlowGraph`: converts the player-edited `Blueprint` into a `FlowGraph` (see "Synthesis").
  The buildings and the Map's `DeliveryPoint` tiles become machines and lanes. Private to the simulation, called by
  `simulate`.
- `simulate(Level, &Blueprint) -> SimulationHandle`: synthesizes the `Blueprint` and runs the `FlowGraph` tick by tick
  in a separate thread, checking it against the `Level`'s win condition (target item and rate). The app gets the state
  and the result through the returned `SimulationHandle` (see `simulation_api.md`).

## FlowGraph (`flow_graph.rs`)

Holds the simplified and compiled `Blueprint`. Cannot be created or inspected outside `src/simulation`, but can be
collected and passed to other functions by the rest of the app.

- `Machine`: Something that produces or consumes items. Every machine has an input and an output side. A side it
  doesn't use (e.g. the input of a `Miner`) or that isn't connected to a lane is `None`. Also has buffers: the input
  buffer of each ingredient holds up to 2× its recipe amount.
  - Output: one fixed `output_target`, a lane slot chosen during synthesis (see "Machines"). If that slot is blocked,
    the item waits in the output buffer.
  - Input: an ordered list of `input_sources`, reaching up to `MAX_INPUT_REACH` (2) belt tiles with 2 lanes each.
    Each tick a machine takes one item, from the first source that holds a usable one. A delivery point reads only
    the last slot of both lanes of the belt pointing at it and takes up to one item per lane each tick.
  - `Miner`, `Assembler` and `DeliveryPoint` are all simplified to this type.
- `Lane`: One side of a belt chain. Every chain of connected `Belt` buildings compiles to two lanes, `Left` then
  `Right`, with consecutive ids and identical `positions`. `Left` is the left-hand side looking along the belt's
  direction. `feeds_into` is the slot that receives the items leaving the lane, `None` if the lane ends.
- `lane_order`: the ids of the lanes in the order they are ticked, target lanes first (see `tick.md`, "Lane order").

## Synthesis (`src/simulation/synthesize/`)

`synthesize` works in three steps: `compress_belts` (`convert_belts.rs`) builds the lanes, `convert_to_machine.rs`
attaches the machines to them, and `downstream_first` (`convert_belts.rs`) computes `lane_order`.

### Belts to lanes (`compress_belts`)

Returns a `CompressedBelts`: the `lanes`, the first slot of each belt tile on each of its two lanes
(`lane_slot_by_tile`) and the belt buildings by position (`belt_tile_at`). The machines use the last two.

- **Feeders:** a belt tile feeds the tile in front of it, unless the belt there points back at it (head-on).
- **Main feeder:** a tile with one feeder takes it as its main feeder. With several feeders only the straight one (same
  direction as the tile) is the main feeder.
- **Chains:** a tile without a main feeder starts a chain. A chain continues into the tile in front of it only if its
  last tile is that tile's main feeder. Closed loops, where every tile has a main feeder, are found in a second pass.
  Every tile adds 4 slots to each lane.
- **`feeds_into`:** where a chain ends at another belt tile, both of its lanes get a `feeds_into`:
  - **Closed loop:** the main feeder of the front tile is the last tile itself. The lane feeds the same side at
    slot offset 0, which is its own start.
  - **Side-load:** the items enter the lane of the front tile nearest to the feeding belt (`Side::near_side`) at
    slot offset 2 of that tile. Both lanes of the feeding chain go into this one lane.
  - **Along the flow or head-on:** no `feeds_into`, the items wait at the end of the lane.
- **P-shapes and cycles:** a chain may side-load into itself (P-shape) or into a chain that feeds it back. Both are
  allowed (see `tick.md`, "Lane order").

### Machines (`convert_to_machine.rs`)

- **Miner:** a miner without a belt in front of it can't deliver anything and gets no machine. Otherwise it outputs
  onto one fixed lane of the belt in front of it, at the first slot of that tile:
  - belt in the same direction as the miner: the `Right` lane
  - belt in the opposite direction: no output, no machine
  - belt at the miner's side: the lane nearest to the miner (`Side::near_side`)
- **Delivery point:** every belt that points at a delivery tile gives one machine. A delivery tile has no machine for a
  direction without such a belt.

## FlowState (`flow_state.rs`)

The state of the simulation at the end of each tick. Internal simulation datatype.

- `MachineState`: Holds the current progress + buffer states.
- `LaneState`: Holds the entire explicit state of a `FlowGraph` `Lane`.
  - A single (uncompiled) Belt Building has 4 slots.
  - This state has a single Box with all slots of a compiled (see FlowGraph) `Lane` explicitly (i.e. via
    Option<Item>)

## FlowView (`flow_view.rs`)

The UI-facing, read-only version of a `FlowState`, built after every tick and sent to the app (see `simulation_api.md`).
Everything is precomputed (percentages are integers), so the UI does not have to interpret simulation internals. It only
knows `Position`s; what is built there (e.g. the direction of a belt) is in the `Blueprint`.

- `MachineView`: the `position`, the `progress` of the current production in percent (`0` while idle) and how full each
  input and the output buffer are, in percent.
- `LaneView`: the `positions` of the lane's tiles, the item in each slot and the `side` of the lane on the belt it is
  on. Slot `s` is on tile `positions[s / 4]`. The two lanes of a chain are consecutive entries (see `Lane`).
