# Plan and status

The milestones are in `design.md`. This is where the work stands.

## Status, 2026-12-10

**Started from the engine's template, with the design written. Nothing of the game is built, and nothing has been played.** The world clears the canvas.

- The project was made by the engine's `new-game`, at the engine commit in `Cargo.toml`.
- `docs/design.md` is the owner's chat of July 2026 brought onto the engine. Its last section lists what changed from the chat and why.
- `cargo test` passes, and clippy passes on the game's own package. `cargo lint` over the tools, `cargo sim` and `cargo play` were not run where this commit was made: that machine had no sound library to build the window with. Run them once on the owner's machine before M1 is begun.

## Settled by the owner, 2026-12-10

The four questions that shape M1, each as proposed, and written into `design.md` under "Settled": the name stays Backwater for now; the hunter starts with the rifle, the shotgun and the knife; the canvas is 640×360 at 4 pixels a yard; the controls are the design's, with the sneak on Shift and the sprint on `a` held.

## Next: M1

The combat slice: one clearing, the shotgun and the knife, a deer and a hog. Its first step is the canvas: `CANVAS_SIZE` of 640×360 in `src/lib.rs`, and the line on the canvas in `AGENTS.md` changed to match.

## M1's shape, proposed

A module a system, each with its table in `tuning.toml` and its test file, as the engine's guide has a game grow:

| Module | Holds |
|---|---|
| `hunter.rs` | Moving, sneaking, sprinting, the roll, stamina, health |
| `noise.rs` | The list of a step's noises, how loud one is at a place, the rings drawn |
| `animals.rs` | The species' rows, the one state machine, the rings |
| `deer.rs`, `hog.rs` | Only what is each one's own: the herd in flight, the charge |
| `weapons.rs` | The shotgun and the knife |
| `camera.rs` | Following the hunter, room ahead the way the hunter faces |
| `hud.rs` | Health, stamina, shells, the reputation counted |
| `scenarios.rs` | Starts for the tests and for tuning: a deer alone, a hog alone, the clearing |

`src/lib.rs` needs `CANVAS_SIZE` set, and `POINTER` and `KEYS`, for the mouse, Shift, the digits and the wheel.
