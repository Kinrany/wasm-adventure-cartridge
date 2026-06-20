mod game;

use self::game::Game;

wit_bindgen::generate!({
    path: "../../cartridge.wit",
    world: "console",
    export_macro_name: "export",
});

#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

// Export the implementation
export!(Game);
