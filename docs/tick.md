# Tick

## Overview

```text
 FlowGraph (read-only) ─────────────────────┐
                                            ▼
 FlowState ──▶ tick_lane (each lane) ──▶ tick_machine (each machine) ──▶ FlowState
 (tick n)      items move 1 slot         pick up → start → produce      (tick n + 1)
                                         → output                           │
                                                                            ▼
                                                              delivered: Vec<Item>
```

`tick(graph, state, delivered)` advances the simulation by exactly one step. It reads the static `FlowGraph` and changes
the `FlowState` in place (see `simulation.md`).

## API (`src/simulation/ticks/mod.rs`)

- `tick(graph: &FlowGraph, state: &mut FlowState, delivered: &mut Vec<Item>)`: first ticks all lanes, then all
  machines in `Vec` index order. Items picked up by delivery points are pushed to `delivered`. `delivered` is kept
  outside of `FlowState` so it does not affect the state hash used for loop detection.
- The order is deterministic and part of the contract: changing it shifts the timing of the machines.

### Why are lanes ticked before machines?

It only decides what the state looks like at the end of a tick, not the throughput:

- **Lanes first:** an item that a machine outputs onto `lane_slot` 0 stays there until the next tick. Items move
  exactly one `slot` per `tick`, which gives a clean UI.
- **Machines first:** the machine outputs the item onto `lane_slot` 0 and the lane moves it to `lane_slot` 1 in the
  same `tick`, so the item seems to skip `lane_slot` 0.

Which one is used barely matters for the game rules (see `Smeltdown game concept.md`: Level generator -> reference
solution, Run evaluation, Scoring), because the reference solution is measured with the same simulation.

## tick_lane (`lane_ticks.rs`)

Moves all `items` in a `lane` forward by one `slot` if the `slot` ahead is free.

- The `items` move in the direction of the next higher index.
- The pairs `(i, i + 1)` are visited from the highest index to the lowest (see the `for` loop in `tick_lane`). This way
  an `item` frees its `slot` for the `item` behind it in the same `tick`, and no `item` travels more than one `slot`
  per `tick`.
- E.g. for a `lane` with 10 slots the range is `0..9`, so `i` is `8, 7, 6, ..., 0` and `swap` is called on the slots
  `(8, 9), (7, 8), (6, 7), ..., (0, 1)`.
- `slots_length.saturating_sub(1)` avoids a `usize` underflow for a `lane` without slots.
- Only works for single lanes (v0.0.1), so there is no merging of lanes.

## tick_machine (`machine_ticks.rs`)

Executes 4 steps for each machine, in this order:

1. `pick_from_lane`: takes one `item` from the `lane` slot the machine reads from into a fitting input buffer. Does
   nothing if the machine has no input, the `slot` is empty, no input accepts the `item`, or the buffer is full.
   A delivery point also pushes the `item` to `delivered`.
2. `start_production`: starts a new production cycle if the machine is idle (`remaining_production_ticks == 0`), all ingredients are in
   the input buffers and the output buffer has room for the result. Consumes the ingredients.
   A Miner always passes the `has_all_ingredients` check because it has no input.
3. `produce`: counts `remaining_production_ticks` down by one. When it reaches 0 the craft is finished and the result is
   added to the output buffer. A delivery point has no output, so nothing is added.
4. `output_to_lane`: moves one `item` from the output buffer onto the `lane` slot the machine outputs to, if that
   `slot` is free and the output buffer has an item. Does nothing if the machine has no output.

`remaining_production_ticks` counts down, so `0` means idle and no extra variable for an idle state is needed.
