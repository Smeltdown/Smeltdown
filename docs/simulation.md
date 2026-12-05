## Overview

```
Blueprint ──synthesize──▶ FlowGraph ──┐
                                      ├─ simulate ──▶ Result
Level ────────────────────────────────┘

FlowGraph    static, built once per run
 ├─ machines: Vec<Machine>
 └─ belts: Vec<Belt>

FlowState    per-tick state, changes during a run
 ├─ machines: Vec<MachineState>
 └─ belts: Vec<BeltState>
```

Pipeline: the player's `Blueprint` is converted once into an abstract `FlowGraph`. `simulate` runs that graph against
the `Level`'s win condition. `FlowGraph` holds the structure and constants; `FlowState` holds everything that changes
per tick.

## API (`src/simulation/mod.rs`)

- `synthesize(&Blueprint) -> FlowGraph`: converts the player-edited `Blueprint` into a `FlowGraph`. All building types
  become machines and belts. The Map's `DeliveryPoint` tiles also become `Machine`.
- `simulate(Level, FlowGraph) -> Result`: runs the `FlowGraph` tick by tick and checks it against the `Level`'s win
  condition (target item and rate) and returns a `Result`. Meant to run in a separate thread.

## FlowGraph (`flow_graph.rs`)

Holds the simplified and compiled `Blueprint`. Cannot be created or inspected outside `src/simulation`, but can be
collected and passed to other functions by the rest of the app.

- `Machine`: Something that produces or consumes items. Every machine has an input and an output side. A side it
  doesn't use (e.g. the input of a `Miner`) is filled with a no-op by `synthesize`, so the simulation can treat all
  machines the same. Also has buffers: the input buffer of each ingredient holds up to 2× its recipe amount.
    - `Miner`, `Assembler` and `DeliveryPoint` are all simplified to this type.
- `Belt`: Compiled representation of `Belt` Buildings that are connected to each other.

## FlowState (`flow_state.rs`)

The state of the simulation at the end of each tick. Internal simulation datatype.

- `MachineState`: Holds the current progress + buffer states.
- `BeltState`: Holds the entire explicit state of a FlowGraph `Belt`.
    - A single (uncompiled) Belt Building has 4 positions.
    - This state has a single Box with all positions of a compiled (see FlowGraph) `Belt` explicitly (i.e. via
      Option<Item>)