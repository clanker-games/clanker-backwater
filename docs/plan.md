# Plan and status

The milestones are in `design.md`. This is where the work stands.

## Status, 2026-12-10

**Started from the engine's template, with the design written. Nothing of the game is built, and nothing has been played.** The world clears the canvas.

- The project was made by the engine's `new-game`, at the engine commit in `Cargo.toml`.
- `docs/design.md` is the owner's chat of July 2026 brought onto the engine. Its last section lists what changed from the chat and why.
- `cargo test` passes, and clippy passes on the game's own package. `cargo lint` over the tools, `cargo sim` and `cargo play` were not run where this commit was made: that machine had no sound library to build the window with. Run them once on the owner's machine before M1 is begun.

## Next: the owner's rulings, then M1

The first four open questions in `design.md` change what M1 is, so they come first:

1. The name.
2. Which weapons the hunter has at the start.
3. The canvas: 320×180 at 2 pixels a yard, or 640×360 at 4.
4. The controls, and the rifle's scope.

Then M1, the combat slice: one clearing, the shotgun and the knife, a deer and a hog.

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

`src/lib.rs` needs `POINTER` and `KEYS` set, for the mouse, Shift, Ctrl and the digits.
