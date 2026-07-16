// Montador 6502 mínimo usado pelo projeto.
//
// Ele não tenta ser um assembler completo. O objetivo é reproduzir, em Rust,
// exatamente a mesma sequência de bytes que o gerador Python original emitia.

use std::collections::HashMap;

#[derive(Debug, Clone)]
enum FixupKind { Absolute, Relative }

#[derive(Debug, Clone)]
struct Fixup { position: usize, label: &'static str, kind: FixupKind }

pub struct Assembler {
    origin: u16,
    pc: u16,
    code: Vec<u8>,
    labels: HashMap<&'static str, u16>,
    fixups: Vec<Fixup>,
}

impl Assembler {
    pub fn new(origin: u16) -> Self {
        Self { origin, pc: origin, code: Vec::new(), labels: HashMap::new(), fixups: Vec::new() }
    }

    pub fn label(&mut self, name: &'static str) {
        self.labels.insert(name, self.pc);
    }

    pub fn emit(&mut self, values: &[u8]) {
        self.code.extend_from_slice(values);
        self.pc = self.pc.wrapping_add(values.len() as u16);
    }

    pub fn imm(&mut self, opcode: u8, value: u8) { self.emit(&[opcode, value]); }
    pub fn zp(&mut self, opcode: u8, address: u16) { self.emit(&[opcode, address as u8]); }
    pub fn absolute(&mut self, opcode: u8, address: u16) {
        self.emit(&[opcode, address as u8, (address >> 8) as u8]);
    }

    pub fn abs_label(&mut self, opcode: u8, label: &'static str) {
        self.emit(&[opcode, 0, 0]);
        self.fixups.push(Fixup { position: self.code.len() - 2, label, kind: FixupKind::Absolute });
    }

    pub fn branch(&mut self, opcode: u8, label: &'static str) {
        self.emit(&[opcode, 0]);
        self.fixups.push(Fixup { position: self.code.len() - 1, label, kind: FixupKind::Relative });
    }

    pub fn code_len(&self) -> usize { self.code.len() }

    pub fn build(mut self) -> Result<Vec<u8>, String> {
        for fixup in &self.fixups {
            let target = *self.labels.get(fixup.label)
                .ok_or_else(|| format!("label não definido: {}", fixup.label))?;
            match fixup.kind {
                FixupKind::Absolute => {
                    self.code[fixup.position] = target as u8;
                    self.code[fixup.position + 1] = (target >> 8) as u8;
                }
                FixupKind::Relative => {
                    let next = self.origin as i32 + fixup.position as i32 + 1;
                    let offset = target as i32 - next;
                    if !(-128..=127).contains(&offset) {
                        return Err(format!("branch fora do alcance para {}: {}", fixup.label, offset));
                    }
                    self.code[fixup.position] = offset as i8 as u8;
                }
            }
        }

        if self.code.len() > 0xFFA {
            return Err(format!("código excede ROM 4K: {} bytes", self.code.len()));
        }

        let mut rom = vec![0xEA; 4096];
        rom[..self.code.len()].copy_from_slice(&self.code);
        let reset = *self.labels.get("Reset").ok_or("label Reset ausente")?;
        for offset in [0xFFAusize, 0xFFC, 0xFFE] {
            rom[offset] = reset as u8;
            rom[offset + 1] = (reset >> 8) as u8;
        }
        Ok(rom)
    }
}
