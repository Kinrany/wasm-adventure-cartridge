use std::io::{self, Write};

use anyhow::{Context, Result};
use wasm_adventure_console_wit::Console;
use wasmtime::{
    Config, Engine, Store,
    component::{Component, Linker},
};

fn main() -> Result<()> {
    // Load the cartridge component
    let cartridge_path = std::env::args_os()
        .nth(1)
        .context("expected cartridge path")?;
    let cartridge_bytes = std::fs::read(cartridge_path)?;

    // Create engine with component model
    let mut config = Config::new();
    config.wasm_component_model(true);
    let engine = Engine::new(&config)?;

    // Create component and instance
    let component = Component::new(&engine, &cartridge_bytes)?;
    let mut store = Store::new(&engine, ());
    let instance = Console::instantiate(&mut store, &component, &create_linker(&engine)?)?;

    // Game loop
    println!("=== Adventure Game ===\n");

    // Initialize new game
    instance.call_save_new(&mut store)?;

    loop {
        // Run to next choice point
        let text = instance.call_run(&mut store)?;
        println!("{}\n", text);

        // Get available choices
        let choices = instance.call_get_choices(&mut store)?;

        if choices.is_empty() {
            println!("Game Over!");
            break;
        }

        // Display choices
        for (idx, choice) in choices.iter().enumerate() {
            println!("{}. {}", idx, choice);
        }

        // Get user input
        print!("\nYour choice (0-{}): ", choices.len() - 1);
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        let choice_idx = input.trim().parse::<u32>()?;

        if choice_idx as usize >= choices.len() {
            println!("Invalid choice!");
            continue;
        }

        // Make the choice
        instance.call_select_choice(&mut store, choice_idx)?;
        println!();
    }

    Ok(())
}

fn create_linker(engine: &Engine) -> Result<Linker<()>> {
    let linker = Linker::new(engine);
    Ok(linker)
}
