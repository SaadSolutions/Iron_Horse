# Iron Horse

A 2D game written in Rust with [macroquad](https://github.com/not-fl3/macroquad).

Right now it is a plane with a circle you can move around.

## Running

```sh
cargo run            # play
cargo test           # run the tests
```

On Linux you may need the system graphics/audio dev packages, e.g.
`sudo apt install pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`.

## Controls

| Action | Keys            |
| ------ | --------------- |
| Move   | WASD / arrows   |

## Code layout

| File            | Responsibility                                              |
| --------------- | ----------------------------------------------------------- |
| `src/main.rs`   | Window setup and the main loop. Nothing else.               |
| `src/game.rs`   | `Game` owns all objects and calls their `update` / `draw`.  |
| `src/world.rs`  | The plane: its bounds and the background grid.              |
| `src/player.rs` | The player circle: movement and staying inside the plane.   |
| `src/input.rs`  | Turns key presses into a `PlayerInput` (what the player wants). |
| `src/config.rs` | Every tunable value (sizes, speeds, colors) in one place.   |

### Adding something new

1. Create a module (e.g. `src/enemy.rs`) with a struct that has `update` and `draw` methods.
2. Register it with `mod enemy;` in `main.rs`.
3. Store it in `Game` and call its `update` / `draw` from `Game::update` / `Game::draw`.
4. Put its tunable numbers in `config.rs`.

Keep logic (`update`) separate from rendering (`draw`), and pass in what it needs
(like `dt` and bounds) rather than reading global state, so it can be unit-tested
the way `player.rs` and `input.rs` are.
