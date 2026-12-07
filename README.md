# Iron Horse

A small top-down 2D RPG written in Rust with [macroquad](https://github.com/not-fl3/macroquad).

Walk around, pick up items, talk to characters through branching conversations,
and save/load your progress. All graphics are placeholder shapes for now.

## Running

```sh
cargo run            # play
cargo test           # run the tests (also checks the content files for mistakes)
```

On Linux you may need the system graphics/audio dev packages, e.g.
`sudo apt install pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`.

## Controls

| Action                  | Keys                  |
| ----------------------- | --------------------- |
| Move                    | WASD / arrows         |
| Talk / continue         | E, Space or Enter     |
| Pick a dialogue choice  | 1–9                   |
| Leave a conversation    | Esc                   |
| Inventory               | I or Tab              |
| Save / load             | F5 / F9               |

Items are picked up by walking over them. The game saves to `savegame.ron`
in the folder you run it from (it's plain text, so you can read it).

## Adding content (no Rust needed)

Everything in the world is described in `assets/`, and each file has comments
explaining its format:

| File                   | What it defines                                              |
| ---------------------- | ------------------------------------------------------------ |
| `assets/items.ron`     | Kinds of items: name, description, placeholder shape/color.  |
| `assets/world.ron`     | Map size, player start, where characters and items are.      |
| `assets/dialogue.ron`  | Conversations: lines, choices, conditions and effects.       |

Run `cargo test` after editing: it reports typos such as a choice pointing
to a dialogue node or item that doesn't exist.

Dialogue choices can check **conditions** (`HasItem`, `Flag`, `NotFlag`) and
trigger **effects** (`GiveItem`, `TakeItem`, `SetFlag`). Flags are named story
facts (like `"returned_hammer"`) that any conversation can set or check, which
is how characters react to what you've done elsewhere.

## Code layout

| File                    | Responsibility                                                   |
| ----------------------- | ---------------------------------------------------------------- |
| `src/main.rs`           | Loads content, opens the window, runs the main loop.             |
| `src/game.rs`           | `Game` owns everything; its `Mode` (exploring / talking / inventory) decides what input does. |
| `src/config.rs`         | Tunable numbers and colors.                                       |
| `src/content.rs`        | Loads and validates `assets/*.ron`.                               |
| `src/progress.rs`       | What changes as you play (inventory, flags, picked-up items) plus `Condition`/`Effect`. |
| `src/inventory.rs`      | Item counts.                                                      |
| `src/dialogue/`         | Dialogue data model and `Conversation`, which steps through it.  |
| `src/save.rs`           | `SaveData` and reading/writing save files.                        |
| `src/player.rs`         | Player movement and collision.                                    |
| `src/npc.rs`, `src/item.rs`, `src/world.rs` | Characters, items, and the map.               |
| `src/camera.rs`         | Keeps the view centered on the player, inside the map.           |
| `src/graphics.rs`       | **All placeholder art.** Swap in real sprites here.              |
| `src/ui/`               | Dialogue box, inventory panel, HUD (labels, prompts, messages).  |
| `src/input.rs`          | Key bindings → `Actions`.                                         |
| `src/ids.rs`            | Typed ids (`ItemId`, `NpcId`, ...) so different kinds can't be mixed up. |
| `src/geometry.rs`       | `Circle` overlap helpers.                                         |

### Guidelines for extending

- **Logic and drawing stay apart.** `update`-style code takes plain inputs
  (`dt`, bounds, `Actions`) and can be unit-tested; drawing code only reads state.
- **New screen?** Add a `Mode` variant in `game.rs`, an `update_*` method, and a
  case in `draw_interface`.
- **New condition or effect?** Add a variant in `progress.rs` and handle it in
  `Progress::meets` / `Progress::apply`. It's immediately usable from dialogue.
- **New saved state?** Put it in `Progress` (it's saved automatically). If old
  saves can no longer load, bump `SAVE_VERSION` in `save.rs`.
