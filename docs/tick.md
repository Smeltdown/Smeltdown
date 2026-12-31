# Tick

## Overview

```text
 FlowGraph (read-only) ──┬─────────────────────────────┐
                         ▼                             ▼
 FlowState ──▶ tick_lanes (all lanes) ──▶ tick_machine (each machine) ──▶ FlowState
 (tick n)      items move 1 slot          pick up → start → produce       (tick n + 1)
                                          → output                            │
                                                                              ▼
                                                                    delivered: Vec<Item>
```

`tick(graph, state, delivered)` advances the simulation by exactly one step. It reads the static `FlowGraph` and changes
the `FlowState` in place (see `simulation.md`).

## API (`src/simulation/ticks/mod.rs`)

- `tick(graph: &FlowGraph, state: &mut FlowState, delivered: &mut Vec<Item>)`: first ticks all lanes in
  `FlowGraph::lane_order`, then all machines in `Vec` index order. Items picked up by delivery points are pushed to
  `delivered`. `delivered` is kept outside of `FlowState` so it does not affect the state hash used for loop detection.
- Both orders are deterministic, they only depend on the blueprint, and they are part of the contract: changing either
  one shifts the timing of the factory.

### Why are lanes ticked before machines?

It only decides what the state looks like at the end of a tick, not the throughput:

- **Lanes first:** an item that a machine outputs onto `lane_slot` 0 stays there until the next tick. Items on a lane
  move one `slot` per `tick`, which gives a clean UI.
- **Machines first:** the machine outputs the item onto `lane_slot` 0 and the lane moves it to `lane_slot` 1 in the
  same `tick`, so the item seems to skip `lane_slot` 0.

Which one is used barely matters for the game rules (see `Smeltdown game concept.md`: Level generator -> reference
solution, Run evaluation, Scoring), because the reference solution is measured with the same simulation.

## tick_lanes (`lane_ticks.rs`)

Ticks the `lanes` in the given `order` (see "Lane order"). Every `lane` moves its `items` forward (`move_items`) and
hands over the `item` in its last `slot` to the `lane` it feeds into (`Lane::feeds_into`, see `simulation.md`). The
`feeds_into` of the `lane` decides what happens:

- **Closed loop** (it feeds its own slot 0): the `item` in the last `slot` is taken out, the rest of the `lane` moves
  and the `item` is put into slot 0. Every `item` moves one `slot`, so slot 0 is always free after the move.
- **Hand-over** (it feeds any other slot): if the target `slot` is free, the `item` in the last `slot` is put there.
  Then the `lane` moves, so the `item` behind can follow into the freed last `slot` in the same `tick`. If the target
  `slot` is taken, the `item` waits in the last `slot`.
- **None** (the `lane` ends): the `lane` just moves.

A hand-over skips `slots`: the `item` jumps from the last `slot` of a belt tile to slot 2 of the target tile
(side-load) or to the start of the loop. These jumps are the only moves of more than one `slot` per `tick`.

### move_items

Moves all `items` in a `lane` forward by one `slot` if the `slot` ahead is free.

- The `items` move in the direction of the next higher index.
- The pairs `(i, i + 1)` are visited from the highest index to the lowest (see the `for` loop in `move_items`). This
  way an `item` frees its `slot` for the `item` behind it in the same `tick`, and no `item` travels more than one `slot`
  per `tick`.
- E.g. for a `lane` with 10 slots the range is `0..9`, so `i` is `8, 7, 6, ..., 0` and `swap` is called on the slots
  `(8, 9), (7, 8), (6, 7), ..., (0, 1)`.
- `slots.len().saturating_sub(1)` avoids a `usize` underflow for a `lane` without slots. `tick_lanes` skips such a
  `lane` (`checked_sub(1)`).

## Lane order (`downstream_first`, `convert_belts.rs`)

`tick_lanes` ticks the lanes in `FlowGraph::lane_order`, which `synthesize` computes once. Lanes are ticked
**target first**: a `lane` that receives items from another `lane` moves before the `lane` that feeds into it. If
every `lane` moved first and the hand-over came afterwards, the `items` behind the handed-over `item` would stay in
place in that `tick`, although they could have moved.

The example below compares both orders. It shows one main `lane` with four slots and one side `lane`. The side `lane`
is drawn downwards: `Z` is at its end and is handed over first. The hand-over always lands in slot 2 of the main
`lane` (counted from 0).

```text
Order 1: every lane moves, then the hand-over (not used)

before the tick:           after moving every lane:   after the hand-over (= next tick):
Main: [ A ][   ][ B ][   ] Main: [   ][ A ][   ][ B ] Main: [   ][ A ][ Z ][ B ]
Side:           [ Z ]      Side:           [ Z ]      Side:           [   ]
                [ Y ]                      [ Y ]                      [ Y ]
                [ X ]                      [ X ]                      [ X ]

Order 2: main lane moves, hand-over, then the side lane moves (used)

before the tick:           1. main lane moves:        2. hand-over:              3. side lane moves (= next tick):
Main: [ A ][   ][ B ][   ] Main: [   ][ A ][   ][ B ] Main: [   ][ A ][ Z ][ B ] Main: [   ][ A ][ Z ][ B ]
Side:           [ Z ]      Side:           [ Z ]      Side:           [   ]      Side:           [ Y ]
                [ Y ]                      [ Y ]                      [ Y ]                      [ X ]
                [ X ]                      [ X ]                      [ X ]                      [   ]
```

We want order 2. In order 1 only `Z` moves, while `Y` and `X` stay where they are, even though they could have moved.

- **Self-feeding lanes:** a `lane` that feeds itself (closed loop, P-shape) counts as ready.
- **Cycles between chains:** if chains feed each other, no `lane` is ready any more. Then one `lane` inside the cycle is
  ticked first. Following the targets `lanes.len()` times from any remaining `lane` ends up inside a cycle, so the start
  is always found. The hand-over of that `lane` goes into a `lane` that has not moved yet in this `tick`. The chains
  that only feed into the cycle follow in the next pass.

## tick_machine (`machine_ticks.rs`)

Executes 4 steps for each machine, in this order:

1. `pick_from_lane`: tries each input source in order and takes one `item` from the `lane` slot the machine reads from
   into a fitting input buffer. Does nothing if the machine has no input, the `slot` is empty, no input accepts the
   `item`, or the buffer is full. A delivery point also pushes the `item` to `delivered`.
2. `start_production`: starts a new production cycle if the machine is idle (`remaining_production_ticks == 0`), all
   ingredients are in the input buffers and the output buffer has room for the result. Consumes the ingredients.
   A Miner always passes the `has_all_ingredients` check because it has no input.
3. `produce`: counts `remaining_production_ticks` down by one. When it reaches 0 the craft is finished and the result is
   added to the output buffer. A delivery point has no output, so nothing is added.
4. `output_to_lane`: moves one `item` from the output buffer onto the `lane` slot the machine outputs to, if that
   `slot` is free and the output buffer has an item. Does nothing if the machine has no output.

`remaining_production_ticks` counts down, so `0` means idle and no extra variable for an idle state is needed.
