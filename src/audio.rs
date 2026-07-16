// Música da splash e atualização dos dois canais de áudio do TIA.

use crate::{assembler::Assembler, tia};

/// Emite as rotinas e dados de áudio.
pub fn emit_audio(asm: &mut Assembler) {
    // Avança a música da tela inicial.
    asm.label("UpdateMusic");
    asm.imm(0xA9, 0x04);
    asm.zp(0x85, tia::AUDC0);
    asm.imm(0xA9, 0x06);
    asm.zp(0x85, tia::AUDC1);
    asm.zp(0xA5, tia::MUSICTICK);
    asm.emit(&[0x18]);
    asm.imm(0x69, 0x01);
    asm.imm(0xC9, 0x0C);
    asm.branch(0x90, "MusicKeepStep");
    asm.imm(0xA9, 0x00);
    asm.zp(0x85, tia::MUSICTICK);
    asm.zp(0xA5, tia::MUSICSTEP);
    asm.emit(&[0x18]);
    asm.imm(0x69, 0x01);
    asm.imm(0x29, 0x0F);
    asm.zp(0x85, tia::MUSICSTEP);
    asm.abs_label(0x4C, "MusicLoad");
    asm.label("MusicKeepStep");
    asm.zp(0x85, tia::MUSICTICK);
    asm.label("MusicLoad");
    asm.emit(&[0xA6, 0x95]);
    asm.abs_label(0xBD, "MelodyFreq");
    asm.zp(0x85, tia::AUDF0);
    asm.abs_label(0xBD, "BassFreq");
    asm.zp(0x85, tia::AUDF1);
    asm.imm(0xA9, 0x07);
    asm.zp(0x85, tia::AUDV0);
    asm.imm(0xA9, 0x03);
    asm.zp(0x85, tia::AUDV1);
    asm.emit(&[0x60]);

}
