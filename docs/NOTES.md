# Notes for whoever works on this

(Whoever only wants to play should not read on: what happens in the end is told here.)

## In one minute

- `cargo build --release` makes the game. `cargo build --profile fast --features lab` builds in seconds and can do much more (below).
- Whoever sets `RUSTFLAGS` for a build (to keep the paths of their own computer out of the exe, say) has to repeat what is in `.cargo/config.toml`: it is ignored then, the C runtime is no longer inside, and the game does not start everywhere.
- No engine, no assets: every picture is made by the shaders in `shaders/`, every sound by `src/audio/`. Three small crates (`glam`, `bytemuck`, `miniz_oxide`) and `windows` for Direct3D 11.
- A place is `shaders/worlds/<name>.hlsl` (what it looks like) and `src/game/places/<name>.rs` (what happens there), and a score in `src/audio/scores.rs` (what it sounds like).
- Colours are linear light. Use `lch(lightness, strength, hue in turns)`. White in the sun ends up near 0.8, not above 1.
- The icon is computed, too: `build/icon.rs`.

## The places, in order

| | what is strange about it | how one gets on | how it leads to the next |
|---|---|---|---|
| `grey` | the patterns of closed eyes. They hang on the eye until one turns the head often enough, then they are a tunnel | fly; sing at the end | an eye opens |
| `meadow` | grows where one looks, and looks back | wake four of the big ones | the pond |
| `reef` | a slice of a coral reef in 4D; the colour says where along the fourth direction it is | turn the hidden direction until the whale is whole; it opens the way up | the surface of the water |
| `city` | the shadow of a cut through five dimensions: streets that never repeat. The wheel moves the cut, and every cut has its own hour | make the pattern on the tower agree on one flower: there it is morning | a window |
| `rooms` | space can be bent: 3, 4, 5... rooms around one edge, and the light with it | close space (three rooms) | the ball in the middle becomes the next place |
| `nest` | the same thing inside of itself, for ever. Every step down is 1.75 times smaller, and nobody can tell. It changes from the inside outwards: painted wood, mother of pearl, lines of light in the dark, and all the cuts line up into one star | go in | the smallest ball is a window into the morning |
| `day` | time is a direction. The wheel turns it into space: the whole day lies in front of one | walk into the evening | the moon is a mouth |
| `choir` | the 120 rooms of the 4D sphere, everybody in it is oneself | sing with them | everything becomes light, and then one point |
| `line` | everything one has done, as one thread wound around a knot, with photographs. Far away: the lines of others, and all hang together. One can fly there: each is two, they know the same song, and what they say to each other runs along the web and comes back to one's own (`others.rs`) | watch it close | the point one came from is a mouth |
| `hello` | the first place again (`Grey::again`). This time one is the light that goes ahead | wait for the small one, sing, lead it | one closes one's eyes; the next round begins |

The other light is oneself, one round later. What one does in `hello` (`Trace::leads`) is the way the other light goes in `grey` in the next round (`Trace::led`), and what follows one in `hello` goes where one went in the first minutes (`Trace::first`). Each round is almost a quarter tone lower than the one before (the keys go round in just fifths, and that never closes). Nobody says any of this in the game.

## How a picture is made (`src/gfx/draw.rs`)

1. **you**: `cs_player` (`shaders/lib/entry.hlsli`) moves whoever looks on the graphics chip, with the same `map()` that draws the walls. So nothing has to be told to the processor before the picture, and what one touches is what one sees. The processor hears of it 2 to 4 pictures late (`Gfx::me`), which is enough for everything else.
2. **cone**: how far 8x8 pixels can go together. Only where rays are straight (`NO_CONE` otherwise).
3. **place**: `ps_world` of the place one is in, at the inner resolution.
4. **other**: rays that crossed the opening are written down (`leave`) and drawn by the next place's shader. One picture, two places. Here, too, 8x8 of them go the first bit together, however water has bent them: the cone is made from all 64 (`ps_cone` while `Through`).
5. **calm**: `post/taa.hlsl` makes the full picture out of many small ones (as a pixel shader: twice as fast as the compute shader it once was). It needs to know where everything was in the last picture (`Seen.was`): `pointWas`, `skyWas`, or an own answer for things that move. What a wavy surface mirrors does not move with the surface: `ranFrom` (`lib/seen.hlsli`) looks for the spot where the water showed the same thing in the last picture. The fourth number of the picture is one over the distance, as smooth as the picture itself.
6. **light**: motes, bands (`post/light.hlsl`), cut off by that fourth number, and shine. A band is a curve through its points (`Band.fine`), and where it comes towards the eye and folds within its own width it is drawn as round spots (`rounded`), or it would be a fan of rays.
7. **screen**: melting, lids, letters and marks, film grain against bands of colour.

`src/app/pace.rs` finds the inner resolution (`Finder`): so fine that the chip needs about 60 to 80 % of the time a picture has. It gives way at once when that gets tight and comes back slowly. When only the last step was slow it is the screen one waits for, and nothing has to give way. 

How much time a picture stands for is `Steady` in the same file. It looks at the last 32 pictures. What they take on the mean is usual, and that is what a picture stands for. One that comes too late and the next one, which is all the shorter, cancel out in it, and one with which a whole turn of the screen has been missed does not count. If a turn really has been missed, the picture stands for all of it at once, but never for more than what went by. Whatever else time in here is behind or ahead is made up for so slowly that nobody sees it. Where no turn holds the pictures back (vertical sync off, or fewer of them allowed than the screen has turns), none of that is needed: there a picture stands for just what went by. (There once were rules about which picture is late, which is wild and which belongs to which turn, and each of them went by what the others had decided before. Three times a hole in them was mended, and three times there was another one: whoever came back to the window was hurled forward by six pictures at once, and with another program waking the game up too late again and again, every other picture stood for a turn more or less than it should. Out of a hundred thousand patterns of lateness that repeat, forty thousand made it lurch. Now none does, as long as nobody is late by more than six tenths of a turn, and the tests try three thousand of them.) What went by in here and outside is the same at every moment, to a few hundredths of a second.

One picture for every turn of the screen, no more and no less, or what moves evenly does not look like it. One asks the driver for that, but many people have told theirs once and for all that no program shall wait (vertical sync *off* in its control panel, for the sake of some shooter), and then it lets every picture through and says nothing. `src/sys/turns.rs` notices that there are more pictures than turns, and from then on listens to the screen itself. What fills the screen is handed over right when a turn begins, while the screen has its short rest: should the driver change pictures at once, the seam stays at the upper edge. A window that does not fill it is picked up by Windows some time in the first half of a turn, and whatever is handed over just then is seen twice or not at all: there it happens 0.78 of a turn after the last one began. On screens above 110 Hz a picture may take one turn longer in any case. That is 4 ms at 240 Hz, and one that took a little too long is still in time.

Before the first picture every place is drawn once (`rehearse`), as it is and as it is seen through an opening, or the driver would do its work in the middle of the walk. `src/app/dawn.rs` is what one sees in the meantime: only the very first start takes longer than a blink. There is only one game at a time (`twice` in `src/sys/win.rs`): both would write into the same book.

### Rules that cost me hours

- `map()` must never say more than the true distance. A box cut out with `max(d, -box)` has to stand out far on the other side.
- Things that are repeated in cells: the distance to the wall of the cell has to be larger than the radius of whoever walks (or stay out of `map` for them: `Walks`), and larger than what counts as a hit at that distance (`march(.., pix, ..)`, see `day.hlsl`), and must not cast shadows (`Bare`).
- The same surface computed in two ways differs by rounding. Compare with a tolerance (`top <= to + 0.01`), or single pixels take the wrong branch.
- Whatever is sampled in a few steps uses `Dither`; time smooths it. But then its movement has to be right.
- `step(0, v)` and `v < 1e-4 ? 1e-4 : v` in the same line: for tiny negative numbers one looks into the wrong direction. Make them safe first, then use only those.
- Something that comes close to the eye has to lose its light and its shadow together, or it goes by as a dark bar.
- Never multiply a slope found by feeling around by a coordinate far from the middle: the error grows with it.
- A hull that is good enough for rays is a wall for a body. `Body` is true while it is the body that asks.
- What is thinner than a pixel is drawn a pixel wide and darker.
- A graphics card really hands out memory when it is used for the first time, and for a few hundred megabytes that takes longer than a picture may. What is needed only later is cleared once at the start (`surfaces`).
- An angle from `atan2`, a number cut off with `(int)`: the same thing reached on two ways differs in the last digit, and then it is another one. Round it where nothing is near the edge (`singerCol` in `choir.hlsl`).
- The chip's `asin`, `acos` and `sincos` are only roughly right. In something that feeds itself (how one is turned) that is a view that creeps.
- A ray that runs out of steps has not arrived. If it counts as a hit, whatever it grazed wears a frayed rim of nothing in mid-air. Hardly any ray needs many steps, so twice as many cost next to nothing. (To find such spots: every ray twice, the second time with ten times finer steps, and as thin as in the real picture.)
- What is steep must not be measured by its height, and a track through time not by how steep it is here, but by the steepest it gets within the distance one asks for.
- A glow has to be nothing before the cell or the box ends that it is drawn in.
- Pixels are worked on in groups, and in a group everybody waits for whoever does something dear. So a ray that goes through many rooms needs two loops: the steps within a room, and around it the rooms (`look` in `rooms.hlsl`). In one loop somebody is at a door in every step. And what is seen on the way is only noted down there and painted once, afterwards (`note`, `faces`). Together that made the rooms almost twice as fast. (Where all of them come to the same thing at the same time anyway, as in `choir.hlsl`, a second loop only costs.)
- Noise has a grid. Stretched far enough one sees it: its corners (then `silk` instead of `noise`), and along its planes everything has straight edges (then turn it askew, see the clouds in `day.hlsl`).
- Whoever has just gone through an opening turns around. What is there then has to be where they came from: the sky over the reef is that of the meadow (`lib/paper.hlsli`).
- Light that is painted on walls ends where the walls bend away from the eye. In a full picture nobody sees it; on something small in the dark it is a cut. There, add up along the ray how close it comes to the line (`lineOf` in `choir.hlsl`): pieces of the way then add up to the same as all of it, and nothing has an edge.
- Haze that is looked at once per piece of a ray jumps wherever something begins to cut that piece in two. Four places per piece (Gauss) are enough to make it one again.
- Not every ray begins at the eye: what one sees through an opening may begin some rooms further on (`from` in `rooms.hlsl`).
- And whatever comes off a mirror or through an opening has been under way before and is wider than its own length says. `broad(t)` knows (`Came`, `Apart`); `t * pixel()` does not, and then far mirrored things are grain.
- Leaves around an axle, cut into sectors: the border belongs into the middle of the gap, not the leaf into the middle of the sector. Otherwise the neighbour's edge is nearer than one thinks, and rays step through it.
- Water that one looks straight into mirrors two hundredths. No ray is worth that: let it go to nothing softly (`way_` in `city.hlsl`) and leave it out.
- HLSL: `pass`, `line`, `point`, `triangle` are words of the language. No writing to `v[i]` in a `[loop]`. `env(i)`, not `Env[i]`.

### So that nothing jumps

- Everything that is set at once is seen at once: size, light, how many. Let the old value run out (`near`, `came` in `nest.rs`), also at a change of place, and also what the eye does (`Journey::shine`).
- Time times something that changes is a phase that runs wild. Add up small steps instead.
- A value that follows something that jumps still has a corner. Follow the follower.
- In a place that is made larger in secret (`nest`) no length may be in metres, in no helper either. `rings` measures how long light travels, the guide how large it is.
- What one leaves must look from the outside as it did from the inside. Where space is bent that means: seen from the eye, as if there were no opening at all (`OutOfBall` in `entry.hlsli`).
- If the next place begins with the same picture, compare the corners, too: a sky that is lighter above turns with whoever is set level.
- The other light goes in first. If it waits in front of an opening, whoever follows it goes round in circles there.

### So that nothing smears

The *calm* step keeps about 55 ms of what was there. Whatever moves in another way than `Seen.was` says drags a trail or frays at its edges, and one hardly ever finds out by looking at single pictures. So film the same moments twice, with `--exact` and with `--exact --truth`, and compare: more than thin edges must not differ.

- Everything counts that was different in the last picture, not only the place of the eye: how much space was bent, how far the cut had been moved, how large a ball was and where it stood (`GateWas`).
- Never let dice decide for every pixel which of two places one sees there. They move in different ways, and what belongs to neither smears. The one eats its way into the other, in patches, and glows where it does (`rimOf`, `ember` in `lib/seen.hlsli`).
- Where a ball mirrored something a moment ago is one angle, and it can be found exactly (`mouthWas`). Going to and fro between the eye and the thing until it is right, as one usually does it, is off by half a picture close to the ball: just when one goes in.

### So that there is always something to see

- The closer and the calmer one looks, the more there is: `closer` draws the same lines again within the lines, always the two sizes that are just large enough, and `crisp` makes an edge again of what enlarging has made soft. Only for whoever is calm (`haste`), or it is a flicker.
- Whoever only follows the light and never touches the wheel must not stand in the same picture for a minute. In `reef`, `city` and `rooms` the hidden direction moves by itself, until somebody turns the wheel and again when they have let go of it for a while (`Tide` in `src/game/mod.rs`), and the colours go with it (`hour` in `city.rs`, `mood` in `rooms.hlsl`). In `nest` it is the material (`stage`). All of the way on one sheet shows such stretches at a glance: `--film grey --do "1200g" --from 4 --to 760 --n 72 --cols 6`.
- Look where nobody would follow the light: along the walls, up, down, backwards, with the nose against things. That is where it was dull, and where most of the mistakes were.

### So that nothing dazzles

- A pattern close to the eye that rushes past flashes, however pretty it is when one stops. `rush` (walls) and `passing` (everything else) say how fast it goes by; the faster, the quieter.
- The same goes for anything in rows: a window every 2.3 metres is a strobe from 7 metres a second on.
- Darker is not calmer. What rushes past has to become as bright as what is around it: the lace in `rooms` melts into its own average, the windows in `city` into their wall. Dimming the bright rims alone made it worse.
- On a dark wall a voice may add light. On a bright one that is a flash: there it changes the colour and leaves the brightness (`walls` in `rooms.hlsl`).
- A light that is on or off by a threshold on something that changes along the wall goes on along an edge that runs over the glass. Give it a soft threshold (`on` in `window`, `city.hlsl`).
- Whatever is struck by a note swells over some pictures (`swell`), and notes begin within 45 ms, not at once.
- Not more than three flashes a second in more than a few hundredths of the picture. `--flashes` measures it. Following the light is the easiest case: fly as fast as one can (`--do "4wf 3wfr40 3wfu 3wfl60 3wfn"`), along the walls, up and down, and add up the seconds.

### The body

`step1` in `shaders/lib/entry.hlsli`, 240 steps a second however slow the pictures are (longer steps tremble in corners). It looks ahead along its way, as wide as it is itself, and what it touches gives way a little: the deeper, the firmer.

## Openings (`src/game/door.rs`, `Journey::openings`, `Journey::change`)

`Door.kind`: 1 a hole in a plane, 2 the surface of water (it bends light), 3 a ball one goes into, 4 the ball one is in, 5 a mouth (a ball that is in two places at once), 6 none: the next place begins with the same picture. `Door.shape`: 0 an eye that opens, 1 a window, 2 round.
A `Gate` turns the numbers of one place into those of the other. When one crosses the opening, `change` swaps the two places and tells the chip (`Step.order = 2`). Records of oneself from before carry an older number (`era`) and are ignored. The place one comes from stays visible until its opening has closed behind one.
For a ball one goes into, `open` is how much of the other place is there yet: it fades in, and only when it is all there one can go in. The rim of the ball one is in is soft.

Whatever depends on the eye (which way is up, how far a ring of light is, where the other light is, how bright it all is) has to come out the same just before and just after a change, and in the same numbers. Film the change picture by picture (`--film .. --hz 60 --exact`, 16 pictures around it): what turns by ten degrees there is seen by nobody and felt by everybody.

`Step.order`: 0 nothing, 1 stand there, 2 through the gate, 3 turn everything, 4 make everything larger (that is how the nest never ends).

## The other light (`src/game/guide.rs`)

It wants to be at `goal`. `wide` is its size (set it in every tick where the place is small). Close up it does not grow over the whole picture (`mote`). Where light does not go straight, `World::seen` says where it seems to be.

It has to lead out of a place from wherever somebody has got to on their own, not only from where they arrive. What went wrong once:
- It went in and out of an open window with every step of somebody who walked past it. Now it comes out again only for whoever has gone around the corner, and close to the window one walks more slowly (`city.rs`).
- It waited behind a house. Whoever goes on and on and does not come nearer is fetched.
- It got stuck itself: the nearest spot to where it wants to go may be in the middle of a street (`Walk::go`).
- It pointed through a rock. Whoever does not get anywhere is led back along the way they have come, which is certainly free (`src/game/lost.rs`).

## Sound (`src/audio/`)

48 kHz in blocks of 64, everything made while it plays. `Desk` holds the score of this place and the one behind the opening and moves between them; it gets a letter (`Heard`) per picture and never waits for the game. Just intonation. Every place has its own key, a fifth below the last one. `MOTIF` (0 2 4 2 7) is hidden in all of them.
Voices: `voice.rs` (one's own, the other one's, the whale), instruments: `wave.rs`, `stage.rs`, rooms: `space.rs`. What a score gets to know is `World::told`.
A score has `enter` (what one hears in the first second there) and `open` (when an opening appears).

## The lab

It never opens a window, takes the mouse or makes a sound. `src/lab/mod.rs` has all of it.

    phosphene --shot place --cam x,y,z,yaw,pitch;...      pictures from there
    phosphene --film place --from 0 --to 20 --n 12 --do "2w 1.5wr90 400g" [--album] [--steps]
    phosphene --time place                                 milliseconds per step, from where one arrives
    phosphene --time place --do "..." --t 24 --sec 60 [--rows 5]    the same on a walk, and its slowest moments
    phosphene --time place --do "..." --t 24 --hold --exact         one moment, held still: good to one hundredth, to compare two versions
    phosphene --hear place --do "..." --to 60 --out a.wav  the music as a file
    phosphene --roam place --to 600 [--why]                a robot that complains about walls nobody can see
    phosphene --flashes place --do "..." --to 60           does anything flash more than three times a second? (WCAG 2.3.1)
    phosphene --jumps place --do "..." --to 60 [--out a.png] [--where 1]    does anything jump from one picture to the next? Where is one?
    phosphene --through place [--seed 1]                   48 people arrive, half of them wander about at first: does the other light lead all of them out?
    phosphene --dawn [--sec 3]                             the light one sees while it gets ready
    phosphene --backstage --play --home folder --sec 60 [--at place] [--do ".."] [--type "2:esc 3:down 4:ok"] [--pics 1,2] [--cap 240] [--sound] [--strict]

The last one is the real game in a real window, on a desktop nobody sees (`src/sys/stage.rs`), and says at the end how even its pictures came. How evenly they get to the real screen one only finds out there: `--play --grain --home folder --sec 20` instead of `--backstage --play` is the same with a window of one single pixel, in the lower left corner, that never takes anybody's focus. With `--soft --size 64,36` it does without the graphics card and its driver, and vertical sync is what it should be. `1200g` follows the other light for 1200 seconds: from `grey` that is more than the whole journey (about 12 and a half minutes).

For looking closely: `--hz 60` pictures a second, `--scale 0.7` the inner resolution, `--exact` every picture is computed at the very same time and place as in the other tests (the seconds that `--jumps` names can be filmed), `--truth` how it should look (many pictures added up), `--shaders folder` another version of all shaders, to compare two. `--where 60` says every minute where one is and where the other light wants to go.

Before a change is good: `cargo test --profile fast --features lab`, then `--jumps` and `--flashes` on the whole journey (`grey --do "10 3r40 3l30 1200g" --to 860`) and on a walk of one's own that does not follow the light. A place is not finished as long as `--roam` complains or somebody gets lost in `--through`.

The lab reads the shaders from the folder at every start, so a changed shader needs no build. The game itself has them inside.

## Files it writes

`%APPDATA%\Phosphene`: `settings.txt`, `way.bin` (how far one has come), `album` (sixteen photographs), `crash.txt` if something broke. F12 puts a picture into `Pictures\Phosphene`. Nothing else, and nothing goes over the network.
