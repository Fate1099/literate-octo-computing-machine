# quizzer

A tiny, single-binary, cross-platform quiz runner.
Reads a simple YAML quiz file and runs an interactive terminal quiz.
Zero runtime dependencies.

## Usage

```bash
quizzer examples/demo.quiz.yaml
quizzer my.quiz.yaml --no-shuffle
quizzer my.quiz.yaml --validate
```

### CLI options

| Flag | Description |
|------|-------------|
| `quiz_file` | Path to the `.quiz.yaml` file (required) |
| `--no-shuffle` | Do not shuffle questions (overrides the file's `shuffle` setting) |
| `--validate` | Check the quiz file for errors and exit without running |

### Controls during the quiz

| Key | Action |
|-----|--------|
| `a`–`d` | Select an answer (multiple choice) or toggle a choice (multiple select) |
| `t` / `f` | True / False |
| `Enter` | Submit answer (multiple select / fill-in-the-blank) or go to next question (feedback screen) |
| `n` | Next question (feedback screen) |
| `q` | Quit |

## Quiz file format

The quiz description language is a flat YAML file designed to be easy for both humans and AI to write.

```yaml
title: "General Knowledge"
shuffle: true
show_explanation: true

questions:
  - type: multiple_choice
    text: "What is the capital of France?"
    choices:
      - "London"
      - "Paris"
      - "Berlin"
      - "Madrid"
    answer: 1
    explanation: "Paris is the capital and most populous city of France."

  - type: multiple_select
    text: "Which of these are programming languages?"
    choices:
      - "Python"
      - "HTML"
      - "Rust"
      - "TCP/IP"
    answers: [0, 2]
    explanation: "HTML is a markup language; TCP/IP is a protocol suite."

  - type: true_false
    text: "The Earth is flat."
    answer: false
    explanation: "The Earth is an oblate spheroid."

  - type: fill_blank
    text: "The chemical symbol for water is ___."
    answer: "H2O"
    explanation: "Water is two hydrogen atoms and one oxygen atom."
```

### Question types

| Type | Answer field | Description |
|------|-------------|-------------|
| `multiple_choice` | `answer: <int>` | One correct choice (0-based index) |
| `multiple_select` | `answers: [<int>, ...]` | One or more correct choices (0-based indices) |
| `true_false` | `answer: true/false` | Boolean statement |
| `fill_blank` | `answer: "<string>"` | Free-text answer (`case_sensitive: true` to enable case matching) |

All types accept an optional `explanation` string shown after answering.

## Generating quizzes with AI

See [`PROMPTS.md`](PROMPTS.md) — paste the prompt into any LLM with your topic and it will output a valid `.quiz.yaml` file.

## Building

### Prerequisites

- Rust toolchain: <https://rustup.rs>

### Native build (your current OS)

```bash
cargo build --release
```

The binary appears at `target/release/quizzer` (Linux) or `target/release/quizzer.exe` (Windows).

### Static Linux binary (x86_64, musl)

Produces a fully static ELF binary with zero dynamic dependencies. Runs on any Linux x86_64 system.

```bash
# One-time setup
rustup target add x86_64-unknown-linux-musl

# Build
cargo build --release --target x86_64-unknown-linux-musl

# Verify it is static
ldd target/x86_64-unknown-linux-musl/release/quizzer
# expected output: "not a dynamic executable"
```

### Static Windows binary (cross-compiled from Linux, MinGW/GNU)

Produces a self-contained `.exe` that needs no DLLs. Uses the `x86_64-pc-windows-gnu` target.

#### One-time setup

```bash
# Add the Rust target
rustup target add x86_64-pc-windows-gnu
```

Install the MinGW-w64 cross-compiler toolchain. The package names differ by distro:

**Debian / Ubuntu:**

```bash
sudo apt install mingw-w64
```

**Fedora:**

```bash
sudo dnf install mingw64-gcc mingw64-binutils
```

**Arch Linux:**

```bash
sudo pacman -S mingw-w64
```

**openSUSE Leap 15.6:**

The MinGW binutils package (`mingw64-cross-binutils`, which provides `dlltool`) is not in the official Leap repos. You need the `windows:mingw:win64` OBS repository:

```bash
sudo zypper addrepo https://download.opensuse.org/repositories/windows:mingw:win64/openSUSE_Leap_15.6/windows:mingw:win64.repo
sudo zypper refresh
sudo zypper install mingw64-cross-binutils mingw64-gcc
```

**openSUSE Tumbleweed:**

```bash
sudo zypper install mingw64-cross-binutils mingw64-gcc
```

#### Configure

Add to `.cargo/config.toml`:

```toml
[target.x86_64-pc-windows-gnu]
linker = "x86_64-w64-mingw32-gcc"
rustflags = ["-C", "target-feature=+crt-static"]
```

The `+crt-static` flag statically links the MinGW C runtime so the `.exe` does not depend on any DLLs at runtime.

#### Build

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

#### Verify

```bash
file target/x86_64-pc-windows-gnu/release/quizzer.exe
# expected: PE32+ executable (console) x86-64, for MS Windows
```

Copy the `.exe` to any Windows machine and run it — no redistributables needed.

### Alternative: MSVC target via cargo-xwin

If you prefer the native MSVC ABI (or MinGW is causing issues), `cargo-xwin` downloads the Windows SDK and MSVC CRT automatically — no system packages required:

```bash
cargo install cargo-xwin
rustup target add x86_64-pc-windows-msvc
cargo xwin build --release --target x86_64-pc-windows-msvc
```

The resulting `.exe` is also fully static thanks to `+crt-static` in `.cargo/config.toml` and the `static_vcruntime` build dependency.

## Full `.cargo/config.toml` reference

```toml
# ── Linux static (musl) ──
[target.x86_64-unknown-linux-musl]
linker = "rust-lld"

# ── Windows static (MinGW/GNU) ──
[target.x86_64-pc-windows-gnu]
linker = "x86_64-w64-mingw32-gcc"
rustflags = ["-C", "target-feature=+crt-static"]

# ── Windows static (MSVC) ──
# Used with: cargo xwin build --target x86_64-pc-windows-msvc
[target.'cfg(all(windows, target_env = "msvc"))']
rustflags = ["-C", "target-feature=+crt-static"]
```

## Build targets summary

| Target | Command | Output | Notes |
|--------|---------|--------|-------|
| Linux x86_64 (static) | `cargo build --release --target x86_64-unknown-linux-musl` | `quizzer` (~2–3 MB) | Needs `musl-tools` / `musl` package |
| Windows x86_64 (static, GNU) | `cargo build --release --target x86_64-pc-windows-gnu` | `quizzer.exe` (~2–4 MB) | Needs MinGW-w64 cross-compiler |
| Windows x86_64 (static, MSVC) | `cargo xwin build --release --target x86_64-pc-windows-msvc` | `quizzer.exe` (~2–4 MB) | Needs `cargo-xwin`, no system packages |
| Native (any OS) | `cargo build --release` | `quizzer` / `quizzer.exe` | Dynamically linked to host libc |

## License

MIT

---
