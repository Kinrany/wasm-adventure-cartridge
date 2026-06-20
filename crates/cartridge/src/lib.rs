wit_bindgen::generate!({
    path: "../../console.wit",
    world: "console",
    export_macro_name: "export_impl",
});
use std::cell::RefCell;

#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

thread_local! {
    static GAME_STATE: RefCell<GameState> = RefCell::new(GameState::new());
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum GameBlock {
    Start,
    Forest,
    GameOver,
}

struct GameState {
    current_block: GameBlock,
}

impl GameState {
    fn new() -> Self {
        GameState {
            current_block: GameBlock::Start,
        }
    }

    fn text_for_block(&self) -> String {
        match self.current_block {
            GameBlock::Start => "You wake up in a familiar place.\n\
                 A dense forest stretches before you.\n\
                 What do you do?"
                .to_string(),
            GameBlock::Forest => "You venture deeper into the forest.\n\
                 The trees grow thicker, and strange sounds echo around you.\n\
                 What do you do?"
                .to_string(),
            GameBlock::GameOver => "The End.".to_string(),
        }
    }

    fn choices_for_block(&self) -> Vec<String> {
        match self.current_block {
            GameBlock::Start => vec!["Look around".to_string(), "Walk deeper".to_string()],
            GameBlock::Forest => vec!["Continue exploring".to_string(), "Turn back".to_string()],
            GameBlock::GameOver => vec![],
        }
    }

    fn advance_from_choice(&mut self, choice_id: u32) {
        match self.current_block {
            GameBlock::Start => {
                if choice_id == 1 {
                    self.current_block = GameBlock::GameOver;
                } else {
                    self.current_block = GameBlock::Forest;
                }
            }
            GameBlock::Forest => {
                if choice_id == 0 {
                    self.current_block = GameBlock::GameOver;
                } else {
                    self.current_block = GameBlock::Start;
                }
            }
            GameBlock::GameOver => {}
        }
    }

    fn export_state(&self) -> String {
        format!("{:?}", self.current_block)
    }

    fn import_state(&mut self, data: &str) {
        self.current_block = match data {
            "Forest" => GameBlock::Forest,
            "GameOver" => GameBlock::GameOver,
            _ => GameBlock::Start,
        };
    }
}

pub struct GameImpl;

impl Guest for GameImpl {
    fn save_new() {
        GAME_STATE.with(|gs| {
            *gs.borrow_mut() = GameState::new();
        });
    }

    fn save_export() -> String {
        GAME_STATE.with(|gs| gs.borrow().export_state())
    }

    fn save_import(in_: String) {
        GAME_STATE.with(|gs| {
            gs.borrow_mut().import_state(&in_);
        });
    }

    fn run() -> String {
        GAME_STATE.with(|gs| gs.borrow().text_for_block())
    }

    fn get_choices() -> Vec<String> {
        GAME_STATE.with(|gs| gs.borrow().choices_for_block())
    }

    fn select_choice(choice_id: u32) {
        GAME_STATE.with(|gs| {
            gs.borrow_mut().advance_from_choice(choice_id);
        });
    }
}

// Export the implementation
export_impl!(GameImpl);
