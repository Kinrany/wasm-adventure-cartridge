# Design Notes

 - We only handle input-output between the console (host VM) and the cartridge
   (WASM module). Game state tracking is included in the cartridge and not in
   scope for this project.
 - The cartridge file format is a raw `.wasm` with a custom extension.
 - The game progresses as follows: a block of text and the list of choices are
   displayed, then the cartridge waits for a selection.
 - The console is in charge of driving the cartridge, but the cartridge decides
   whether it's waiting for a selection or printing the text or the choices.

## Features

 - Start new game, save game, load game. Saves are raw bytes.
