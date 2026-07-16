# PONG 🎮 Do Bit ao Emulador

Gerador da ROM do **Pong para Atari 2600** escrito **100% em Rust**.

O projeto monta diretamente os opcodes do **6502** e gera uma ROM **Atari 2600 NTSC de 4 KiB**.

---

## ✨ Características

- 🦀 Implementação 100% em Rust
- ⚡ Sem dependências externas
- 📦 Gera uma ROM Atari 2600 (4K NTSC)

---

## 🚀 Executando

```bash
cargo run --release
```

A ROM será gerada em:

```text
build/do_bit_ao_emulador_pong.bin
```

---

## ▶️ Executando no [Atari2600-Rust](https://github.com/sl4ureano/atari2600-rust)

```bash
atari2600-rust build/do_bit_ao_emulador_pong.bin
```

Configuração:

- Cartucho: **4K**
- Vídeo: **NTSC**

---

## 📁 Estrutura

```text
src/
├── main.rs         # Geração da ROM
├── assembler.rs    # Emissor de opcodes e resolução de labels
├── tia.rs          # Registradores TIA/RIOT
├── kernel.rs       # Kernel principal
├── splash.rs       # Tela inicial
├── ai.rs           # IA da CPU
├── physics.rs      # Física da bola
├── audio.rs        # Música e efeitos
├── tables.rs       # Tabelas auxiliares
└── font.rs         # Fonte 3x5
```

---

## 🛠 Como funciona

O projeto possui um pequeno assembler escrito em Rust.

Durante a geração da ROM ele:

1. Emite os opcodes 6502.
2. Registra labels e referências futuras.
3. Resolve todos os endereços.
4. Preenche o restante da ROM com `NOP` (`$EA`).
5. Escreve os vetores **RESET**, **NMI** e **IRQ**.

O resultado é uma ROM Atari 2600 de **4096 bytes** pronta para ser executada em qualquer emulador compatível.

---

## 📜 Licença

Este projeto é distribuído sob a licença MIT.