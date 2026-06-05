# quizzer

A tiny, single-binary, cross-platform quiz runner. It reads a simple YAML
quiz file and runs an interactive terminal quiz. Zero runtime dependencies.

## Run

```bash
quizzer examples/demo.quiz.yaml
quizzer my.quiz.yaml --no-shuffle
quizzer my.quiz.yaml --validate    # check a file without running it
```

## Build a fully static binary

### Linux (musl)

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
# verify:
ldd target/x86_64-unknown-linux-musl/release/quizzer   # -&gt; &quot;not a dynamic executable&quot;
```

### Windows (MSVC, static CRT)

```powershell
cargo build --release
# .exe needs no vcruntime140.dll thanks to +crt-static and static_vcruntime
```

### Windows, cross-compiled from Linux

```bash
cargo install cargo-xwin
rustup target add x86_64-pc-windows-msvc
cargo xwin build --release --target x86_64-pc-windows-msvc
```

## Generating quizzes with AI

See `PROMPTS.md` — paste the prompt into any LLM with your topic.
