# Backwater

A top-down swamp hunting game on Clanker Engine, a 2D engine in Rust made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. The hunter starts with a scoped rifle and works down to a knife, and every animal acts on distance, noise and scent alone. `docs/design.md` is the design and its milestones, M1 to M8: build them in order, M1, the combat slice, first. The owner settled its name, starting weapons, canvas and controls on 2026-12-10, and its other open questions wait until their milestones are near. `docs/plan.md` is where the work stands: read it before any code. M1 to M8 are built and tested headless; M7's coyote was cut.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine` and `serde`.

## The project

- The canvas is 640×360 (`CANVAS_SIZE`), 4 pixels a yard. The window scales it ×2, and screenshots ×1 unless `--scale` says otherwise. The game reads the mouse (`POINTER`) and Shift, the digits and the wheel (`KEYS`).
- The origin is top-left, +x is right, +y is down. Units are pixels and seconds.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- `src/lib.rs` is the game, a `World` that implements the engine's `Game`, whose `NAME` is `backwater` and `TITLE` `Backwater`, and calls a module a system in a fixed order. The design and `tuning.toml` speak yards and seconds; `yd()` and `steps()` turn them into pixels and steps. `tuning.toml` has a table a system and a row a species (`[species.hog]`), and `start` names the scenario the game begins in.
- The modules: `hunter.rs` (moving, sneaking, sprinting, the roll, stamina, health), `noise.rs` (a step's noises, how loud one is at a place, the rings drawn), `animals.rs` (the species' rows, the one state machine, senses, harm and reputation, the rings), `deer.rs`, `hog.rs` and `gator.rs` (only what is each one's own: grazing and flight, the square-up and the charge, the ambush and the death roll; the rabbit thinks as the deer does, by its own row, and the cottonmouth and the turtle as the gator does), `wind.rs` (the hunt's wind, its shifts, the drift and the grass toss), `scent.rs` (the plume, a nose's awareness, mud's cut), `terrain.rs` (the kinds of ground and what each does to noise and speed, and the light on the water), `canopy.rs` (the woods' edge the hunter walks under, slowly, the trees' crowns and the see-through ring over him), `cover.rs` (animals hidden in the woods and the brush, and the rustle and the bird that give them away), `weapons.rs` (the weapons, the loadout of two, the shotgun and the knife), `rifle.rs` (the rifle's shot, bolt and scope), `revolver.rs` (six rounds loaded one at a time), `spear.rs` (the spear thrown, stuck, fallen and pulled out), `tools.rs` (the trap, the bait and the call), `regions.rs` (the Shallows, Cypress Bayou and Blackwater, who is out in each and who is enraged), `trophies.rs` (the days, notables by their landmarks, the named three, the trail camera and the bar's wall; the named three's twists are in `hog.rs` and `gator.rs`), `hunt.rs` (the phases, the boat launch, taking a body, the haul, the bank and death's loss), `tags.rs` (tags, poaching and the Warden at the return), `journal.rs` (granddaddy's almanac, written from what is seen on the screen, and the open journal), `daytime.rs` (the four parts of the day, the clock, who is out when, the variant over a species' row, night's lights and eyeshine, and the glow of dawn and dusk), `prep.rs` (the prep screen, with the tags for sale, the chart of the region, the region, the part of the day and the launch), `camera.rs`, `hud.rs` (with the home screen), and `scenarios.rs` (`hunt`, `clearing`, `deer`, `hog`, `gator`, `pond`, `rabbit`, `scent` and `empty`, and the animals that walk into the clearing). `start = "prep"` begins the game at the prep screen; any scenario's name begins there instead, as M1 and M2 did.
- The save (A115) is the bank, `hunt::Bank`: reputation, cash, kills, hunts, deaths, the last loadout, tags, the journal, the last part of the day, launch and region, and the day, the notables, the named that have fallen, the trail cameras and the wall. The game saves at the return and at a death, and `load` starts with it where `start` says, the prep screen in the game. It has three slots (the engine's A147, `SLOTS`): the shipped player opens on the engine's title screen, and a slot's line is `summary`, the hunts and the cash.
- `assets/` holds `palette.txt`, the sprites (`figures.sprites`: the hunter, the animals, the big buck and boar, and the bird put up out of cover; `clearing.sprites`: grass, reeds, brush, tree crowns, drawn by `canopy.rs`, and the boardwalk's planks), `clearing.map` (the Shallows), `bayou.map` and `blackwater.map`, the three regions' maps, with their boat launches; `clearing.map` declares every ground kind and spawn, and `sounds.toml`.
- The buttons are `left`, `right`, `up`, `down`, `a`, `b` and `start`. In the window: arrows or WASD, Space or Z for `a`, X for `b`, Enter for `start`. Game code reads `Input`, never keys.
- The mouse is read only by a game that sets `Game::POINTER`: then `Input` has the left, right and middle buttons and the pointer in canvas pixels, and scripts write it as `mouse_left@120,40`. The guide has the rest.
- `tests/` has a file a system (`hunter.rs`, `noise.rs`, `terrain.rs`, `canopy.rs` for walking under the trees, `cover.rs` for animals hidden in cover, `deer.rs`, `hog.rs`, `gator.rs`, `weapons.rs`, `rifle.rs`, `hunt.rs` for the prep, the haul, the return, death and the save, `wind.rs`, `scent.rs`, `rabbit.rs`, `tags.rs` for tags and the Warden, `journal.rs`, `daytime.rs` for the time of day, prep's picks and the launches, and `deep.rs` for M7: the regions, enraged animals, the cottonmouth and the turtle, the revolver, the spear and the tools, and `trophies.rs` for M8: notables, the named three, the trail camera and the wall) and `world.rs` for the game as a whole: the assets, the scenarios, the camera, determinism, restore and a fuzz of the per-step rules. `tests/common/mod.rs` has what they share. `dependencies.rs` checks the dependencies.
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for Windows, Linux and the browser from it.
- `NOTES.md` is what changed for the players, which each release carries and the launcher and the games page show: a draft under `# Next`, then each release's notes, newest first. The guide's "Release notes" has its shape.

## Working rules

- Change only this folder. The engine is read-only.
- Check the engine's API against its guide and source, not memory.
- Write tests with the code. A feature without a headless test is not finished.
- Keep tool output short by default, because it lands in an agent's context. Write full dumps to files.
- `cargo test` and `cargo lint` both pass when the work is done.
- A change a player would notice adds its line under `# Next` in `NOTES.md`, in the player's words, in the commit that makes it. Before a release is tagged, `cargo ship notes TAG` makes the draft that tag's notes: commit it, then tag.

## Environment

- Windows 11. The default shell is PowerShell.
- The folder is a git repository on branch `main`.

## Commands

- `cargo test`: every test of the game.
- `cargo lint`: clippy on the game and its tools with warnings as errors. It enforces the bans that keep game code deterministic.
- `cargo sim run --input "right:40 right+a:20"`: run a script headless. It prints the frames and the hash, and writes the state, the events and the replay in `out/sim`. `--get PATH` prints one field of the end state, `--events all` the events.
- `cargo sim run --input "right:40" --shot end`: the same with a ×2 PNG of the end frame in `out/sim`. `--sheet every:10` puts up to 16 frames on one sheet, and `--pick X,Y` names every draw command that wrote that pixel.
- `cargo play`: the window, to play. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- `cargo sim assets` draws every sprite and map on one sheet, `cargo sim sound NAME` writes a sound as a WAV and a picture, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
- `python ../clanker-engine/scripts/sound_pick.py "a big dog barking once" --animal dog`: an animal's sound, cut from the engine's library of recordings that are free to use and ordered by the ear; `open` gives the owner a page to click each clip and pick one; `take CLIP ASSET` puts one in the game with its credit in `CREDITS.txt`, which `cargo ship` ships. An animal is a recording, never layers or sfxr. The guide's "Sound" has the rest.
