<!-- What changed in each release, in players' words, the newest first (A139
of the engine). The release carries this file, and the launcher and the games
page show it beside the game. Players never see Next.

A change a player would notice adds its line under Next in the commit that
makes it: one line each, the game's words and not the code's, and no "we".
Before a release is tagged, `cargo ship notes v0.3` makes Next the notes of
v0.3, dated today, and commits nothing. -->

# Next

## Gameplay

## Interface

- The menu is the signpost at the landing: a plank for each row, and a board with your reputation, cash, hunts and the time of day.

## Fixes

# v0.7 · 2026-12-31

## Interface

- The launcher shows how long you have played, without the menu, the title screen, a hunt's results and the death screen. It counts from this version on.

# v0.6 · 2026-12-23

## Interface

- The game has its own icon, in its window and on the taskbar.

# v0.5 · 2026-12-19

## Gameplay

- A hit lands harder: the world holds still a moment, the animal flashes white, is shoved back and staggers, and blood sprays the way the blow went.
- A badly wounded animal limps, slower, and leaves drops of blood behind it.
- Being hurt shakes the view and reddens its edge, and a gun's muzzle flashes when it fires.
- A scoped rifle shot at a deer, hog or gator opens a slowed side view of it: click where the shot lands within a moment. The head or heart drops it, the shoulder staggers it, a gut shot bleeds it out slowly, a leg shot lames it, and a click off the body misses. No click in time lands it in the gut.

# v0.4 · 2026-12-19

## Interface

- Your save slots 1 to 3 follow you between the desktop and the browser: sign in from the title screen, and a slot saved on one is there to continue on the other. A slot changed on both while apart asks which to keep.

# v0.3 · 2026-12-16

## Interface

- Backwater runs on Macs with Apple silicon: download the macOS zip, or install it from the launcher.

## Fixes

- The browser version no longer shows a black screen in a browser that has WebGPU but cannot use it, as on some phones; it draws with WebGL2 there.

# v0.2 · 2026-12-15

## Gameplay

- Your footsteps can be heard now, on grass, in the shallows, in mud, on the boardwalk and through the brush, and barely at all when you sneak.
- The revolver, the spear, traps, bait, mud, the grass toss, taking a body and the gator's bite all have sounds of their own.
- The animals have voices: a hog squeals as it squares up, a gator hisses before it lunges and bellows as it comes, snakes and turtles hiss, a deer gives its alarm, and a bird bursts out of cover. Each warning is the same sound every time, so you can learn it.
- Hogs grunt and gators bellow now and then from where they are, so you can hear one before you see it, though never one hidden deep in cover.
- The swamp has a background now: frogs and crickets at night, cicadas at midday, birds and frogs at dawn and dusk. The call (6) sounds like a deer.

## Interface

- Prep, the journal, the photos, the wall and the launch make small sounds: a pick, a page turned, cash banked, and a bell when the Warden has a word.

## Fixes

- The prompts name the key to press. "B  TAKE THE DEER" now reads "X  TAKE THE DEER" at the keyboard (B on a gamepad), and Enter and Start are named the same way.

# v0.1 · 2026-12-13

## Gameplay

- One clearing with a pond's edge, with three deer and a hog in it, and more walking in through the woods.
- Walk, sneak with Shift, sprint by holding Space, and tap Space to roll: the roll's first moment is safe, and it is loud.
- Every sound you make spreads as a ring. A deer grazing with its head down will not see you sneak up; with its head up it watches you, then runs.
- The shotgun: two shells, a spread that is deadly close and weak far off, and a slow reload with X. The knife: a quick slash on the left button and a slow thrust on the right.
- A hog squares up and paws before it charges. Roll across the charge, then strike while it recovers: the knife does far more then. Its head is armored.
- A shot sends every deer running for good, and brings the hog to see.
- Reputation for each kill: more for a quieter weapon and more when you took no harm. It stays when you die.
- The ground matters: mud is quiet but slow, brush is loud, the deer trail is quiet, the boardwalk is quick but loud, and anything moving through water splashes.
- A gator lies in the pond with only its eyes showing. It hears a splash from far off, goes still at a gunshot, and opens its jaws wide before it lunges. If it bites, roll to break out of its death roll before it bites again; after a lunge its flank is open.
- Running animals trample loudly enough to be heard, and a deer that bolts through the shallows can wake the gator.
- Each hunt starts at a boat launch. Kills stay where they fall until you walk up and take them with X; take your haul back to the boat and press X to bring home its reputation and cash.
- Die and the haul is lost, but everything already banked stays.
- Before each hunt, pick two of your three weapons: the rifle, the shotgun or the knife.
- The rifle: one shot that carries far and kills a deer outright, then a pause to work the bolt. Hold the right button to look down the scope toward the mouse. Every animal in the clearing hears it.
- Each hunt has its own wind. Seeds and fluff drift across the screen with it, and it may shift once or twice in a hunt; when it does, everything drifting surges at once.
- Animals can smell you. Your scent runs downwind in a narrow cone, so a deer downwind of you lifts its nose into the wind, and if you stay, it runs. In a dead calm your scent pools all round you.
- A hog that smells you walks up the wind to find you.
- Press 3 to toss a pinch of grass and see exactly where the wind is going.
- Stand on mud and press X to smear it on: your scent is far weaker for about three minutes, and water washes it off.
- Swamp rabbits: small, quick to notice you and quick to bolt, and a bolting rabbit can spook a deer grazing nearby.
- Your license covers deer and rabbits. A hog needs a $40 tag and a gator a $300 tag, and the gator's only once you have 500 reputation. Buy them once, at prep.
- Kill something without its tag and the Warden will be waiting at the boat. The first time he lets you off with a warning and takes only what you poached; after that he takes your whole haul.
- Your granddaddy's journal: a page for each animal, with a few of his notes in it already. Everything else you fill in by seeing it happen, and the distances get more exact the more often you see them.
- Pick the time of day before you launch: dawn, midday, dusk or night, and the day goes on while you hunt. Deer feed at dawn and dusk; at midday they lie up in the brush and bolt at the least thing, and the gator suns itself on the bank. At night the hogs come out bold, the gator hunts from the water, and every kill is worth more.
- Night is dark: your lamp lights a little round you and a beam the way you aim, the boat has a lantern, and eyes shine back at you out of the dark.
- Three boat launches to pick from at prep: the west creek, the north slough and the south bend.
- Two new places to hunt, opened by your reputation: Cypress Bayou at 500, all water and hummocks, and Blackwater at 2,000, thick woods and narrow channels.
- Enraged animals: scarred, quicker to notice you, quicker to fight, harder to kill and worth half again. Hogs deep in the Bayou are enraged, and everything in Blackwater is.
- The cottonmouth coils and gapes white before it strikes, and its bite hurts again a few seconds later. It is slow on cold mornings and at night.
- The snapping turtle opens its beak, then snaps and holds on. Roll to break free.
- The revolver at 800 reputation: six quick rounds, loaded one at a time even on the move. The spear at 1,500: throw it, then pull it out of what it hit or pick it up where it fell.
- Each hunt you carry two traps, two baits and three calls: 4 sets a trap that holds a charging animal for a moment, 5 puts down bait that draws grazers from downwind, and 6 throws a call that animals come to look at.
- Trophies: some days a region holds a big buck or a big boar for a few days. It notices you sooner and runs at the first sign of you, and if you spook it, it leaves the region for good. Take one home for two and a half times the reputation and three times the cash.
- The named three: Ol' Tusker in the Bayou, who fakes his first charge; Old Deacon in Blackwater, who sinks out of sight, comes up somewhere else, and drags you toward the deep water; and the Widow, who never lies alone.
- Animals deep in the trees can't be seen until you get close or they come near the edge, and in the brush only a glimpse of them shows. Watch for rustling leaves, shaking treetops and a bird flying up.
- Cattail Shallows has two stands of trees in its meadows to sneak around, and at midday some deer bed down deep in them.

## Interface

- Health, stamina, the weapon in hand and its shells, and your reputation on screen. Aim with the mouse; swap weapons with 1, 2 or the wheel; Enter starts again after a death.
- A prep screen with your reputation, cash and hunts, and a screen at home with what each hunt brought in. An arrow points back to the boat when it is off screen. The game saves when you get home and when you die, in one of three slots picked on a title screen at launch.
- The prep screen tells you the hunt's wind before you launch, and a timer under your stamina shows how long your mud lasts.
- Prep shows a small map of the clearing with its launches and the wind. Pick the time of day with the left and right arrows and the launch with up and down, or click them. The time of day shows at the top of the screen during a hunt.
- Trail cameras, one a region, bought at prep with Z or a click: photos of what is out today and near which landmark, the trophies first.
- The bar's wall, opened at prep with X: a photo of every trophy you brought home, with the weapon that took it, and a frame waiting for each of the named three.
- Buy tags at prep with the digits after your weapons' or a click. Pick the region at prep with a click. Open the journal with Enter during a hunt or 0 anywhere; the swamp waits while you read. Turn pages with the arrows, the wheel or 1 to 6.
- Walk in under the edge of the trees, slowly: the leaves round you thin out so you can still see yourself, and a shot from under them flies out into the open.
- The swamp looks like a swamp now: water with glints and ripples, lily pads and bright edges in the shallows, and grass, mud and the woods each with their own look.
- Deer are tan and hogs slate grey, a gator in the water shows its eyes and a ripple, and the cottonmouth is a banded coil you can spot in the grass.
- Dawn is cool and misty and dusk is a red-gold evening, so each part of the day looks its own.
- The NO TAG line is quieter, and a trophy's name shows over it only when you are close.
