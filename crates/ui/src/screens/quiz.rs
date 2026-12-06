//! Quiz, one question at a time: multiple choice or Certo/Errado items.

use egui::{RichText, Stroke};
use kg_engine::{Command, Cue, Engine, Mistake, QuizQuestion, QuizSession, QuizStep, TopicId};
use rust_i18n::t;

use super::Actions;
use crate::app::{KnowGiverApp, Screen};
use crate::icons::Icon;
use crate::{i18n, motion, sounds, theme, widgets};

pub fn show(app: &mut KnowGiverApp, ui: &mut egui::Ui) {
    let mut actions = Actions::default();
    let Ok(engine) = &app.engine else {
        return;
    };

    let Some(session) = engine.quiz() else {
        if !engine.mistakes().is_empty() {
            widgets::header(ui, &t!("quiz.title"), &t!("quiz.notebook_hint"));
            egui::ScrollArea::vertical().show(ui, |ui| notebook(ui, engine, &mut actions));
            actions.run(app);
            return;
        }
        if widgets::empty_state(
            ui,
            Icon::Quiz,
            &t!("quiz.title"),
            &t!("quiz.none"),
            Some(&t!("quiz.go_to_plan")),
        ) {
            actions.go_to(Screen::Plan);
        }
        actions.run(app);
        return;
    };

    widgets::header(ui, &t!("quiz.title"), &session.topic_title);
    egui::ScrollArea::vertical().show(ui, |ui| match session.step {
        QuizStep::Loading => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t!("quiz.loading"));
            });
        }
        QuizStep::Question { index, chosen } => {
            if let Some(question) = session.current() {
                question_view(ui, session, question, index, chosen, &mut actions);
            }
        }
        QuizStep::Finished { correct, total } => {
            finished(ui, engine, session, correct, total, &mut actions);
        }
    });
    actions.run(app);
}

fn question_view(
    ui: &mut egui::Ui,
    session: &QuizSession,
    question: &QuizQuestion,
    index: usize,
    chosen: Option<usize>,
    actions: &mut Actions,
) {
    let p = theme::palette(ui.ctx());
    let total = session.questions().len();
    ui.label(
        RichText::new(t!("quiz.progress", n = index + 1, total = total))
            .small()
            .color(p.muted),
    );
    // The bar glides to the next question instead of jumping.
    let fraction = index as f32 / total.max(1) as f32;
    let fraction = if motion::enabled(ui.ctx()) {
        ui.ctx()
            .animate_value_with_time(egui::Id::new("quiz_progress"), fraction, 0.35)
    } else {
        fraction
    };
    ui.add(egui::ProgressBar::new(fraction).desired_height(4.0));
    let answer_id = egui::Id::new(("quiz_answer", index, &question.prompt));
    ui.horizontal(|ui| {
        if question.from_board {
            widgets::chip(ui, &t!("quiz.from_board"), p.accent);
        }
        if session.is_retry(index) {
            widgets::chip(ui, &t!("quiz.retry_badge"), p.warning);
        }
    });
    ui.add_space(8.0);
    crate::code_text::show(ui, &question.prompt, Some(18.0), |ui, text| {
        ui.label(RichText::new(text).size(18.0));
    });
    let true_false = question.is_true_false();
    if true_false {
        widgets::hint(ui, &t!("quiz.judge"));
    }
    ui.add_space(8.0);

    for i in 0..question.options.len() {
        let label = if true_false {
            option_text(question, i)
        } else {
            let letter = char::from(b'A' + (i as u8 % 26));
            format!("{letter})  {}", option_text(question, i))
        };
        let (fill, stroke) = match chosen {
            Some(_) if i == question.correct => (p.success.gamma_multiply(0.15), p.success),
            Some(c) if c == i => (p.danger.gamma_multiply(0.15), p.danger),
            _ => (p.surface, p.border),
        };
        let button = egui::Button::new(RichText::new(label))
            .fill(fill)
            .stroke(Stroke::new(1.0, stroke))
            .wrap()
            .min_size(egui::vec2(ui.available_width(), 40.0));
        let response = ui.add_enabled(
            chosen.is_none() || chosen == Some(i) || i == question.correct,
            button,
        );
        if response.clicked() && chosen.is_none() {
            let cue = if i == question.correct {
                Cue::Correct
            } else {
                Cue::Wrong
            };
            sounds::play(ui.ctx(), cue);
            actions.send(Command::AnswerQuiz(i));
        }
        if chosen.is_some() && i == question.correct {
            motion::pulse(ui, answer_id, response.rect, p.success);
        }
    }

    if let Some(choice) = chosen {
        ui.add_space(8.0);
        let (color, verdict) = if choice == question.correct {
            (p.success, t!("quiz.correct"))
        } else {
            (p.danger, t!("quiz.wrong"))
        };
        let verdict_box = |ui: &mut egui::Ui| {
            widgets::callout(ui, color, |ui| {
                ui.label(RichText::new(verdict).strong().color(color));
                if !question.explanation.is_empty() {
                    crate::code_text::show(ui, &question.explanation, None, |ui, text| {
                        ui.label(text);
                    });
                }
            });
        };
        if choice == question.correct {
            motion::appear(ui, answer_id, verdict_box);
        } else {
            motion::shake(ui, answer_id, verdict_box);
        }
        ui.add_space(8.0);
        let next = if index + 1 < total {
            t!("quiz.next")
        } else {
            t!("quiz.see_result")
        };
        if widgets::primary_button(ui, &next).clicked() {
            actions.send(Command::NextQuestion);
        }
    }
}

/// An option as shown: a true/false item reads in the app's language.
fn option_text(question: &QuizQuestion, index: usize) -> String {
    if question.is_true_false() {
        return match index {
            0 => t!("mock.true_word").into_owned(),
            _ => t!("mock.false_word").into_owned(),
        };
    }
    question.options.get(index).cloned().unwrap_or_default()
}

/// Questions answered wrong, by topic, with the way to try them again.
fn notebook(ui: &mut egui::Ui, engine: &Engine, actions: &mut Actions) {
    let Some(plan) = engine.active_plan() else {
        return;
    };
    ui.label(
        RichText::new(t!("quiz.notebook"))
            .family(theme::heading_family())
            .size(18.0),
    );
    ui.add_space(6.0);
    for (subject, topic) in plan.topics() {
        let mistakes: Vec<&Mistake> = engine
            .mistakes()
            .iter()
            .filter(|m| m.topic_id == topic.id)
            .collect();
        if mistakes.is_empty() {
            continue;
        }
        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(&topic.title).strong());
                    widgets::hint(ui, &subject.name);
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::primary_button(
                        ui,
                        &t!("quiz.retry_mistakes", count = mistakes.len()),
                    )
                    .clicked()
                    {
                        actions.send(Command::RetryMistakes(topic.id));
                    }
                });
            });
            for mistake in mistakes {
                mistake_row(ui, topic.id, mistake, actions);
            }
        });
        ui.add_space(4.0);
    }
    ui.add_space(8.0);
    if ui.button(t!("quiz.go_to_plan")).clicked() {
        actions.go_to(Screen::Plan);
    }
}

/// One missed question: folded to its prompt, open to both answers.
fn mistake_row(ui: &mut egui::Ui, topic: TopicId, mistake: &Mistake, actions: &mut Actions) {
    let p = theme::palette(ui.ctx());
    let q = &mistake.question;
    let prompt: String = q.prompt.split_whitespace().collect::<Vec<_>>().join(" ");
    egui::CollapsingHeader::new(prompt)
        .id_salt(("mistake", topic.0, mistake.id.0))
        .show(ui, |ui| {
            let option = |i: usize| option_text(q, i);
            if mistake.chosen != q.correct {
                ui.label(
                    RichText::new(format!(
                        "{}: {}",
                        t!("quiz.your_answer"),
                        option(mistake.chosen)
                    ))
                    .color(p.danger),
                );
            }
            ui.label(
                RichText::new(format!(
                    "{}: {}",
                    t!("quiz.right_answer"),
                    option(q.correct)
                ))
                .color(p.success),
            );
            if !q.explanation.trim().is_empty() {
                widgets::hint(ui, q.explanation.trim());
            }
            ui.horizontal(|ui| {
                widgets::hint(
                    ui,
                    &t!(
                        "quiz.missed_on",
                        date = i18n::date(mistake.missed_on),
                        count = mistake.misses
                    ),
                );
                if ui.small_button(t!("quiz.remove_mistake")).clicked() {
                    actions.send(Command::DeleteMistake(mistake.id));
                }
            });
        });
}

fn finished(
    ui: &mut egui::Ui,
    engine: &Engine,
    session: &QuizSession,
    correct: u32,
    total: u32,
    actions: &mut Actions,
) {
    let p = theme::palette(ui.ctx());
    let ratio = correct as f32 / total.max(1) as f32;
    let first_prompt = session.questions().first().map(|q| q.prompt.as_str());
    let done_id = egui::Id::new(("quiz_done", session.topic_id, first_prompt, correct, total));
    if motion::first_time(ui.ctx(), done_id) {
        sounds::play(ui.ctx(), Cue::Complete);
        if ratio >= 0.6 {
            motion::celebrate(ui.ctx(), if ratio >= 0.9 { 110 } else { 70 });
        }
    }
    motion::appear(ui, done_id, |ui| {
        widgets::card(ui, |ui| {
            ui.label(
                RichText::new(t!("quiz.score", correct = correct, total = total))
                    .size(28.0)
                    .color(p.accent),
            );
            let message = if ratio >= 0.9 {
                t!("quiz.result.great")
            } else if ratio >= 0.6 {
                t!("quiz.result.good")
            } else {
                t!("quiz.result.keep_going")
            };
            ui.label(message);
            if let Some(net) = session.net_score(correct, total) {
                ui.add_space(4.0);
                widgets::hint(ui, &t!("quiz.net_score", score = net, total = total));
            }
        })
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if widgets::primary_button(ui, &t!("quiz.again")).clicked() {
            actions.send(Command::StartQuiz(session.topic_id));
        }
        let mistakes = engine
            .mistakes()
            .iter()
            .filter(|m| m.topic_id == session.topic_id)
            .count();
        if mistakes > 0
            && ui
                .button(t!("quiz.retry_mistakes", count = mistakes))
                .clicked()
        {
            actions.send(Command::RetryMistakes(session.topic_id));
        }
        if ui.button(t!("quiz.lesson")).clicked() {
            actions.send(Command::CloseQuiz);
            actions.send(Command::StartLesson(session.topic_id));
            actions.go_to(Screen::Lesson);
        }
        if ui.button(t!("quiz.go_to_plan")).clicked() {
            actions.send(Command::CloseQuiz);
            actions.go_to(Screen::Plan);
        }
    });
}
