# `auto_rename`

The `auto_rename` attribute exports `snake_case` names as `camelCase`, so that
they don't each need a [`js_name`](js_name.html). It applies to the fields of a
struct, the methods, getters and setters of an `impl` block, or a function, and
to their parameters:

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

    // `player.addPoints(newPoints)`
    pub fn add_points(&mut self, new_points: u32) {
        self.high_score += new_points;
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
`_fooBar`. A word that starts with a digit joins without a separator, so
`to_2d_array` is exported as `to2dArray`.

Names that aren't `snake_case`, have consecutive underscores (`foo__bar`) or
have non-ASCII characters, and the names of structs, are not changed. Doc
comments are also not changed, so an `@param` tag must use the `camelCase` name.

See also [`auto_rename` for imports](../on-js-imports/auto_rename.html).
