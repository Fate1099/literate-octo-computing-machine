use serde::Deserialize;
use std::error::Error;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct Quiz {
    pub title: String,
    #[serde(default)]
    pub shuffle: bool,
    #[serde(default = "default_true")]
    pub show_explanation: bool,
    pub questions: Vec<Question>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum Question {
    #[serde(rename = "multiple_choice")]
    MultipleChoice {
        text: String,
        choices: Vec<String>,
        answer: usize,
        #[serde(default)]
        explanation: String,
    },
    #[serde(rename = "multiple_select")]
    MultipleSelect {
        text: String,
        choices: Vec<String>,
        answers: Vec<usize>,
        #[serde(default)]
        explanation: String,
    },
    #[serde(rename = "true_false")]
    TrueFalse {
        text: String,
        answer: bool,
        #[serde(default)]
        explanation: String,
    },
    #[serde(rename = "fill_blank")]
    FillBlank {
        text: String,
        answer: String,
        #[serde(default)]
        case_sensitive: bool,
        #[serde(default)]
        explanation: String,
    },
}

fn default_true() -> bool {
    true
}

impl Question {
    pub fn explanation(&self) -> &str {
        match self {
            Question::MultipleChoice { explanation, .. }
            | Question::MultipleSelect { explanation, .. }
            | Question::TrueFalse { explanation, .. }
            | Question::FillBlank { explanation, .. } => explanation,
        }
    }
}

impl Quiz {
    /// Catch out-of-range indices and empty quizzes before the TUI starts,
    /// so AI-generated files fail fast with a clear message.
    pub fn validate(&self) -> Result<(), String> {
        if self.questions.is_empty() {
            return Err("quiz has no questions".into());
        }
        for (i, q) in self.questions.iter().enumerate() {
            let n = i + 1;
            match q {
                Question::MultipleChoice { choices, answer, .. } => {
                    if choices.len() < 2 {
                        return Err(format!("question {n}: needs at least 2 choices"));
                    }
                    if *answer >= choices.len() {
                        return Err(format!(
                            "question {n}: answer index {answer} is out of range (0..{})",
                            choices.len()
                        ));
                    }
                }
                Question::MultipleSelect { choices, answers, .. } => {
                    if choices.len() < 2 {
                        return Err(format!("question {n}: needs at least 2 choices"));
                    }
                    if answers.is_empty() {
                        return Err(format!("question {n}: needs at least one answer"));
                    }
                    for a in answers {
                        if *a >= choices.len() {
                            return Err(format!(
                                "question {n}: answer index {a} is out of range (0..{})",
                                choices.len()
                            ));
                        }
                    }
                }
                Question::TrueFalse { .. } => {}
                Question::FillBlank { answer, .. } => {
                    if answer.trim().is_empty() {
                        return Err(format!("question {n}: answer must not be empty"));
                    }
                }
            }
        }
        Ok(())
    }
}

pub fn load_quiz(path: &Path) -> Result<Quiz, Box<dyn Error>> {
    let content = fs::read_to_string(path)?;
    let quiz: Quiz = serde_yaml_ng::from_str(&content)?;
    Ok(quiz)
}
