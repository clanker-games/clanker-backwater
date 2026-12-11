# Plan and status

The milestones are in `design.md`. This is where the work stands.

## Status, 2026-12-11

**M3, the hunt, is built and tested headless on top of M1 and M2, and none of the three has been played yet.** The game now begins at the prep screen (`start = "prep"`); the scenarios are still there for tuning and the tests.

### M3

- Built: a prep screen where two of the three weapons are picked for the hunt (keys 1, 2, 3 or a click on a card; Enter launches once two are picked), with the bank of reputation, cash and hunts on it. The hunt starts at a boat launch, a jon boat tied at the end of a new creek on the clearing's west edge. A kill leaves a body; `b` beside it takes it into the haul (instant, a quiet noise). `b` beside the boat heads home with the haul: its reputation and cash go into the bank, the kills are counted, and a home screen shows the ledger before Enter goes back to prep. Death loses the haul and only the haul; Enter goes back to prep with the bank as it was. The rifle: one shot, then the bolt for 1.5 s; a bullet carries 120 yards, stops at the first animal and at the woods, and is heard across the clearing. Holding the right button with the rifle in hand raises the scope, which slides the view toward the pointer, no more than 60 yards. On `1` and `2` are the two weapons picked, loudest first; the wheel swaps them.
- M3's checks are tests (`tests/hunt.rs`, `tests/rifle.rs`): prep picks two and launches with them loudest first, and `1`/`2` swap only between those two; one pick will not launch; a held Enter does not skip a screen; a kill is a body until `b` takes it, and `b` takes a body rather than reloading; `b` at the boat banks, counts, saves and goes home, then prep; `b` away from both does nothing; death loses the haul and nothing else; a save brings the bank back at prep, and a save with one weapon twice does not load; a whole hunt from prep to a kill, the take and home; the prep and home screens draw; an arrow points home when the boat is off screen. The rifle: one shot kills a deer 100 yards off that the scope brings on screen; the bolt holds the next shot for its time; a hog side on takes two; the woods stop a bullet and a deer behind them is not hit; a shot sends every deer away for good; a kill the rifle touched counts as a rifle kill; the scope slides the view only with the rifle, no farther than its reach. A second fuzz starts on the hunt with the rifle in hand. Every step of every test also loads and resaves any save the step made.
- Choices made on the open questions, each easy to change: **two currencies**, reputation and cash, both banked only at the boat (cash buys nothing until the tags of M5; each species has a `cash` row: deer 30, hog 50, gator 150). **The roguelike is the design's and no more**: a hunt is a run, the haul is what is at stake, and the bank, the kills and the hunts are kept for good; nothing is generated, and the map is the one clearing.
- Choices made where the design is silent, each a number in `tuning.toml`: the rifle does 5 (a deer one shot, a hog two side on and three head on, the gator three side on), reach 120 yards, heard at 120, the bolt 1.5 s, reputation ×1.0; no ammunition count. Taking a body needs the hunter within 2.5 yards of it and makes a noise of 3; the boat answers within 4 yards. A body lies 120 s, up from 20, so there is time to come back for it. Prep's first loadout is the rifle and the shotgun. The game saves at the return and at a death. A death in a scenario still restarts that scenario.
- Sounds: the rifle shot and the bolt (`[rifle]`, `[bolt]` in `sounds.toml`) are the engine's synth and have not been heard.
- On screen, headless: the prep cards, the boat at the creek's end, the scoped view and the home ledger were looked at as screenshots from the simulator.

### M2

- Built: eight kinds of ground in the clearing's map, each setting how loud a step or a roll is on it and how fast the hunter goes over it (`[terrain]` in `tuning.toml`): grass, the woods, deep water (no one walks in it), shallows, mud, the deer trail, brush and a boardwalk out over the pond. A step, a roll or a run in water, deep or shallow, is a splash, its own kind of noise and ring. The gator lies in the pond with its eyes above the water, hears splashes keenly and little else, holds still at a shot, stalks a hunter who comes near, gapes for 0.6 s, then lunges; a bite holds the hunter in its death roll, which a roll breaks, and if the hunter does not roll, it ends after 1 s in a second bite. After its lunge it lies open for 2 s, its flank taking double.
- The chain the design asks for is a test with no code naming it (`tests/gator.rs`): in the `pond` scenario a shot puts two deer to flight, the gator holds still at the shot, and 1.5 s later the deer splash into the shallows and the splash alerts it. With no deer, the shot alone leaves it under the water.
- M2's other checks are tests: each kind of ground in the map, its noise and speed, a roll in the shallows a splash and louder than on grass (`tests/terrain.rs`); the gator lies about its home, gapes for its telegraph before every lunge, holds a bitten hunter who cannot move, a roll breaks free with no second bite, its flank and snout after a lunge, and it comes no farther up the bank than its reach; a fuzz of random input in the `gator` and `pond` scenarios. Every step of every test checks that a gator is never in the woods or more than `land_reach` from water.
- Choices made where the design is silent, each a number in `tuning.toml`: on mud a step is half as loud and the hunter goes at 0.6; in the shallows 1.5 as loud and 0.85; brush 1.6 as loud; the trail 0.8; the boardwalk 1.4 as loud and 1.1 as fast; woods and grass as M1. A roll in the shallows is 37.5 against the design's 35. The deer hear a splash near water at 1.8 and the hog at 1.3, the gator at 2.0 and all else at 0.6. Gator rings 15, 10 and 4 yards, 15 hp, 80 reputation, lunge at 20 yards a second, up the bank no more than 4 yards. A splash is loud enough (45) to count as loud, so the gator tells a shot from a splash by its kind, not its loudness. The gator does not walk back in when killed, and it attacks only the hunter.
- Changed from M1, for players: every animal running (a deer fleeing, a hog charging or running to a noise, a gator lunging) now makes the trampling noise a fleeing deer made in M1, louder or quieter by the ground; animals walking make none. The ground slows the deer and the hog too, and mud slows a hog's charge. While held by the gator the hunter cannot use a weapon.
- New scenarios for tuning: `gator` (the hunter at the end of the boardwalk) and `pond` (two deer between the hunter and the pond), set with `start` in `tuning.toml`.
- The splash sound (`[splash]` in `sounds.toml`) is made by the engine's synth and was measured headless but has not been heard. The gator makes no sound of its own yet; a recording from the engine's library is for later.
- On screen, headless: the map draws its new ground, and the submerged gator shows as a dark ridge and two yellow eyes, which may be too hard to see at the window's scale.

### M1

- Built: the clearing with a pond's edge; the hunter's walk, sneak, sprint and roll, one stamina pool and four health; noise as rings; the deer and the hog on the one state machine; the shotgun and the knife; reputation by the loudest weapon of an encounter, ×1.25 when the hunter took no harm; the camera, the HUD, death and starting again with the reputation kept; animals walking in through the woods for those killed or gone.
- M1's checks are tests: a walk at a deer alerts it at `aware` and puts it to flight at `react`, both on screen (`tests/deer.rs`); a sneak from behind while its head is down reaches it, and the knife kills it clean; a shot sends every deer away for good and brings the hog at a run; a roll across a charge takes no harm, and the knife does `recover_bonus` times more while the hog is open (`tests/hog.rs`); a bot with only the knife, seeing with a quarter-second's delay, kills the hog in 15.5 s; no charge comes without its 0.5 s warning, checked every step of every test and of a fuzz (`tests/world.rs`).
- Choices made where the design is silent, each a number in `tuning.toml`: a deer grazing with its head down has rings of 0, so a sneak reaches it, and its head comes up every 3 to 7 s; noise heard is faint from 2, clear from 8 and loud from 40; the roll is 0.5 s at 14 yards a second, safe for its first 0.3 s; the hog is open 1.0 s after a charge and stunned 2.5 s after one into the woods or the pond; the knife's thrust does 0.8 and the slash 0.5, both ×1.75 on an open hog, sized so the bot's kill lands at the bottom of the 15 to 45 s; animals walk through the woods and never into the pond. The animals make no sound yet; the shotgun, knife, reload, roll and hurt sounds are made by the engine's synth.

### Checks run

- `cargo test` passes, and clippy passes on the game's own package. `cargo lint` over the tools and `cargo play` were not run where M1, M2 and M3 were built, for want of the sound library the window needs; the headless simulator was built apart from the window to take screenshots and measure the splash. Run `cargo lint` and `cargo play` once on the owner's machine.

## Settled by the owner, 2026-12-10

The four questions that shape M1, each as proposed, and written into `design.md` under "Settled": the name stays Backwater for now; the hunter starts with the rifle, the shotgun and the knife; the canvas is 640×360 at 4 pixels a yard; the controls are the design's, with the sneak on Shift and the sprint on `a` held.

## Next: the owner plays M1 to M3

The game now opens on the prep screen, so one play covers all three. A first hunt: pick two, launch, stalk a deer, kill it, walk to the body and press `b`, then walk back to the boat and press `b` again. What it answers: whether the scope on the right button feels like a scope or just a shifted view, whether the rifle's bolt is long enough to matter, whether the walk back to the boat with a haul feels tense, and whether two currencies are worth keeping. Then the M1 and M2 questions: whether the roll's window on `a` can be felt, whether the hog fight is a dance or a grind, whether the stalk reads, and whether the gator under the water can be seen (`start = "pond"`, `show_rings = true` while tuning). Then M4 as `design.md` has it.

## The shape, as built

A module a system, each with its table in `tuning.toml` and its test file, as the engine's guide has a game grow:

| Module | Holds |
|---|---|
| `hunter.rs` | Moving, sneaking, sprinting, the roll, stamina, health |
| `noise.rs` | The list of a step's noises, how loud one is at a place, the rings drawn |
| `animals.rs` | The species' rows, the one state machine, the rings |
| `deer.rs`, `hog.rs`, `gator.rs` | Only what is each one's own: the herd in flight, the charge, the ambush and the death roll |
| `terrain.rs` | The kinds of ground, what each does to noise and speed, how near water a place is |
| `weapons.rs` | The weapons, the loadout of two, swapping, the shotgun and the knife |
| `rifle.rs` | The rifle's shot, its bolt and the scope |
| `hunt.rs` | The phases, the boat launch, taking a body, the haul, the bank, the return and death's loss |
| `prep.rs` | The prep screen: picking two weapons and launching |
| `camera.rs` | Following the hunter, room ahead the way the hunter faces |
| `hud.rs` | Health, stamina, shells or the bolt, the bank and the haul, the way home, the home screen |
| `scenarios.rs` | Starts for the tests and for tuning: a deer alone, a hog alone, the gator from the boardwalk, the pond chain, the clearing, the hunt from the boat |

`src/lib.rs` needs `CANVAS_SIZE` set, and `POINTER` and `KEYS`, for the mouse, Shift, the digits and the wheel.
