use crate::engine::{AnswerResult, QuizEngine, UserAnswer};
use crate::quiz::Question;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph, Wrap};
use ratatui::Frame;
use std::error::Error;

struct TuiState {
    selected: Vec<usize>,           // multiple_select toggles
    input: String,                  // fill_blank buffer
    feedback: Option<AnswerResult>, // Some => showing feedback screen
    finished: bool,
}

impl TuiState {
    fn new() -> Self {
        Self { selected: Vec::new(), input: String::new(), feedback: None, finished: false }
    }
}

pub fn run(eng: &mut QuizEngine) -> Result<(), Box<dyn Error>> {
    let mut state = TuiState::new();
    ratatui::run(|terminal| {
        loop {
            terminal.draw(|f| render(f, eng, &state))?;
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press && handle_key(key.code, eng, &mut state) {
                    return Ok(());
                }
            }
        }
    })
}

/// Returns true when the application should quit.
fn handle_key(code: KeyCode, eng: &mut QuizEngine, state: &mut TuiState) -> bool {
    if code == KeyCode::Char('q') {
        return true;
    }
    if state.finished {
        return true; // any key exits the results screen
    }

    // Feedback screen: wait for `n` / Enter to continue.
    if state.feedback.is_some() {
        if matches!(code, KeyCode::Char('n') | KeyCode::Enter) {
            state.feedback = None;
            state.selected.clear();
            state.input.clear();
            if !eng.next() {
                state.finished = true;
            }
        }
        return false;
    }

    // Question screen.
    match eng.current_question() {
        Question::MultipleChoice { choices, .. } => {
            if let Some(i) = letter_index(code) {
                if i < choices.len() {
                    state.feedback = Some(eng.answer(UserAnswer::Single(i)));
                }
            }
        }
        Question::MultipleSelect { choices, .. } => match code {
            KeyCode::Enter => {
                state.feedback = Some(eng.answer(UserAnswer::Multiple(state.selected.clone())));
            }
            _ => {
                if let Some(i) = letter_index(code) {
                    if i < choices.len() {
                        match state.selected.iter().position(|&x| x == i) {
                            Some(pos) => {
                                state.selected.remove(pos);
                            }
                            None => state.selected.push(i),
                        }
                    }
                }
            }
        },
        Question::TrueFalse { .. } => match code {
            KeyCode::Char('t') => state.feedback = Some(eng.answer(UserAnswer::Boolean(true))),
            KeyCode::Char('f') => state.feedback = Some(eng.answer(UserAnswer::Boolean(false))),
            _ => {}
        },
        Question::FillBlank { .. } => match code {
            KeyCode::Enter => {
                state.feedback = Some(eng.answer(UserAnswer::Text(state.input.clone())));
            }
            KeyCode::Backspace => {
                state.input.pop();
            }
            KeyCode::Char(c) => state.input.push(c),
            _ => {}
        },
    }
    false
}

fn letter_index(code: KeyCode) -> Option<usize> {
    match code {
        KeyCode::Char(c @ 'a'..='z') => Some((c as u8 - b'a') as usize),
        _ => None,
    }
}

fn render(f: &mut Frame, eng: &QuizEngine, state: &TuiState) {
    let chunks = Layout::vertical([
        Constraint::Length(3), // header
        Constraint::Min(5),    // body
        Constraint::Length(3), // footer
    ])
    .split(f.area());

    // ---- Header ----
    let header = Paragraph::new(format!(
        " {}  —  Question {}/{}",
        eng.quiz.title,
        eng.current + 1,
        eng.total
    ))
    .block(Block::bordered().title("Quizzer"));
    f.render_widget(header, chunks[0]);

    // ---- Results screen ----
    if state.finished {
        let body = Paragraph::new(format!("\n  {}\n\n  Press any key to exit.", eng.score_text()))
            .block(Block::bordered().title("Results"));
        f.render_widget(body, chunks[1]);
        let footer = Paragraph::new(" Press any key to exit").block(Block::bordered());
        f.render_widget(footer, chunks[2]);
        return;
    }

    let q = eng.current_question();

    // ---- Body ----
    let mut lines: Vec<Line> = Vec::new();
    match &state.feedback {
        Some(AnswerResult::Correct) => {
            lines.push(Line::styled(
                "  ✓ Correct!",
                Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
            ));
        }
        Some(AnswerResult::Incorrect(correct)) => {
            lines.push(Line::styled(
                "  ✗ Incorrect.",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ));
            lines.push(Line::from(format!("  Correct answer: {correct}")));
        }
        None => lines.extend(question_lines(q, state)),
    }

    if state.feedback.is_some() && eng.quiz.show_explanation {
        let expl = q.explanation();
        if !expl.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from(format!("  Explanation: {expl}")));
        }
    }

    let body = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .block(Block::bordered());
    f.render_widget(body, chunks[1]);

    // ---- Footer ----
    let footer_text = if state.feedback.is_some() {
        " [n]/[Enter] next  |    [q] quit"
    } else {
        match q {
            Question::MultipleChoice { .. } => " [a-…] select answer   |   [q] quit",
            Question::MultipleSelect { .. } => " [a-…] toggle   |   [Enter] submit   |   [q] quit",
            Question::TrueFalse { .. } => " [t] true   |   [f] false   |   [q] quit",
            Question::FillBlank { .. } => " type answer   |   [Enter] submit   |   [q] quit",
        }
    };
    f.render_widget(Paragraph::new(footer_text).block(Block::bordered()), chunks[2]);
}

fn question_lines<'a>(q: &'a Question, state: &TuiState) -> Vec<Line<'a>> {
    let mut lines = Vec::new();
    match q {
        Question::MultipleChoice { text, choices, .. } => {
            lines.push(Line::from(format!("  {text}")));
            lines.push(Line::from(""));
            for (i, c) in choices.iter().enumerate() {
                lines.push(Line::from(format!("    {}) {c}", (b'a' + i as u8) as char)));
            }
        }
        Question::MultipleSelect { text, choices, .. } => {
            lines.push(Line::from(format!("  {text}  (select all that apply)")));
            lines.push(Line::from(""));
            for (i, c) in choices.iter().enumerate() {
                let mark = if state.selected.contains(&i) { "[x]" } else { "[ ]" };
                lines.push(Line::from(format!("    {mark} {}) {c}", (b'a' + i as u8) as char)));
            }
        }
        Question::TrueFalse { text, .. } => {
            lines.push(Line::from(format!("  {text}")));
            lines.push(Line::from(""));
            lines.push(Line::from("    [t] True     [f] False"));
        }
        Question::FillBlank { text, .. } => {
            lines.push(Line::from(format!("  {text}")));
            lines.push(Line::from(""));
            lines.push(Line::from(format!("    > {}_", state.input)));
        }
    }
    lines
}
