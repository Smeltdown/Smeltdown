# Simulation API

## Overview

```text
 app (UI thread)                                      simulation thread
 ───────────────                                      ─────────────────
 simulate(level, &blueprint) ──────── spawns ───────▶ simulation_thread
 SimulationHandle
   set_speed(speed) ─────────── shared `speed` ─────▶ read every loop
   drop             ─────────── `stop_requested` ───▶ checked every loop
   new_events()    ◀─────────── channel ────────────── FlowView after every tick, then the result
```

The simulation runs in its own thread, paced to real time. The app never sees the `FlowGraph` or the `FlowState`. It
only gets `FlowView`s (see `FlowView` in `simulation.md`) and the result, and it can only change the speed or end the
run.

## API (`src/simulation/mod.rs`, `src/simulation/simulation_api.rs`)

- `simulate(level: Level, blueprint: &Blueprint) -> SimulationHandle`: synthesizes the `Blueprint`, queues the starting
  state and starts the thread at `Speed::Realtime`. It returns immediately.
- `SimulationHandle::new_events() -> Vec<SimulationEvent>`: every event since the last call, oldest first. Empty if
  there is nothing new. Meant to be called once per frame.
- `SimulationHandle::set_speed(speed: Speed)`: changes the speed of the running simulation. It takes effect in the
  next loop of the thread.
- Dropping the `SimulationHandle` sets `stop_requested`, which ends the thread without a result. The thread notices it
  at the start of its next loop.

### SimulationEvent

- `FlowView { tick_counter, delivered_amount, flow_view }`: the state after `tick_counter` ticks (`0` is the starting
  state). `delivered_amount` is the total of items delivered up to then, regardless of their type.
- `SimulationResult(SimulationResult)`: the run is over. Always the last event. `SimulationResult.result` is `true` if
  the target was reached and `false` if `MAX_TICKS` was reached first.

Order of the events:

1. The starting state (`tick_counter` 0) is queued before `simulate` returns, so the app always has something to draw.
2. One `FlowView` after every tick, in every speed except `Unlimited`.
3. The final state, always. After `Unlimited` this is the only state the app gets. In the other speeds the app gets the
   same tick twice.
4. The `SimulationResult`.

### Speed

| `Speed`     | Ticks per real-time tick | Sends `FlowView`s |
|-------------|--------------------------|-------------------|
| `Paused`    | 0                        | no (no ticks run) |
| `Half`      | 0.5                      | yes               |
| `Realtime`  | 1 (the default)          | yes               |
| `Double`    | 2                        | yes               |
| `Quadruple` | 4                        | yes               |
| `Unlimited` | not paced                | no                |

`Unlimited` ("fast-forward") is meant to be final: the app is expected to not switch back, so the simulation doesn't
enforce it.

## The simulation thread (`simulation_thread`)

The thread repeats this loop until the run is over or `stop_requested` is set:

1. Read the current speed.
2. Measure the real time since the last loop (`elapsed_seconds`).
3. Convert it into ticks: `owed_ticks += elapsed_seconds × TICKS_PER_SECOND × multiplier`. Only whole ticks can be
   simulated, so the fraction stays in `owed_ticks` for the next loop and no time is lost.
4. Simulate the whole ticks with `simulate_tick_batch` (`ticks/mod.rs`, built on `tick`, see `tick.md`). It sends a
   `FlowView` after each tick and returns a result as soon as the run is over.
5. Sleep until the next tick is due.

### Determinism

The clock only decides how many ticks run in a loop. `tick` never sees time, so the state after tick `n` is the same in
every speed. Only `Unlimited` and the frequency of the events differ.
