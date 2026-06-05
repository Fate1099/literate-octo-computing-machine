use crate::quiz::{Question, Quiz};
use rand::seq::SliceRandom;

pub struct QuizEngine {
    pub quiz: Quiz,
    order: Vec<usize>, // shuffled indices into quiz.questions
    pub current: usize, // position within `order`
    pub score: usize,
    pub total: usize,
}

#[derive(Clone)]
pub enum UserAnswer {
    Single(usize),
    Multiple(Vec<usize>),
    Boolean(bool),
    Text(String),
}

pub enum AnswerResult {
    Correct,
    Incorrect(String), // human-readable correct answer
}

impl AnswerResult {
    pub fn is_correct(&self) -> bool {
        matches!(self, AnswerResult::Correct)
    }
}

impl QuizEngine {
    pub fn new(quiz: Quiz, shuffle: bool) -> Self {
        let total = quiz.questions.len();
        let mut order: Vec<usize> = (0..total).collect();
        if shuffle && quiz.shuffle {
            order.shuffle(&mut rand::thread_rng());
        }
        Self { quiz, order, current: 0, score: 0, total }
    }

    pub fn current_question(&self) -> &Question {
        &self.quiz.questions[self.order[self.current]]
    }

    pub fn answer(&mut self, given: UserAnswer) -> AnswerResult {
        let result = match self.current_question() {
            Question::MultipleChoice { answer, choices, .. } => match given {
                UserAnswer::Single(i) if i == *answer => AnswerResult::Correct,
                _ => AnswerResult::Incorrect(choices[*answer].clone()),
            },
            Question::MultipleSelect { answers, choices, .. } => {
                let correct = {
                    let mut c = answers.clone();
                    c.sort_unstable();
                    c
                };
                match given {
                    UserAnswer::Multiple(mut picked) => {
                        picked.sort_unstable();
                        picked.dedup();
                        if picked == correct {
                            AnswerResult::Correct
                        } else {
                            AnswerResult::Incorrect(join_choices(choices, answers))
                        }
                    }
                    _ => AnswerResult::Incorrect(join_choices(choices, answers)),
                }
            }
            Question::TrueFalse { answer, .. } => match given {
                UserAnswer::Boolean(b) if b == *answer => AnswerResult::Correct,
                _ => AnswerResult::Incorrect(answer.to_string()),
            },
            Question::FillBlank { answer, case_sensitive, .. } => {
                let ok = match &given {
                    UserAnswer::Text(t) if *case_sensitive => t.trim() == answer.trim(),
                    UserAnswer::Text(t) => t.trim().eq_ignore_ascii_case(answer.trim()),
                    _ => false,
                };
                if ok {
                    AnswerResult::Correct
                } else {
                    AnswerResult::Incorrect(answer.clone())
                }
            }
        };

        if result.is_correct() {
            self.score += 1;
        }
        result
    }

    /// Advance to the next question. Returns false when the quiz is over.
    pub fn next(&mut self) -> bool {
        self.current += 1;
        self.current < self.total
    }

    pub fn score_text(&self) -> String {
        let pct = if self.total == 0 {
            0.0
        } else {
            self.score as f64 / self.total as f64 * 100.0
        };
        format!("Score: {}/{} ({pct:.0}%)", self.score, self.total)
    }
}

fn join_choices(choices: &[String], idxs: &[usize]) -> String {
    idxs.iter()
        .filter_map(|&i| choices.get(i))
        .cloned()
        .collect::<Vec<_>>()
        .join(", ")
}
