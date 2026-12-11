# Plan and status

The milestones are in `design.md`. This is where the work stands.

## Status, 2026-12-11

**M1, the combat slice, is built and tested headless, and has not been played.** Whether stalking the deer and dancing with the hog is fun for ten minutes is the owner's to say in `cargo play`.

- Built: the clearing with a pond's edge; the hunter's walk, sneak, sprint and roll, one stamina pool and four health; noise as rings; the deer and the hog on the one state machine; the shotgun and the knife; reputation by the loudest weapon of an encounter, ×1.25 when the hunter took no harm; the camera, the HUD, death and starting again with the reputation kept; animals walking in through the woods for those killed or gone.
- M1's checks are tests: a walk at a deer alerts it at `aware` and puts it to flight at `react`, both on screen (`tests/deer.rs`); a sneak from behind while its head is down reaches it, and the knife kills it clean; a shot sends every deer away for good and brings the hog at a run; a roll across a charge takes no harm, and the knife does `recover_bonus` times more while the hog is open (`tests/hog.rs`); a bot with only the knife, seeing with a quarter-second's delay, kills the hog in 15.5 s; no charge comes without its 0.5 s warning, checked every step of every test and of a fuzz (`tests/world.rs`).
- Choices made where the design is silent, each a number in `tuning.toml`: a deer grazing with its head down has rings of 0, so a sneak reaches it, and its head comes up every 3 to 7 s; noise heard is faint from 2, clear from 8 and loud from 40; the roll is 0.5 s at 14 yards a second, safe for its first 0.3 s; the hog is open 1.0 s after a charge and stunned 2.5 s after one into the woods or the pond; the knife's thrust does 0.8 and the slash 0.5, both ×1.75 on an open hog, sized so the bot's kill lands at the bottom of the 15 to 45 s; animals walk through the woods and never into the pond. The animals make no sound yet; the shotgun, knife, reload, roll and hurt sounds are made by the engine's synth.
- `cargo test` passes, and clippy passes on the game's own package. `cargo lint` over the tools and `cargo play` were not run where M1 was built, for want of the sound library the window needs; the headless simulator was built apart from the window to take screenshots. Run `cargo lint` and `cargo play` once on the owner's machine.

## Settled by the owner, 2026-12-10

The four questions that shape M1, each as proposed, and written into `design.md` under "Settled": the name stays Backwater for now; the hunter starts with the rifle, the shotgun and the knife; the canvas is 640×360 at 4 pixels a yard; the controls are the design's, with the sneak on Shift and the sprint on `a` held.

## Next: the owner plays M1

Ten minutes in the clearing, with `show_rings = true` in `tuning.toml` to see the rings while tuning. What it answers: whether the roll's window on `a` can be felt in a fight, whether the hog fight is a dance or a grind, and whether the stalk reads. Then M2 as `design.md` has it.

## M1's shape, as built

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
