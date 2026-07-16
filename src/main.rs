mod assembler;
mod tia;
mod kernel;
mod splash;
mod ai;
mod physics;
mod audio;
mod tables;

use assembler::Assembler;
use std::{fs, path::PathBuf};

const ROM_NAME: &str = "do_bit_ao_emulador_pong.bin";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut asm = Assembler::new(0xF000);

    // A ordem abaixo reproduz a disposição original dos bytes na ROM.
    kernel::emit_reset_and_frame(&mut asm);
    splash::emit_splash_kernel(&mut asm);
    kernel::emit_game_kernel(&mut asm);
    ai::emit_ai(&mut asm);
    physics::emit_physics(&mut asm);
    audio::emit_audio(&mut asm);
    tables::emit_tables(&mut asm);
    splash::emit_splash_tables(&mut asm);

    let code_len = asm.code_len();
    let rom = asm.build().map_err(std::io::Error::other)?;

    let build_dir = PathBuf::from("build");
    if build_dir.exists() { fs::remove_dir_all(&build_dir)?; }
    fs::create_dir_all(&build_dir)?;
    let output = build_dir.join(ROM_NAME);
    fs::write(&output, &rom)?;

    println!("ROM gerada: {}", output.display());
    println!("ROM bytes: {} | code bytes: {}", rom.len(), code_len);
    Ok(())
}
