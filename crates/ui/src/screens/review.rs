//! Spaced-repetition reviews: due topics and the review flow.

use chrono::Days;
use egui::{Color32, RichText};
use kg_engine::{Command, Engine, ReviewGrade, ReviewSession, ReviewStep, TopicHandout, TopicId};
use rust_i18n::t;

use super::{Actions, lesson_action};
use crate::app::{KnowGiverApp, Screen};
use crate::icons::Icon;
use crate::{i18n, theme, widgets};

/// Days ahead listed under "coming up".
const UPCOMING_DAYS: u64 = 7;

pub fn show(app: &mut KnowGiverApp, ui: &mut egui::Ui) {
    let mut actions = Actions::default();
    let Ok(engine) = &app.engine else {
        return;
    };
    let state = &mut app.ui;
    widgets::header(ui, &t!("review.title"), &t!("review.subtitle"));

    // The topic's handout beside the questions, to look things up.
    match engine.review() {
        Some(session) => {
            if let Some((topic, handout)) = &state.review_handout {
                if *topic == session.topic_id {
                    egui::Panel::right("review_handout")
                        .resizable(true)
                        .default_size(ui.available_width() * 0.45)
                        .frame(egui::Frame::new().inner_margin(egui::Margin {
                            left: 14,
                            ..Default::default()
                        }))
                        .show(ui, |ui| handout_panel(ui, handout.as_ref()));
                } else {
                    state.review_handout = None;
                }
            }
        }
        None => state.review_handout = None,
    }

    egui::ScrollArea::vertical().show(ui, |ui| {
        if let Some(session) = engine.review() {
            session_view(
                ui,
                engine,
                session,
                &mut state.review_answer,
                &mut state.review_handout,
                &mut actions,
            );
        } else {
            due_list(ui, engine, &mut actions);
        }
    });
    actions.run(app);
}

fn due_list(ui: &mut egui::Ui, engine: &Engine, actions: &mut Actions) {
    let Some(plan) = engine.active_plan() else {
        widgets::hint(ui, &t!("plan.empty"));
        if ui.button(t!("plan.go_to_edital")).clicked() {
            actions.go_to(Screen::Edital);
        }
        return;
    };
    let today = Engine::today();
    let due = plan.due_topics(today);
    if due.is_empty() {
        widgets::card(ui, |ui| {
            ui.label(RichText::new(t!("review.all_done")).strong());
            widgets::hint(ui, &t!("review.all_done_hint"));
        });
    } else {
        ui.label(RichText::new(t!("review.due_today", count = due.len())).strong());
    }
    for (subject, topic) in due {
        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(&topic.title);
                    widgets::hint(ui, &subject.name);
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (label, command) = lesson_action(engine, topic);
                    if ui.button(label).clicked() {
                        actions.send(command);
                        actions.go_to(Screen::Lesson);
                    }
                    if ui.button(t!("plan.quiz")).clicked() {
                        actions.send(Command::StartQuiz(topic.id));
                        actions.go_to(Screen::Quiz);
                    }
                    if widgets::primary_button(ui, &t!("review.start")).clicked() {
                        actions.send(Command::StartReview(topic.id));
                    }
                });
            });
        });
    }

    let horizon = today.checked_add_days(Days::new(UPCOMING_DAYS));
    let mut upcoming: Vec<_> = plan
        .topics()
        .filter(|(_, t)| {
            t.review
                .due
                .is_some_and(|d| d > today && horizon.is_some_and(|h| d <= h))
        })
        .collect();
    upcoming.sort_by_key(|(_, t)| t.review.due);
    if !upcoming.is_empty() {
        ui.add_space(16.0);
        ui.label(RichText::new(t!("review.upcoming")).strong());
        let muted = theme::palette(ui.ctx()).muted;
        for (subject, topic) in upcoming {
            ui.horizontal(|ui| {
                if let Some(due) = topic.review.due {
                    ui.label(RichText::new(i18n::date(due)).small().color(muted));
                }
                ui.label(&topic.title);
                ui.label(RichText::new(&subject.name).small().color(muted));
            });
        }
    }
}

fn session_view(
    ui: &mut egui::Ui,
    engine: &Engine,
    session: &ReviewSession,
    answer: &mut String,
    handout: &mut Option<(TopicId, Option<TopicHandout>)>,
    actions: &mut Actions,
) {
    let p = theme::palette(ui.ctx());
    ui.horizontal(|ui| {
        ui.label(RichText::new(&session.topic_title).strong().size(18.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(t!("common.cancel")).clicked() {
                actions.send(Command::CloseReview);
            }
            let label = if handout.is_some() {
                t!("review.close_handout")
            } else {
                t!("review.open_handout")
            };
            if ui.button(label).clicked() {
                *handout = match handout {
                    Some(_) => None,
                    None => Some((session.topic_id, engine.topic_handout(session.topic_id))),
                };
            }
        });
    });
    widgets::hint(
        ui,
        &t!(
            "review.round",
            n = session.round + 1,
            total = session.rounds()
        ),
    );
    ui.add_space(4.0);

    match &session.step {
        ReviewStep::LoadingQuestion => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t!("review.loading_question"));
            });
        }
        ReviewStep::Answering { question } => {
            question_card(ui, engine, question, actions);
            ui.add(
                egui::TextEdit::multiline(answer)
                    .hint_text(t!("review.answer_hint"))
                    .desired_rows(4)
                    .desired_width(f32::INFINITY),
            );
            ui.horizontal(|ui| {
                let busy = session.listening() || session.transcribing;
                if ui
                    .add_enabled(
                        !busy && !answer.trim().is_empty(),
                        egui::Button::new(t!("review.check")),
                    )
                    .clicked()
                {
                    actions.send(Command::SubmitReviewAnswer(std::mem::take(answer)));
                }
                spoken_answer(ui, engine, session, answer, actions);
            });
            ui.add_space(8.0);
            widgets::hint(ui, &t!("review.self_grade"));
            grade_buttons(ui, None, actions);
        }
        ReviewStep::Grading { question, answer } => {
            widgets::card(ui, |ui| {
                crate::code_text::show(ui, question, Some(17.0), |ui, text| {
                    ui.label(RichText::new(text).size(17.0));
                })
            });
            widgets::hint(ui, answer);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t!("review.grading"));
            });
        }
        ReviewStep::Graded {
            question,
            answer: given,
            feedback,
            suggested,
        } => {
            widgets::card(ui, |ui| {
                crate::code_text::show(ui, question, Some(17.0), |ui, text| {
                    ui.label(RichText::new(text).size(17.0));
                })
            });
            widgets::hint(ui, given);
            let color = match ReviewGrade::from_level(feedback.score) {
                ReviewGrade::Again => p.danger,
                ReviewGrade::Hard => p.warning,
                ReviewGrade::Good | ReviewGrade::Easy => p.success,
            };
            widgets::callout(ui, color, |ui| {
                ui.label(
                    RichText::new(t!("review.score", score = feedback.score))
                        .strong()
                        .color(color),
                );
                ui.label(&feedback.feedback);
            });
            ui.add_space(8.0);
            if session.is_last_round() {
                widgets::hint(ui, &t!("review.confirm_grade"));
            } else {
                if widgets::primary_button(ui, &t!("review.next_question")).clicked() {
                    actions.send(Command::NextReviewQuestion);
                }
                ui.add_space(6.0);
                widgets::hint(ui, &t!("review.finish_early"));
            }
            grade_buttons(ui, Some(*suggested), actions);
        }
    }
}

/// The topic's handout as text: introduction, sections, examples, pitfalls
/// and summary. Its exercises stay out, since they carry their answers.
fn handout_panel(ui: &mut egui::Ui, handout: Option<&TopicHandout>) {
    let Some(handout) = handout else {
        ui.add_space(8.0);
        widgets::hint(ui, &t!("review.no_handout"));
        return;
    };
    egui::ScrollArea::vertical()
        .id_salt("review_handout_text")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(8.0);
            ui.label(RichText::new(&handout.topic).strong().size(17.0));
            widgets::hint(ui, &handout.subject);
            if !handout.introduction.is_empty() {
                ui.add_space(6.0);
                ui.label(&handout.introduction);
            }
            for section in &handout.sections {
                ui.add_space(10.0);
                ui.label(RichText::new(&section.heading).strong());
                for paragraph in &section.paragraphs {
                    ui.label(paragraph);
                }
                if !section.key_points.is_empty() {
                    ui.add_space(4.0);
                    widgets::hint(ui, &t!("handout.label.key_points"));
                    bullets(ui, &section.key_points);
                }
            }
            for (label, items) in [
                (t!("handout.label.examples"), &handout.examples),
                (t!("handout.label.pitfalls"), &handout.pitfalls),
                (t!("handout.label.summary"), &handout.summary),
            ] {
                if !items.is_empty() {
                    ui.add_space(10.0);
                    ui.label(RichText::new(label).strong());
                    bullets(ui, items);
                }
            }
            ui.add_space(8.0);
        });
}

fn bullets(ui: &mut egui::Ui, items: &[String]) {
    for item in items {
        ui.label(format!("• {item}"));
    }
}

/// The question, with a button to hear it again.
fn question_card(ui: &mut egui::Ui, engine: &Engine, question: &str, actions: &mut Actions) {
    widgets::card(ui, |ui| {
        crate::code_text::show(ui, question, Some(17.0), |ui, text| {
            ui.label(RichText::new(text).size(17.0));
        });
        if engine.settings().voice_enabled
            && engine.tts_ready()
            && ui.small_button(t!("review.listen_again")).clicked()
        {
            actions.send(Command::ReadAloud(question.to_owned()));
        }
    });
}

/// Answer out loud: a button that opens the microphone, then sends what
/// was said (after anything typed).
fn spoken_answer(
    ui: &mut egui::Ui,
    engine: &Engine,
    session: &ReviewSession,
    answer: &mut String,
    actions: &mut Actions,
) {
    let p = theme::palette(ui.ctx());
    if session.transcribing {
        ui.spinner();
        ui.label(t!("review.transcribing"));
    } else if session.listening() {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(50));
        let stop = egui::Button::image_and_text(
            Icon::Mic.image(16.0, Color32::WHITE),
            RichText::new(t!("review.stop_speaking")).color(Color32::WHITE),
        )
        .fill(p.danger);
        if ui.add(stop).clicked() {
            actions.send(Command::StopReviewDictation(std::mem::take(answer)));
        }
        let (bar, _) = ui.allocate_exact_size(egui::vec2(80.0, 6.0), egui::Sense::hover());
        ui.painter().rect_filled(bar, 3.0, p.border);
        let mut level = bar;
        level.set_width(bar.width() * session.input_level());
        ui.painter().rect_filled(level, 3.0, p.accent);
    } else {
        let ready = engine.stt_ready();
        let speak = ui
            .add_enabled(
                ready,
                egui::Button::image_and_text(Icon::Mic.image(16.0, p.text), t!("review.speak")),
            )
            .on_disabled_hover_text(t!("review.need_stt"));
        if speak.clicked() {
            actions.send(Command::StartReviewDictation);
        }
    }
}

fn grade_buttons(ui: &mut egui::Ui, suggested: Option<ReviewGrade>, actions: &mut Actions) {
    ui.horizontal(|ui| {
        for grade in ReviewGrade::ALL {
            let label = i18n::grade(grade);
            let clicked = if Some(grade) == suggested {
                widgets::primary_button(ui, &label).clicked()
            } else {
                ui.button(label).clicked()
            };
            if clicked {
                actions.send(Command::GradeReview(grade));
            }
        }
    });
}
