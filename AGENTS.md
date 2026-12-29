# Inkstead

A game on Clanker Engine, a 2D engine in Rust made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. A medieval city builder in 3D, drawn as a page of an illuminated manuscript. The player draws roads and houses come by themselves beside them; there is no money, no people and no goal yet. `docs/idea.md` is what the owner has said the game is, and what is not decided: read it before adding to the game, and ask the owner about what it lists as open.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine`, `serde` and, for a game with rigid bodies, the engine's `physics`, which the guide's "Rigid bodies" adds.

## The project

- The canvas is 640×360, `CANVAS`, and the frame is a scene in 3D with a HUD in 2D over it. In the scene x is right and y is down seen from above, and z is up. Units are the scene's, a house is some 200 wide, and seconds.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- `src/lib.rs` is `World`, `Tuning`, `Event` and the `impl Game`, whose `NAME` is `inkstead` and `TITLE` `Inkstead`. `tuning.toml` says what each of its numbers does. The modules:
  - `src/ground.rs`: shapes on the ground, `Slab` a rectangle turned any way, and how lines meet.
  - `src/curve.rs`: `Curve`, the line of a road, straight or with one bend, how it is cut and put together again, and `Line`, its short straight steps, which everything is measured on. A cut keeps the place it was given to the bit.
  - `src/roads.rs`: `Road`, a piece, straight or with one bend, `plan` and `plan_along`, which snap a drawn road to the others and say why it cannot be laid, and `lay`. There is no list of crossings: pieces meet where they hold the same place to the bit, so a new end is always a copy of an old one, never worked out again. `ways` gives the roads as they look, whole, and houses and drawing go by those: a cut made by a side road changes neither. `footing` is the ground a road covers, its round ends too.
  - `src/town.rs`: what stands, roads, houses and trees, plain data in the state, and how a house comes to a free plot. It knows nothing of how it is drawn.
  - `src/build.rs`: the player's hand: the tool taken, the road being drawn, what a press does. With `curved` on, a road is drawn as ever and then waits: its middle goes with the mouse until a click lays it, and `roads::bent` has it go smoothly on from the road it begins on when it nearly does. `Tool::ALL` is the build menu: a tool added there, with an action of its own, has a card and a key.
  - `src/menu.rs`: the build menu, the slip of words by the pointer, the line of keys and the quill. All of it scales to the window, `WINDOW_DRAW_MAX`: a `line`, a `circle` or a `rect_outline` would blur the whole of it, and a test fails on one.
  - `src/road_view.rs`: how roads are drawn. A road is a strip of ink, a `block` for each step of its line, with a narrower one of its color on it, and a round at each end. All the ink is drawn before any color, which is what makes a crossing at any angle come out clean: keep that order. What the hand marks has an outline drawn flat over the picture, since houses hide the ground.
  - `src/view.rs`: `View`, where the player looks from and the ground under a pixel, and `draw`, which reads the state and changes none of it. The things of one mesh are drawn one after another, since the GPU draws those at once: keep that order for whatever is added.
- The meshes in `assets/` are written by `examples/meshes/`, `cargo run -q --example meshes`: `kit.rs` is what every shape is made with, `houses.rs` the houses, and `main.rs` the trees and the ground. Change a shape there, never in the file. The palette has all 32 colors a game can have, so a new shade is a `nudge` of one of them. A new mesh file needs an empty file of its name first, since the game embeds it and the example is built after the game.
- The look is lines of ink over thin washes ("Ink" in the guide). Lines are in the mesh's file and drawn by the engine. Trees have fewer and broken lines far off, which the owner asked for; a house keeps all of its own.
- Shadows are most of what a frame costs in a big town: 400 houses at 1920×1080 take an RTX 3070 24 ms with them and 3 without. What helps is in the engine's row A221, `../clanker-engine/docs/decisions.md`: a few plain shapes that cast for a whole house, or shadows tried at one point of a pixel, 8 ms, which the window falls back to by itself when it is late.
- The view's own actions are `turn_left`, `turn_right`, `zoom_in` and `zoom_out`, and the wheel zooms (`Game::KEYS`): scripts write it `wheel_up:2`. The menu's are `footpath`, `lane`, `high_street`, `remove` and `curved`. A new action goes at the end of `World::ACTIONS`.
- A script draws a road by a drag, `lane wait@300,130 mouse_left@300,130:2 mouse_left@520,60:10 wait@520,60`, and by a click at each corner. With `curved` first, it takes a `wait@` where the bend is wanted and one click more. A test gets the pixel of a place on the ground from `Camera3::project`, as `at` in `tests/build.rs` does.
- A road's edge is thinner than a pixel of `sim`'s canvas from far off, so a screenshot has it in dashes where the window, which is sharper and smooth, has a line.
- It is not for phones, `TOUCH`, in the owner's words, and a browser can be given up if it has to be.
- The buttons are `left`, `right`, `up`, `down`, `a`, `b` and `start`. In the window: arrows or WASD, Space or Z for `a`, X for `b`, Enter for `start`. Game code reads `Input`, never keys. Name a button in the game's text as `{a}`, `{b}` or `{start}`, never as a key, so a player on a gamepad reads its own buttons; a line of what the buttons do is the engine's `HintBar` ("Teaching the controls" in the engine's docs/guide.md). A tutorial is the engine's `Lesson` steps and `Lessons` in the state ("Lessons" there), never hand-made flags.
- The mouse is read only by a game that sets `Game::POINTER`: then `Input` has the left, right and middle buttons and the pointer in canvas pixels, and scripts write it as `mouse_left@120,40`. A game that turns its view with the mouse sets `Game::LOOK` instead, never both: the window holds the mouse, `input.look` is how far it moved in the step, there is no pointer, and scripts write a move as `~dx,dy`. The guide has the rest.
- A game in 3D, one whose `draw` opens a `d.scene(camera)`, sets `const GPU_SCENE: bool = true;` in its `impl Game` with its first scene, so the window draws it on the GPU, sharper and several times faster. A test in `tests/world.rs` fails without it. Put layers, lights and blends before the scene, since one after it sends the frame back to the CPU. `sim` and its screenshots are the CPU's either way, and F3 in the window says which drew. "Scenes" in the guide has the rest.
- Any other key, a letter say, and a gamepad's shoulders, triggers and right stick reach the game only as actions of its own, `Game::ACTIONS`: `Action::new("ult", "Ultimate").key(Bind::Q).pad(Bind::PadRB)`, read with `input.held(ULT)` and named in text as `{ult}`. The player rebinds them in the menu's `Controls`, so never write a key's name in the game's text where a mark names it. No mark names the arrows, the mouse or a gamepad's sticks: write those as words, `arrows` or `the left stick`. Scripts hold one by its name, `ult:10`. "Actions" in the guide has the rest.
- `tests/dependencies.rs` checks the dependencies, and `tests/world.rs` the assets folder, the view and the hamlet, `tests/roads.rs` where roads can go and that a town drawn at random stays one, for which more `SEEDS` are tried after a change of the rules, `tests/curves.rs` what a bend adds, and `tests/build.rs` the menu and the mouse. The files of `tests/` are modules of one program, so a new one adds its line to `tests/main.rs`; a test fails if it does not.
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for Windows, Linux and the browser from it.
- `NOTES.md` is what changed for the players, which each release carries and the launcher and the games page show: a draft under `# Next`, then each release's notes, newest first. The guide's "Release notes" has its shape.
- A game with achievements lists them in `Game::ACHIEVEMENTS` and says which hold in `Game::achievements` (A206). `cargo ship achievements` writes their words to `achievements.json`, which each release carries for the launcher: run it after a change of the list and commit the file, or `cargo ship` fails. Never rename or drop one that was released, since players have it under its name. The guide's "Achievements" has the rest.

## Working rules

- Change only this folder. The engine is read-only.
- Check the engine's API against its guide and source, not memory.
- Ground drawn by `ground` lines starts from one main tone that covers about three quarters of each kind, as the guide's "Ground" shows: `JOO` or `JOa`, not `JO`, which splits it half and half and reads as camouflage.
- Write tests with the code. A feature without a headless test is not finished.
- Keep tool output short by default, because it lands in an agent's context. Write full dumps to files.
- `cargo test` and `cargo lint` both pass when the work is done. While working, run the tests of what you changed, `cargo test world::` for `tests/world.rs`, and the whole of them once at the end.
- Keep `cargo test` quick, since every session waits for it. When it takes over about a minute, or one test over 10 s, find what is slow before adding more: "Tests that stay fast" in the guide has how to time them and what is usually the cause.
- Stage files by name and never throw away changes that are not yours: another session may be working here. `.claude/settings.json` denies the commands that would, `git add -A` and `git reset --hard` among them, and the reads of the owner's sign-in tokens.
- A change a player would notice adds its line under `# Next` in `NOTES.md`, in the player's words, in the commit that makes it. Before a release is tagged, `cargo ship notes TAG` makes the draft that tag's notes: commit it, then tag. It stops if the engine here is not the one the game pins, and says what to do.

## Environment

- Windows 11. The default shell is PowerShell.
- The folder is a git repository on branch `main`.

## Commands

- `cargo test`: every test of the game. `cargo test world::` runs those of `tests/world.rs`.
- `cargo lint`: clippy on the game and its tools with warnings as errors. It enforces the bans that keep game code deterministic.
- `cargo sim run --input "right:40 right+a:20"`: run a script headless. It prints the frames and the hash, and writes the state, the events and the replay in `out/sim`. `--get PATH` prints one field of the end state, `--events all` the events.
- `cargo sim run --input "right:40" --shot end`: the same with a ×2 PNG of the end frame in `out/sim`. `--sheet every:10` puts up to 16 frames on one sheet, and `--pick X,Y` names every draw command that wrote that pixel.
- `cargo play`: the window, to play. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- Saving: when the game first saves, set `const SLOTS: u32 = 3;` and give `fn summary`, so the shipped player opens on a title screen with `Continue`, `New game`, `Load` and `Delete` (the engine's A147, "Save slots and the title screen" in its guide); a signed-in player's slots 1 to 3 are then kept in the cloud too, with no code of the game's (A188, "Saves in the cloud").
- `cargo sim assets` draws every sprite and map on one sheet, `cargo sim sound NAME` writes a sound as a WAV and a picture and `cargo sim sound --page` a page for the owner to hear and judge every sound on, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
- `python ../clanker-engine/scripts/sound_pick.py "a big dog barking once" --animal dog`: an animal's sound, cut from the engine's library of recordings that are free to use and ordered by the ear; `open` gives the owner a page to click each clip and pick one; `take CLIP ASSET` puts one in the game with its credit in `CREDITS.txt`, which `cargo ship` ships. An animal is a recording, never layers or sfxr. The guide's "Sound" has the rest.
