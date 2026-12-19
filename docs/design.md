# Swamp Hunting Game: Design Direction

Title: Backwater, kept for now · Status: pre-prototype · Last updated: 2026-12-10

This design comes from the owner's chat of July 2026, "Swamp hunting roguelike with degrading gear": its five design docs and its browser demo. The owner called that chat a good starting point and not all correct, so this is a draft to rule on, not a settled design. What the owner has ruled on since is under "Settled". "What changed from the chat" at the end lists every place this document departs from it and why. All numbers are placeholders to be tuned in play.

## Pitch

A top-down 2D hunting game in a southern swamp. Fights are about dodging: a roll with a moment of safety, attacks that are shown before they land, few things on screen and each one meaning something. The animals are hogs, gators and cottonmouths, not bullets.

The twist is that the gear gets worse. The hunter starts with granddaddy's scoped rifle, and what the game holds out as a reward is the shotgun, then the knife. Nobody brags about the hog they shot from 300 yards. They brag about the one they took with a knife. The same hog is three fights:

| Weapon | The fight is about | What it feels like |
|---|---|---|
| Rifle | Positioning | Keep the distance and line up shots while it closes. The lesson, dressed as power. |
| Shotgun | Spacing | Bait the charge, roll through it, turn and fire. The roll starts to matter. |
| Knife | Timing | The hunter has to stand where the danger is to do any harm. Every pattern learned from far off is now threaded through. |

One set of animals gives three games' worth of fights. That is the production plan: depth from meeting the same animal a new way, not from more content.

## Pillars

1. **No gotchas.** An animal acts on three things a player can read: distance, noise and scent. Each has thresholds that can be learned by watching, and every change into a state that can hurt is shown by the animal first: a hog squares up and paws the ground before it charges. A mechanic that can only be learned by dying to it is wrong.
2. **The swamp senses everything.** Every act that matters makes noise, and the hunter trails scent downwind. Weapons are balanced by noise first and harm second: the rifle's cost is that every shot tells the whole swamp where the hunter is. The knife is the quiet choice, and the player should find that out alone.
3. **Knowledge is the progression.** Gear goes down. What goes up is what the player knows, kept in a field journal that fills as animals are watched. No stat upgrades, no damage upgrades, no gear that makes learned behavior not matter.
4. **Swagger, not punishment.** A harder loadout is always chosen and never forced. It earns more reputation. The rifle is never taken away and nothing is locked behind using one weapon.
5. **Small scope, layered.** Each milestone has to be fun by itself before the next is built. An animal is a row of numbers and one move of its own, never a codebase of its own.

## Core loop

1. **Prep.** Pick a region, read the wind, look at the trail cameras if the region has them, pick a time of day and a boat launch, pick two weapons, and buy tags and supplies with the cash from the last haul.
2. **Hunt.** Stalk, mind the noise and the wind, read the animals, fight or back off. An animal the hunter has no tag for is a hazard to get away from, not prey. One loud mistake sets off others.
3. **Return.** Back at the launch, sell the haul for cash and bank the reputation, times the loadout's multiplier. The journal fills. Regions, gear and tags open up. Dying loses the haul carried and nothing else.

A hunt is a run of a few minutes to a quarter of an hour. Wind, time of day and which animals are out change from hunt to hunt, so three hand-built maps play as many hunts.

## Systems

### The hunter

| Verb | Notes | Noise |
|---|---|---|
| Walk | The default. | 5 |
| Sneak | About half speed. | 2 |
| Sprint | Spends stamina. | 20 |
| Roll | About 0.5 s, safe from harm for the first 0.3 s, then 0.8 s before the next. Spends stamina. | 25 |
| Attack | By weapon. | by weapon |
| Interact | Take a kill, set a trap, pull out a spear, put down bait. | 3 |
| Read wind | Toss grass: shows the wind where the hunter stands. Free. | 0 |
| Mud up | On mud: scent at 0.3 for about 3 minutes. Washes off in water. | 3 |

- **The roll is loud.** The way out of trouble costs stealth. Stalking a deer with the knife, a roll blows the hunt. In a fight with a hog it costs nothing, since the hog already knows. Rolling in shallow water is louder still (35).
- **Noise** is a number of yards: how far off the sound is heard at full strength by an animal of ordinary hearing.
- **Stamina** is one pool for the sprint and the roll: about three rolls or four seconds of sprint from full, and it comes back while walking or standing.
- **Health:** three or four hits from big game. One slow drink from a flask a hunt, which a hit interrupts. No healing over time.

### Senses

Every animal decision comes from three channels and nothing else. An idea for an animal that cannot be said in these plus one move of its own is cut.

| Channel | How it arrives | The player's answer |
|---|---|---|
| Distance | At once, as rings round the animal | Positioning |
| Noise | In pulses | Restraint: walk, do not roll |
| Scent | Builds over tens of seconds | The wind, and the way in |

**Distance.** Each species has three rings round itself. Inside `aware` the animal goes on alert: head up, staring, still. Inside `react` it commits, to flee or to charge by its kind. Inside `attack` its own move is on. The rings are how an animal sees: inside `aware` it knows where the hunter is. No sight cones.

**Noise.** A noise is a place, a loudness and a kind (step, roll, shot, splash, squeal, stampede, howl, trap). Every noise goes on one list, and every animal in earshot answers it by its own row: strength heard is loudness, less with distance out to twice the loudness, times the terrain, times the animal's hearing. Animals make noise too: a fleeing herd is a moving stampede (30), a hog's squeal is 25, a coyote's howl 50. A splash counts for more to anything in or next to water. So a shot spooks deer, the deer crash through the shallows, and the splash wakes a gator nobody had seen. Nothing scripts that. Past its `aware` ring an animal knows only where the last noise was.

**Scent.** The hunter gives off scent, and the wind shapes it. With wind it is a narrow cone downwind, about 40 yards long at full wind: danger one way, safe the other three. In a dead calm it pools in a circle of about 12 yards with no safe side. An animal inside it builds awareness, faster the keener its nose and the nearer it is: at half it goes on alert with its nose up, at full it reacts. Out of the scent, the awareness drains. So a moment upwind of a deer can be got away with, and loitering there cannot. The scent is one test of a point against a cone or a circle, once an animal a step. It is never a simulation, has no history and leaves no trail. Animals that ambush do not smell at all, for clarity over biology.

**Wind** is set for a hunt: a direction and a strength. It holds, with at most two shifts a hunt, and a shift is announced: everything drifting on screen surges at once. Drift, leaning reeds and ripples show it roughly everywhere, and the grass toss shows it exactly.

### Animals

One state machine for all: unaware, alert, then flee, investigate or charge, then attack, recover, and think again.

- **Alert** is the grace state: the animal freezes and faces what it noticed. It is the cue to back off or commit.
- **Investigate:** go to the last noise, or up the scent, and give up after about 6 s with nothing new.
- **Flee:** run from it. A plant eater that reaches the map's edge is gone for the hunt.
- **Attack** is the species' own move, always shown first for at least its `telegraph`.
- **Recover** follows an attack and is when the animal is open. The knife's whole rhythm is here.

| Stimulus | Plant eater | Omnivore (hog, coyote) | Ambusher (gator, snake, turtle) |
|---|---|---|---|
| Faint noise, some scent | Alert | Alert | Nothing |
| Clear noise, full scent | Flee from it | Investigate toward it | Alert, turn to it |
| A shot, or as loud | Flee the map | Flee or charge, by `aggression` and how near | Hold, and take what comes near |

| Species | Kind | Hearing | Scent | Aware | React | Attack | Aggr. | HP | Its move | Shown for | Rep |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Swamp rabbit | Plant | 1.5 | 0.8 | 25 | 15 | none | 0 | 1 | Flees | | 5 |
| Whitetail deer | Plant | 1.4 | 1.8 | 35 | 25 | none | 0 | 3 | Flees; a herd in flight is a stampede | | 15 |
| Feral hog | Omni | 1.0 | 1.6 | 30 | 20 | 6 | 0.6 | 6 | Squares up, paws, charges in a straight line; stunned a moment if it hits something solid | 0.5 s | 40 |
| Cottonmouth | Ambush | 0.5 | 0 | 8 | 5 | 2.5 | 0.9 | 2 | Coils, gapes white, lunges; venom is slow harm over time | 0.4 s | 25 |
| Snapping turtle | Ambush | 0.4 | 0 | 6 | 3 | 1.5 | 0.8 | 8 | Snaps and holds unless rolled away from in time | 0.5 s | 20 |
| Coyote | Omni | 1.2 | 1.3 | 40 | 25 | 5 | 0.5 | 4 | A testing lunge; a pack circles and takes turns | 0.4 s | 30 |
| Alligator | Ambush | 0.6, splash 2.0 | 0 | 15 | 10 | 4 | 0.8 | 15 | A burst and a bite, then a death roll; a long recover that shows its flank | 0.6 s | 80 |

Distances in yards. The rabbit teaches noise, the deer teaches scent, and the hog uses all three, which makes it the first real fight. An omnivore that investigates scent walks up the wind toward the hunter. Each species has one weak spot, learned and written in the journal, never marked on screen: the gator's flank while it recovers, and the hog is armored head on.

A variant is a layer of changes over a species' row, and every variant is that one mechanism:

- **By time of day:** see Conditions.
- **Enraged**, deep in a region: `react` +50%, `aggression` +0.2, `recover` −30%, `telegraph` no less than 0.25 s, HP +30%. Scarred and muddy. Rep ×1.5. Tests the fight.
- **Notable**, a trophy rolled by the day: `aware` +40%, `react` +30%, scent +0.4, flees at the first alert, HP +20%. Oversized, with a rack or tusks to match. Rep ×2.5, cash ×3. Warier, not stronger: tests the stalk.
- **Named**, a boss: an enraged animal with one twist on its species' move. Ol' Tusker (hog, region 2) feints the start of a charge once. Old Deacon (gator, region 3) goes under and comes up elsewhere, and rolls toward the water. The Widow (cottonmouth, region 3) is a nest: she comes with two or three ordinary snakes.

### Weapons and tools

A loadout is two weapons, and supplies. No weapon ever does more harm than it did on the first day.

| Weapon | Range | Noise | Rep | The fight is about |
|---|---|---|---|---|
| Scoped rifle | 120 | 120 | ×1.0 | Positioning. Kills small game in one shot and big game in two or three. A slow bolt, about 1.5 s, so a miss matters. |
| Shotgun | 15 | 80 | ×2.5 | Spacing. Terrible up close and weak past its range. Two shells and a slow reload. |
| Revolver | 30 | 60 | ×3.0 | Rhythm. Loads one round at a time, on the move. |
| Fishing spear | 20, thrown | 10 | ×4.0 | Commitment. One spear: it stays in the animal until it is pulled out. |
| Knife | at arm's length | 5 | ×5.0 | Timing. A quick slash and a slow thrust. The thrust in an animal's recover does much more. |

- **At the start** the hunter owns the rifle, the shotgun and the knife. The folks at the bar hand over the revolver at 800 reputation and the spear at 1,500.
- The reputation multiplier of a kill is that of the **loudest weapon fired in the encounter**, from the animal's first alert at the hunter to its death, not of the last blow. A hog softened with the rifle and finished with the knife is a rifle kill.
- Shot that spreads or passes through can kill what stands behind the target. See tags.
- **Bear trap:** holds a charging animal about 2 s and never kills. Quiet to set (3), loud when sprung (30).
- **Bait:** a lure by scent, whose own plume drifts downwind. Where it is put against the wind is the whole use of it.
- **Call:** a noise made on purpose (40), thrown or used in place, to move animals about.
- **Scent spray:** halves the hunter's scent for a hunt.

**How a blow feels.** Every blow lands: the hunt holds still a moment, the animal flashes white, is shoved back and staggers, blood sprays the way it went, and a thud sounds. A badly wounded animal limps. A charge is never slowed and barely shoved, so spacing and the roll still decide a hog fight. The numbers are in `[impact]`.

**The rifle's shot, placed.** A scoped rifle shot at a deer, a hog or a gator in sight opens its side view, the hunt slowed behind it, and the player clicks where the bullet lands in under a second: the head or the heart drops it, the shoulder staggers it, the gut bleeds it out slowly, a leg lames it, off the body misses, and no click lands it in the gut. Positioning still decides the rifle (the front's armor counts), and the view adds the aim. Only the rifle and only scoped, so every fight in close stays real time. The numbers, and a switch to turn it off, are in `[shot_view]`.

### Terrain

Maps are drawn by hand, because the way in is play: mud in, trail out.

| Terrain | Noise | Speed | |
|---|---|---|---|
| Trail | ×0.8 | | Safe and in the open |
| Grass | ×1.0 | | |
| Dry brush | ×1.6 | | The loud shortcut |
| Shallow water | ×1.5, as a splash | −15% | How gators hear |
| Mud | ×0.5 | −40% | Quiet and slow, where the hunter muds up, and bad to flee through |
| Boardwalk | ×1.4 | +10% | Fast and creaky |
| Under the trees | ×1.0 | −50% | The woods' edge, slow at any gait; the leaves thin in a ring round the hunter so he still shows. Deeper woods are a wall |

**Cover.** An animal deep in the trees is out of sight: it shows within a few yards of the woods' edge or when the hunter is close. In the dry brush, which grows in strips, only specks of it show through the stalks until he is close. Hidden, it still gives itself away: the leaves or stalks rustle as it moves and the crowns over it shake, a bird goes up when it notices him or a shot goes off near it, and at night its eyes shine out of the dark as anywhere else. An animal that warns, charges or rolls is never hidden. At midday some deer bed deep in a stand of trees, a patch of woods inside the map, and the rest in the brush. Cover hides the animal from the hunter, not the hunter from the animal.

### Conditions

- **Wind:** a direction and a strength a hunt, shown at prep.
- **Time of day:** dawn, day, dusk and night, picked at prep, moving on about one part each 15 minutes of a hunt. Each part weights which animals are out and where, and lays a variant over their rows. Deer peak at dawn and dusk and are bedded and hair-triggered at midday. Hogs own the open ground at night and are bolder (`aggression` +0.15, rep ×1.25 at night). Gators sun on the banks at noon, plain to see, and hunt from the water after dark. Cottonmouths are cold at dawn and at night, with a longer telegraph (+0.2 s) and a slower lunge (−30%), and at full speed at midday. Coyotes pack and howl at night. Night also shortens what the player can see.
- **Notables:** each day a region may hold one (about 40%). It stays two to four days if not hunted. A blown stalk sends it out of the region for good.

### Progression

- **Reputation** is standing with the folks at the bar. It is never spent and never falls. Its total opens regions, weapons and bounties, and the Warden's trust for the big tags. `rep = the species' rep × the loadout's multiplier × conditions` (a clean kill with no harm taken ×1.25, enraged ×1.5, at night ×1.25).
- **Cash** is meat and hides sold. It buys tags, supplies and trail cameras.
- **Tags.** A species needs its tag before it may be killed. A tag is bought once. Rabbit and deer come with the license; hog $40, turtle $50, cottonmouth $60, coyote $120 and 300 rep, alligator $300 and 500 rep. Killing an animal with no tag is poaching: the Warden is at the launch, and takes the whole haul of that hunt, lawful kills too. The journal is never taken. The first offense of a save is a warning. After it, accidents count. So the gator pond in the first region is a place to survive for a long while before it is a place to hunt, and every animal has to be possible to get away from without killing it. The Warden is a man at the launch, not someone met in the swamp.
- **The journal** is granddaddy's almanac: his early pages half filled, the deep swamp's pages blank. An entry fills from seeing a thing happen on screen, not from a kill: the first hog seen to square up writes "charges when crowded". A threshold is written as a range that narrows as it is seen again. It never shows what has not been witnessed. A full page on the hog means that fight is solved with any weapon.
- **Regions** open by reputation, and each has two or three boat launches.

| Region | Opens at | Holds | Character |
|---|---|---|---|
| Cattail Shallows | the start | rabbit, deer, hog, cottonmouth, one gator pond | Open and dry. Good rifle country, on purpose. |
| Cypress Bayou | 500 | and gator, coyote, turtle; enraged hogs deep in; Ol' Tusker | Water everywhere: rolls splash and gators listen. |
| Blackwater | 2,000 | everything enraged; Old Deacon, The Widow | Dense and wet, with no long view, so the ground itself retires the rifle. |

- **The bar's wall** is the record: a photo a notable kill, with a small mark of the weapon it was taken with.
- **Trail cameras** are bought once a region ($150, $300, $500), dearer than early hunts pay, so a region is first walked blind. They add to prep what is out today and roughly where, by landmark and never by a pin. The camera says what is there, the journal how it acts, the wind how to come at it.

## On Clanker Engine

- **Units.** The design and the tuning speak yards. The canvas is 640×360 pixels (`CANVAS_SIZE`), and a yard is 4 pixels, one constant, so the screen is 160 by 90 yards. At 2 pixels a yard on the engine's default 320×180, a cottonmouth's lunge of 2.5 yards is 5 pixels and a hog's `attack` ring 12, shorter than the animals drawn, and a knife fight could not be read. Sprites and the font keep their pixel sizes on a larger canvas, so figures are drawn about twice the size of Logger's and the HUD's text is scaled by 2.
- **Nothing reacts to distance from off the screen.** Pillar 1 needs the player to see the alert. With the hunter mid screen the top and bottom edges are 45 yards off, so every `aware` ring, with its variants, stays under that, or the camera gives more room the way the hunter faces. The table's notable deer (49) breaks this and is to be tuned. Noise may be heard from off screen: that is what it is for.
- **The rifle** reaches farther than the screen. Holding the right button slides the camera toward the pointer, as a scope.
- **Controls.** The engine gives the arrows or WASD, `a` (Space), `b` (X), `start` (Enter), the mouse, Shift, Ctrl, the digits and the wheel, and no other key. Move with the arrows or WASD; aim with the mouse; left button attacks; right button is the weapon's second act (the knife's thrust, the rifle's scope); `a` tapped rolls and `a` held sprints; Shift sneaks; `b` works what is in reach and otherwise reloads; `1`, `2` or the wheel swap weapons; `start` opens the journal. Ctrl is left alone: in a browser Ctrl with W closes the tab, and W is a way to walk. The roll starts as `a` is let go inside a short window, a tuning number, and past the window the hold is a sprint: whether that wait can be felt in a fight is for M1's play to say. The later digits are free for the grass toss, the tool and the flask. A gamepad gives no stick as a number today, so aiming is the mouse's.
- **Numbers live in `tuning.toml`**, a table a system and a row a species (`[species.hog]`), as Logger keeps its deer. `cargo play` applies an edit as it is saved, so a hog is retuned while it is watched.
- **The step is fixed** at 60 a second and a run repeats exactly, so a chain of reactions can be a test: a shot at a known place, and which animal is in which state so many steps later. The noises of a step are a list in the world, answered in a fixed order.
- **The debug view** is the engine's `d.debug()`: rings, states, the last noise each animal heard, the wind and the scent, always emitted and shown by `cargo sim ... --overlay`. A tuning switch draws the rings in the window too while the game is tuned.
- **Sound.** An animal's voice is a recording from the engine's library, picked by the owner's ear. Shots, steps and splashes are layered sounds.
- **Maps** are `.map` files with a kind of cell for each terrain. **Night** is the engine's lights layer. **Saving** is the engine's, at the return to the launch.
- **Logger is the nearest sibling:** top down, with a camera that follows, a clock and lights, wind, animals that flee, a shop, and a save.

## Out of scope

- Many projectiles. Few things, each readable.
- Survival and crafting: no hunger, no base.
- Horror. The swamp is dangerous, not spooky.
- Better gear, ever.
- Scent trails on the ground, light as a thing animals sense, weather, a Warden met in the swamp, cameras the player places. Each was parked in the chat, and is not to be built without the owner's word.
- More than one player.

## Milestones

Build them in order. Each ends with its checks passing headless and the owner having played it.

**M1: The combat slice (do this first).** One small clearing with a pond's edge, the shotgun and the knife, a deer and a hog. If stalking the deer and dancing with the hog is fun for ten minutes, the game works.

- The hunter walks, sneaks, sprints and rolls, with stamina, and each makes its noise. The roll is safe for its first part.
- Noises are on one list, drawn as rings that spread, and each animal answers by its row.
- The deer grazes, goes on alert and flees, by noise and by its rings.
- The hog goes on alert, investigates, squares up, charges, and recovers.
- The shotgun: two shells, spread, a reload. The knife: a slash, more harm on an animal that is recovering, and a clean kill on a deer that never knew.
- Health, death and a restart. A count of reputation by the loudest weapon fired.
- Checks: a walk straight at a deer alerts it at `aware` and puts it to flight at `react`, both on screen; a sneak from behind while its head is down reaches it; a shot scatters every deer in earshot and brings the hog; a roll through a charge takes no harm and a slash in the recover does the bonus; a careful hunter with the knife alone kills the hog in 15 to 45 s; no state that can hurt is entered without its telegraph.

**M2: Terrain and the gator.** The terrain kinds with their noise and speed, splashes, and the gator in its pond with its lunge and roll. The check is the chain: a shot, deer in flight, a splash, the gator on alert, with no line of code that names the chain.

**M3: The hunt.** A boat launch to come and go by, the haul, death that loses it, the return with reputation and cash, a save, the loadout of two picked at prep, and the rifle with its scope.

**M4: Wind and scent.** The wind, the plume, the grass toss, mudding up, the deer led by its nose, and the rabbit.

**M5: Tags, the Warden and the journal.**

**M6: Time of day and prep.** The four parts of the day, who is out when, night's dark, and the prep screen: wind, time and launch.

**M7: The deep swamp.** Regions 2 and 3, enraged animals, the cottonmouth, the turtle, the revolver, the spear, the trap, bait and the call. The coyote and its pack last, and cut before the shared animal code is bent for it.

**M8: Trophies.** Notables, trail cameras, the named three, and the bar's wall.

## Settled

By the owner, 2026-12-10, in chat, each as proposed:

- **The name** is Backwater for now. A rename is cheap until the first release.
- **At the start** the hunter has the rifle, the shotgun and the knife. The owner's words in the chat were both that worse gear is unlocked and that any weapon may be taken into the swamp from the start, with the first region and a knife as the example, and the chat's docs then put the knife behind 2,500 reputation. The example needs the knife in region 1, so it is there, and the revolver (800) and the spear (1,500) are what reputation brings.
- **The canvas** is 640×360 at 4 pixels a yard.
- **The controls** are those under "On Clanker Engine", with the rifle's scope on the right button, the sprint on `a` held and the sneak on Shift.

## Open questions

For the owner, each when its milestone is near.

- **How much of a roguelike.** As designed, a hunt is a run and the haul is what is at stake, on maps drawn by hand, with reputation, tags and the journal kept. Nothing is generated. Is that the game, or should more reset or be rolled?
- **One currency or two.** Reputation and cash, or one stream with a lifetime total and a wallet.
- **A notable that is spooked** leaves for good. If that is cruel in play, let it move once inside the region first.
- **Does ammunition run short**, or is noise cost enough? The lean is that noise is enough.
- **A parry for the knife?** Not in the prototype.
- **The rifle's shot view**, taken as defaults for now: a late shot lands in the gut, the view opens only for big game in sight, it always shows the side, and it takes a click of the mouse. Change any in `[shot_view]` once it has been played.
- **Things to spend reputation's pride on:** a truck, a jacket, a dog that waits at the boat. After the prototype.

## What changed from the chat

- **One document.** The chat's five docs and its CLAUDE.md are this file, as the engine's games keep `docs/design.md`, with the status in `docs/plan.md` and the agent's guide in `AGENTS.md`. The chat's "definition of done" for an animal is in the checks of the milestones and in pillar 1.
- **Three channels throughout.** The chat's docs began with noise and distance and added scent later, and its vision and CLAUDE.md still said two. Here it is three everywhere.
- **What the rings mean.** The chat said both that an animal never just knows where the hunter is and that it reacts to the hunter's distance. Here the rings are its sight, and noise and scent are how it knows of anything farther.
- **M1 is the shotgun and the knife**, the last thing the owner asked for in the chat, not the rifle and the knife of the chat's CLAUDE.md. The gator, which the demo had, waits for M2 and its water.
- **The knife at the start**, where the chat's table had it last. See "Settled".
- **The engine.** The chat left it open. Data files are `tuning.toml`, not JSON. Drawing does not interpolate between steps: the engine draws each step. The debug view is the engine's overlay and a tuning switch, not a key. The demo's keys C, R, Q and H do not exist here, so the controls are new: the sneak is on Shift, and the sprint on the roll's button held.
- **Scale.** The chat's unit was a yard a world unit and its demo drew 10 pixels a yard on a full browser window. Here a yard is 4 pixels on a canvas of 640×360, and the rule that nothing reacts to distance from off screen is new, from pillar 1.
- **Sound.** The demo's squeal and hiss were made from tones. The engine's rule is that an animal is a recording.
- **A fifth pillar,** small scope, from the chat's content budget and Reclaimer's design.
- **Night** is the engine's lights, not a vignette. **The trail camera's photos** and **the wall's photos** are left as presentation to settle when M8 is near.
- **Not carried over:** the browser demo's code. Its numbers for the deer, hog and gator differ a little from the chat's tables; the tables are what is here.
