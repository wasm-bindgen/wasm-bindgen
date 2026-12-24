# `auto_rename`

The `auto_rename` attribute exports `snake_case` names as `camelCase`, so that
they don't each need a [`js_name`](js_name.html). It applies to the fields of a
struct, the methods, getters and setters of an `impl` block, or a function:

```rust
#[wasm_bindgen(auto_rename)]
pub struct Player {
    // `player.highScore`
    pub high_score: u32,

    // An explicit `js_name` is used as it is: `player.lives_left`
    #[wasm_bindgen(js_name = lives_left)]
    pub lives: u32,
}

#[wasm_bindgen(auto_rename)]
impl Player {
    // `player.isAlive`
    #[wasm_bindgen(getter)]
    pub fn is_alive(&self) -> bool {
        self.lives > 0
    }

    // `player.addPoints(points)`
    pub fn add_points(&mut self, points: u32) {
        self.high_score += points;
    }
}

// `newGame()`
#[wasm_bindgen(auto_rename)]
pub fn new_game() {
    // ...
}
```

A struct and its `impl` blocks each need the attribute. It can't be used on
individual fields and methods. The names in `getter = name` and `setter = name`
are also used as they are.

Leading and trailing underscores are kept, so `_foo_bar` is exported as
`_fooBar`. Names that aren't `snake_case` or have non-ASCII characters, and the
names of structs and parameters, are not changed.

See also [`auto_rename` for imports](../on-js-imports/auto_rename.html).
