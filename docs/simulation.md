## Overview

```
Blueprint ──synthesize──▶ FlowGraph ──┐
                                      ├─ simulate ──▶ SimulationHandle ──▶ events (see simulation_api.md)
Level ────────────────────────────────┘

FlowGraph    static, built once per run
 ├─ machines: Vec<Machine>
 └─ lanes: Vec<Lane>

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

- `synthesize(&Blueprint) -> FlowGraph`: converts the player-edited `Blueprint` into a `FlowGraph`. All building types
  become machines and lanes. The Map's `DeliveryPoint` tiles also become `Machine`. Private to the simulation, called by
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
    - Output: one fixed `output_target`, the nearest lane of the belt in front of it (`Right` if the belt faces the
      same way as the machine). If that slot is blocked, the item waits in the output buffer.
    - Input: an ordered list of `input_sources`, reaching up to `MAX_INPUT_REACH` (2) belt tiles with 2 lanes each.
      Each tick a machine takes one item, from the first source that holds a usable one. A delivery point reads only
      the last slot of both lanes of the belt pointing at it and takes up to one item per lane each tick. An assembler
      reads the belts behind its `input_tile` and only takes the items its recipe needs.
    - `Miner`, `Assembler` and `DeliveryPoint` are all simplified to this type.
- `Lane`: One side of a belt chain. Every chain of connected `Belt` buildings compiles to two lanes, `Left` then
  `Right`, with consecutive ids and identical `positions`. `Left` is the left-hand side looking along the belt's
  direction.

## FlowState (`flow_state.rs`)

The state of the simulation at the end of each tick. Internal simulation datatype.

- `MachineState`: Holds the current progress + buffer states.
- `LaneState`: Holds the entire explicit state of a FlowGraph `Lane`.
    - A single (uncompiled) Belt Building has 4 slots.
    - This state has a single Box with all slots of a compiled (see FlowGraph) `Lane` explicitly (i.e. via
      Option<Item>)

## FlowView (`flow_view.rs`)

The UI-facing, read-only version of a `FlowState`, built after every tick and sent to the app (see `simulation_api.md`).
Everything is precomputed (percentages are integers), so the UI does not have to interpret simulation internals. It only
knows `Position`s; what is built there (e.g. the direction of a belt) is in the `Blueprint`.

- `MachineView`: the `position`, the `progress` of the current production in percent (`0` while idle) and how full each
  input and the output buffer are, in percent.
- `LaneView`: the `positions` of the lane's tiles, the item in each slot and the `side` of the lane on the belt it is on. Slot `s` is on tile `positions[s / 4]`.
  Lanes of the same chain are consecutive entries with identical positions, Left first.
