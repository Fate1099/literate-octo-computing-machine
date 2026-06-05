mod quiz;
mod engine;
mod tui;

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;

/// Run interactive quizzes from a YAML file.
#[derive(Parser)]
#[command(name = "quizzer", version, about)]
struct Cli {
    /// Path to the .quiz.yaml file.
    quiz_file: PathBuf,

    /// Do not shuffle questions (overrides the file's `shuffle` setting).
    #[arg(long)]
    no_shuffle: bool,

    /// Validate the quiz file and exit without running.
    #[arg(long)]
    validate: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let quiz = match quiz::load_quiz(&cli.quiz_file) {
        Ok(q) => q,
        Err(e) => {
            eprintln!("error: could not load '{}': {e}", cli.quiz_file.display());
            return ExitCode::FAILURE;
        }
    };

    if let Err(e) = quiz.validate() {
        eprintln!("error: invalid quiz file: {e}");
        return ExitCode::FAILURE;
    }

    if cli.validate {
        println!(
            "ok: '{}' is valid ({} questions).",
            cli.quiz_file.display(),
            quiz.questions.len()
        );
        return ExitCode::SUCCESS;
    }

    let mut eng = engine::QuizEngine::new(quiz, !cli.no_shuffle);

    if let Err(e) = tui::run(&mut eng) {
        eprintln!("error: {e}");
        return ExitCode::FAILURE;
    }

    // Print the final score to stdout as well, so it survives after the TUI closes.
    println!("{}", eng.score_text());
    ExitCode::SUCCESS
}
