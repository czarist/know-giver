//! Tutor tasks: plan generation, lessons, quizzes and review grading.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::AiError;
use crate::client::{ChatMessage, ChatRequest, Client, Role};
use crate::config::PromptLanguage;
use crate::config::Task;
use crate::prompts::{self, fill};

/// Longest tutor answer, in words. Voice answers must stay short.
const TUTOR_MAX_WORDS: &str = "120";

/// What the student told us about their preparation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanPrefs {
    pub weeks: u32,
    pub hours_per_week: u32,
    /// Role (cargo) to focus on when the edital covers several.
    pub role: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TopicDraft {
    pub title: String,
    #[serde(default)]
    pub difficulty: String,
    #[serde(default = "first_week")]
    pub week: u32,
}

fn first_week() -> u32 {
    1
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SubjectDraft {
    pub name: String,
    #[serde(default)]
    pub topics: Vec<TopicDraft>,
}

/// Plan as returned by the model, before validation.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PlanDraft {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub exam: String,
    #[serde(default)]
    pub subjects: Vec<SubjectDraft>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct QuestionDraft {
    pub prompt: String,
    /// Empty for a true/false item.
    #[serde(default)]
    pub options: Vec<String>,
    pub correct: usize,
    #[serde(default)]
    pub explanation: String,
}

#[derive(Deserialize)]
struct QuizDraft {
    questions: Vec<QuestionDraft>,
}

#[derive(Deserialize)]
struct ReviewQuestionDraft {
    question: String,
}

/// Correction of a review answer.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReviewFeedback {
    /// 0..=5, see `prompts/review_eval.md`.
    pub score: u8,
    pub feedback: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Default)]
pub struct SectionDraft {
    #[serde(default)]
    pub heading: String,
    #[serde(default)]
    pub paragraphs: Vec<String>,
    #[serde(default)]
    pub key_points: Vec<String>,
    /// A Wikipedia article whose picture helps; may be empty.
    #[serde(default)]
    pub image: String,
}

/// A written lesson (apostila) for one topic, before validation.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Default)]
pub struct HandoutDraft {
    #[serde(default)]
    pub introduction: String,
    #[serde(default)]
    pub sections: Vec<SectionDraft>,
    #[serde(default)]
    pub examples: Vec<String>,
    #[serde(default)]
    pub pitfalls: Vec<String>,
    #[serde(default)]
    pub summary: Vec<String>,
    #[serde(default)]
    pub exercises: Vec<QuestionDraft>,
}

/// Markers of whiteboard lines at the end of a tutor answer. The first ones
/// hold several points separated by `|`; matched in any case.
const BOARD_MARKERS: [&str; 3] = ["QUADRO:", "FORMULA:", "DIAGRAMA:"];
/// Markers whose whole line is one board entry (tables, timelines...).
/// Matched in capitals only, so speech such as "Exemplo: imagine..." is
/// never taken for the board.
const BOARD_BLOCK_MARKERS: [&str; 7] = [
    "IMAGEM:",
    "TABELA:",
    "LINHA DO TEMPO:",
    "MAPA:",
    "DESTAQUE:",
    "EXEMPLO:",
    CODE_MARKER,
];
/// A short piece of code for the board; its lines are separated by a
/// literal `\n`, since every board entry is one line of the answer.
const CODE_MARKER: &str = "CODIGO:";
/// A Markdown code fence. Code in one never reaches the voice: it goes to
/// the board as a [`CODE_MARKER`] entry.
const CODE_FENCE: &str = "```";
/// Longest whiteboard point kept, in characters.
const BOARD_POINT_CHARS: usize = 90;
/// Longest single-entry board line kept, in characters.
const BOARD_BLOCK_CHARS: usize = 320;
/// Longest piece of code kept for the board, in characters.
const BOARD_CODE_CHARS: usize = 600;

/// Lesson-progress lines: the lesson plan, moving to a step, and the end.
/// Never spoken nor shown on the board. Matched in capitals only.
const OUTLINE_MARKER: &str = "ROTEIRO:";
const STEP_MARKER: &str = "ETAPA:";
const END_MARKER: &str = "FIM";
/// Something the tutor noticed about how the student learns, kept in their
/// notes for future lessons. Never spoken nor shown.
const NOTE_MARKER: &str = "PREFERENCIA:";
/// Longest note kept, in characters.
const NOTE_CHARS: usize = 200;
/// Steps kept from the tutor's lesson plan, and their longest length.
const OUTLINE_STEPS: usize = 5;
const OUTLINE_STEP_CHARS: usize = 60;

/// True for a line about the lesson's progress rather than speech.
fn progress_line(line: &str) -> bool {
    line.starts_with(OUTLINE_MARKER)
        || line.starts_with(NOTE_MARKER)
        || line.starts_with(STEP_MARKER)
        || line.starts_with(END_MARKER)
}

/// A board entry for a piece of code (lines separated by a literal `\n`),
/// kept as written: indentation and a final dot matter in code.
fn code_entry(code: &str) -> Option<String> {
    let code = code.trim_matches(|c: char| c == '`' || c.is_whitespace());
    let code = code.trim_start_matches("\\n").trim_end_matches("\\n");
    (!code.trim().is_empty()).then(|| {
        let code: String = code.chars().take(BOARD_CODE_CHARS).collect();
        format!("{CODE_MARKER} {code}")
    })
}

/// Where speech starts again after code written in the middle of a line
/// ("CODIGO: f(x);\n} Repare: ..."): in the code's last line, a space after
/// `}`, `;` or `)` followed by a capitalized word or by CJK text. `None`
/// while the rest still looks like code.
fn code_end(code: &str) -> Option<usize> {
    let start = code.rfind("\\n").map_or(0, |at| at + 2);
    let last = &code[start..];
    let mut previous = None;
    let mut chars = last.char_indices().peekable();
    while let Some((_, ch)) = chars.next() {
        if !ch.is_whitespace() {
            previous = Some(ch);
            continue;
        }
        if !matches!(previous, Some('}' | ';' | ')')) {
            continue;
        }
        while chars.peek().is_some_and(|(_, c)| c.is_whitespace()) {
            chars.next();
        }
        let &(at, first) = chars.peek()?;
        let cjk = first.is_alphabetic() && !first.is_lowercase() && !first.is_uppercase();
        let word = first.is_uppercase()
            && last[at + first.len_utf8()..]
                .chars()
                .next()
                .is_some_and(char::is_lowercase);
        if cjk || word {
            return Some(start + at);
        }
        previous = None;
    }
    None
}

/// Speech written before a `CODIGO:` in the middle of a line, without the
/// "EXEMPLO" models put in front of it.
fn before_code(text: &str) -> &str {
    let text = text.trim_end().trim_end_matches('*').trim_end();
    text.strip_suffix("EXEMPLO:")
        .or_else(|| text.strip_suffix("EXEMPLO"))
        .unwrap_or(text)
        .trim_end()
}

/// The step of a line that is only a step marker, in any case and with or
/// without the colon ("Etapa: 3", "ETAPA 3", "**ETAPA: 3**"). A sentence
/// that starts with the word ("Etapa 3 é sobre...") is not one.
fn step_alone(line: &str) -> Option<usize> {
    let word = STEP_MARKER.trim_end_matches(':');
    let head = line.get(..word.len())?;
    if !head.eq_ignore_ascii_case(word) {
        return None;
    }
    let rest = line[word.len()..].trim_start_matches([':', ' ', '*']);
    let digits = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    let tail = rest[digits..].trim_matches(|c: char| c.is_whitespace() || matches!(c, '.' | '*'));
    if digits == 0 || !tail.is_empty() {
        return None;
    }
    rest[..digits].parse().ok().filter(|n| *n >= 1)
}

/// The step a tutor said it is moving to when it forgot the `ETAPA:` line
/// ("Vamos à etapa 3", "Moving on to step 2"), so the lesson bar follows
/// what the student hears. Only phrases about moving on count.
pub fn spoken_step(speech: &str) -> Option<usize> {
    const WORDS: [&str; 3] = ["etapa ", "step ", "parte "];
    const MOVING: [&str; 12] = [
        "vamos",
        "passamos",
        "passando",
        "seguimos",
        "avançamos",
        "partimos",
        "agora",
        "indo",
        "próxima",
        "move on",
        "moving on",
        "on to",
    ];
    let lower = speech.to_lowercase();
    let mut found = None;
    for word in WORDS {
        for (at, _) in lower.match_indices(word) {
            let after = &lower[at + word.len()..];
            let digits = after
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(after.len());
            let Ok(n) = after[..digits].parse::<usize>() else {
                continue;
            };
            let before: String = lower[..at]
                .chars()
                .rev()
                .take(24)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            if n >= 1 && MOVING.iter().any(|m| before.contains(m)) {
                found = found.max(Some(n));
            }
        }
    }
    found
}

/// The board marker a line starts with, if any.
fn board_marker(line: &str) -> Option<&'static str> {
    BOARD_MARKERS
        .into_iter()
        .find(|marker| {
            line.get(..marker.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(marker))
        })
        .or_else(|| {
            BOARD_BLOCK_MARKERS
                .into_iter()
                .find(|marker| line.starts_with(marker))
        })
}

/// A tutor answer: what is spoken, the key points for the whiteboard, and
/// where the lesson is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TutorReply {
    pub speech: String,
    pub board: Vec<String>,
    /// The lesson plan, when the tutor wrote one (its first answer).
    pub outline: Vec<String>,
    /// The step the lesson moved to, 1-based, when it moved.
    pub step: Option<usize>,
    /// The tutor closed the lesson.
    pub finished: bool,
    /// What the tutor noticed about how the student learns, for their notes.
    pub notes: Vec<String>,
    /// The answer as the chat shows it: the speech with its code in place.
    pub shown: Vec<ShownPart>,
}

/// A piece of a tutor answer in the chat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShownPart {
    /// Spoken text.
    Speech(String),
    /// Code, shown formatted and never spoken; lines separated by `\n`.
    Code(String),
}

impl TutorReply {
    /// The answer as the chat shows it, code in Markdown fences; `speech`
    /// cleans each spoken part.
    pub fn shown_text(&self, speech: impl Fn(&str) -> String) -> String {
        if self.shown.is_empty() {
            return speech(&self.speech);
        }
        self.shown
            .iter()
            .map(|part| match part {
                ShownPart::Speech(text) => speech(text.trim()),
                ShownPart::Code(code) => format!("{CODE_FENCE}\n{code}\n{CODE_FENCE}"),
            })
            .filter(|part| !part.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Splits the "QUADRO: a | b" line off the end of the model's answer.
    pub fn parse(text: &str) -> Self {
        let mut speech: Vec<&str> = Vec::new();
        let mut shown: Vec<ShownPart> = Vec::new();
        let say = |shown: &mut Vec<ShownPart>, text: &str| match shown.last_mut() {
            Some(ShownPart::Speech(last)) => {
                last.push('\n');
                last.push_str(text);
            }
            _ => shown.push(ShownPart::Speech(text.to_owned())),
        };
        let show_code = |shown: &mut Vec<ShownPart>, entry: &str| {
            if let Some(code) = entry.strip_prefix(CODE_MARKER) {
                shown.push(ShownPart::Code(code.trim_start().replace("\\n", "\n")));
            }
        };
        let mut board = Vec::new();
        let mut outline = Vec::new();
        let mut step = None;
        let mut finished = false;
        let mut notes = Vec::new();
        // Lines of a Markdown code block, while inside one.
        let mut fence: Option<Vec<&str>> = None;
        for line in text.lines() {
            if line.trim_start().starts_with(CODE_FENCE) {
                match fence.take() {
                    Some(code) => {
                        if let Some(entry) = code_entry(&code.join("\\n")) {
                            show_code(&mut shown, &entry);
                            board.push(entry);
                        }
                    }
                    None => fence = Some(Vec::new()),
                }
                continue;
            }
            if let Some(code) = fence.as_mut() {
                code.push(line.trim_end());
                continue;
            }
            let clean = line.trim().trim_matches('*').trim();
            // Code, at the start of the line or in the middle of speech
            // ("... vêm primeiro. EXEMPLO CODIGO: try {\n...} Repare: ...").
            let code_at = clean
                .find(CODE_MARKER)
                .filter(|&at| at == 0 || (board_marker(clean).is_none() && !progress_line(clean)));
            if let Some(at) = code_at {
                let before = before_code(&clean[..at]);
                if !before.is_empty() {
                    speech.push(before);
                    say(&mut shown, before);
                }
                let rest = &clean[at + CODE_MARKER.len()..];
                let end = code_end(rest).unwrap_or(rest.len());
                if let Some(entry) = code_entry(&rest[..end]) {
                    show_code(&mut shown, &entry);
                    board.push(entry);
                }
                let after = rest[end..].trim();
                if !after.is_empty() {
                    speech.push(after);
                    say(&mut shown, after);
                }
                continue;
            }
            if let Some(rest) = clean.strip_prefix(NOTE_MARKER) {
                let note: String = rest.trim().chars().take(NOTE_CHARS).collect();
                if !note.is_empty() {
                    notes.push(note);
                }
                continue;
            }
            if let Some(rest) = clean.strip_prefix(OUTLINE_MARKER) {
                outline = rest
                    .split('|')
                    .map(|s| s.trim().trim_end_matches('.').trim())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.chars().take(OUTLINE_STEP_CHARS).collect::<String>())
                    .take(OUTLINE_STEPS)
                    .collect();
                continue;
            }
            if let Some(rest) = clean.strip_prefix(STEP_MARKER) {
                step = rest
                    .trim()
                    .trim_matches(|c: char| !c.is_ascii_digit())
                    .parse::<usize>()
                    .ok()
                    .filter(|n| *n >= 1);
                continue;
            }
            // Models also write "Etapa: 3" or "ETAPA 3" alone on a line.
            if let Some(n) = step_alone(clean) {
                step = Some(n);
                continue;
            }
            // Or put the marker at the end of a sentence.
            if let Some(at) = line.rfind(STEP_MARKER)
                && let Some(n) = step_alone(&line[at..])
            {
                step = Some(n);
                if !line[..at].trim().is_empty() {
                    speech.push(&line[..at]);
                    say(&mut shown, &line[..at]);
                }
                continue;
            }
            if clean.trim_end_matches(['.', '!']) == END_MARKER {
                finished = true;
                continue;
            }
            let marker = board_marker(clean);
            if let Some(marker) = marker
                && BOARD_BLOCK_MARKERS.contains(&marker)
            {
                let body = clean[marker.len()..]
                    .trim_matches(|c: char| c == '*' || c.is_whitespace())
                    .trim_end_matches('.');
                if !body.is_empty() {
                    let body: String = body.chars().take(BOARD_BLOCK_CHARS).collect();
                    board.push(format!("{marker} {body}"));
                }
            } else if let Some(marker) = marker {
                let points = clean[marker.len()..]
                    .split('|')
                    .map(|p| {
                        p.trim_matches(|c: char| c == '*' || c.is_whitespace())
                            .trim_end_matches('.')
                            .trim()
                    })
                    .filter(|p| !p.is_empty())
                    .map(|p| {
                        let point: String = p.chars().take(BOARD_POINT_CHARS).collect();
                        if marker == "QUADRO:" {
                            point
                        } else {
                            format!("{marker} {point}")
                        }
                    })
                    .take(3);
                board.extend(points);
            } else {
                speech.push(line);
                say(&mut shown, line);
            }
        }
        // A block the answer never closed still belongs on the board.
        if let Some(code) = fence
            && let Some(entry) = code_entry(&code.join("\\n"))
        {
            show_code(&mut shown, &entry);
            board.push(entry);
        }
        Self {
            speech: speech.join("\n").trim().to_owned(),
            board,
            outline,
            step,
            finished,
            notes,
            shown,
        }
    }
}

/// How long and deep a lesson goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LessonLength {
    /// The essentials, one short check per step.
    Quick,
    #[default]
    Normal,
    /// Every handout section, with examples and more checks.
    Full,
}

impl LessonLength {
    pub const ALL: [Self; 3] = [Self::Quick, Self::Normal, Self::Full];

    /// Most steps in a plan built from a handout; sections are grouped to fit.
    pub fn max_steps(self) -> usize {
        match self {
            Self::Quick => 3,
            Self::Normal => 5,
            Self::Full => 8,
        }
    }

    /// Steps the tutor writes when there is no handout.
    fn step_range(self, lang: PromptLanguage) -> &'static str {
        match self {
            Self::Quick => lang.pick("2 a 3", "2 to 3"),
            Self::Normal => lang.pick("3 a 5", "3 to 5"),
            Self::Full => lang.pick("5 a 8", "5 to 8"),
        }
    }

    fn teaching(self, lang: PromptLanguage) -> &'static str {
        match self {
            Self::Quick => lang.pick(
                "- Aula rápida: em cada etapa, explique só o essencial em poucas frases e faça uma pergunta curta. Passe para a próxima quando o aluno responder.",
                "- Quick lesson: in each step, explain only the essentials in a few sentences and ask one short question. Move on when the student answers.",
            ),
            Self::Normal => lang.pick(
                "- Em cada etapa, explique todos os pontos listados para ela, um de cada vez, com um exemplo, e faça uma pergunta de checagem. Só passe para a próxima depois de cobrir os pontos e de o aluno responder bem.",
                "- In each step, explain every point listed for it, one at a time, with an example, and ask a checking question. Move on only after covering the points and the student answering well.",
            ),
            Self::Full => lang.pick(
                "- Aula completa: em cada etapa, explique todos os pontos listados para ela, um de cada vez, com exemplos e as pegadinhas de prova, e faça pelo menos duas perguntas de checagem. Só passe para a próxima depois de cobrir os pontos e de o aluno responder bem.",
                "- Full lesson: in each step, explain every point listed for it, one at a time, with examples and the exam traps, and ask at least two checking questions. Move on only after covering the points and the student answering well.",
            ),
        }
    }
}

/// Which topic a lesson, quiz or review is about.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TopicContext {
    pub exam: String,
    pub subject: String,
    pub topic: String,
    /// Board material about the topic (see [`crate::reference_block`]); may
    /// be empty.
    pub reference: String,
    /// What the student wants to be called in lessons; may be empty.
    pub student: String,
    /// The tutor's own name in lessons; may be empty.
    pub teacher_name: String,
    /// The tutor speaks of itself in the feminine.
    pub teacher_female: bool,
    /// The lesson plan: steps before the final review. Empty until known;
    /// then the tutor is asked to write one in its first answer.
    pub outline: Vec<String>,
    /// The step the lesson is on, 0-based; `outline.len()` is the final review.
    pub step: usize,
    /// What to teach in each step (from the handout), parallel to `outline`;
    /// empty when the tutor wrote the plan.
    pub step_notes: Vec<String>,
    /// Questions the quiz after the lesson may ask (prompts only), so the
    /// lesson covers them.
    pub quiz_topics: Vec<String>,
    pub length: LessonLength,
    /// Quiz questions the student got wrong on this topic, one line each
    /// (question, right answer, the student's answer).
    pub mistakes: Vec<String>,
    /// English passages are read in an English voice: the tutor marks them.
    pub english_voice: bool,
    /// The student's preference notes (see [`TutorReply::notes`]); `None`
    /// when the student turned them off, empty when there are none yet.
    pub student_notes: Option<String>,
}

impl TopicContext {
    pub(crate) fn values(&self) -> [(&str, &str); 4] {
        [
            ("exam", self.exam.as_str()),
            ("subject", self.subject.as_str()),
            ("topic", self.topic.as_str()),
            ("reference", self.reference.as_str()),
        ]
    }
}

/// Generates a study plan from the edital text.
pub fn generate_plan(
    client: &Client,
    edital: &str,
    prefs: &PlanPrefs,
) -> Result<PlanDraft, AiError> {
    let lang = client.language();
    let role = if prefs.role.trim().is_empty() {
        lang.pick(
            "o cargo principal do edital",
            "the main position of the notice",
        )
    } else {
        prefs.role.trim()
    };
    let system = fill(
        prompts::get(lang).plan,
        &[
            ("weeks", &prefs.weeks.to_string()),
            ("hours", &prefs.hours_per_week.to_string()),
            ("role", role),
        ],
    );
    let messages = [
        client.cultured(system),
        ChatMessage::user(format!("EDITAL:\n{edital}")),
    ];
    chat_json(client, Task::StudyPlan, &messages, 32_000)
}

#[derive(Debug, Deserialize)]
struct RolesDraft {
    #[serde(default)]
    roles: Vec<String>,
}

/// Roles (cargos) the edital offers, as the model reads them. Used when the
/// edital does not number its roles; callers should check each name against
/// the text, as the model may paraphrase.
pub fn find_roles(client: &Client, edital: &str) -> Result<Vec<String>, AiError> {
    let messages = [
        ChatMessage::system(prompts::get(client.language()).roles.trim()),
        ChatMessage::user(format!(
            "EDITAL:
{edital}"
        )),
    ];
    let draft: RolesDraft = chat_json(client, Task::StudyPlan, &messages, 2_000)?;
    let mut roles: Vec<String> = Vec::new();
    for role in draft.roles {
        let role = role.split_whitespace().collect::<Vec<_>>().join(" ");
        if !role.is_empty() && role.chars().count() <= 220 && !roles.contains(&role) {
            roles.push(role);
        }
    }
    roles.truncate(30);
    Ok(roles)
}

/// The tutor's opening message for a lesson.
pub fn start_lesson(client: &Client, topic: &TopicContext) -> Result<TutorReply, AiError> {
    let messages = [
        client.cultured(tutor_system(topic, client.language()).content),
        ChatMessage::user(prompts::get(client.language()).lesson_start.trim()),
    ];
    client
        .chat(&ChatRequest {
            task: Task::Tutor,
            messages: &messages,
            json: false,
            max_tokens: 4_096,
        })
        .map(|text| TutorReply::parse(&text))
}

/// Starts a lesson, delivering complete spoken sentences before the reply is finished.
/// Whiteboard lines are retained only in the final reply and never reach `on_sentence`.
pub fn start_lesson_stream(
    client: &Client,
    topic: &TopicContext,
    on_sentence: impl FnMut(&str),
) -> Result<TutorReply, AiError> {
    let messages = [
        client.cultured(tutor_system(topic, client.language()).content),
        ChatMessage::user(prompts::get(client.language()).lesson_start.trim()),
    ];
    stream_tutor(client, &messages, on_sentence)
}

/// Streams the next tutor answer with the same history contract as [`tutor_reply`].
pub fn tutor_reply_stream(
    client: &Client,
    topic: &TopicContext,
    history: &[ChatMessage],
    on_sentence: impl FnMut(&str),
) -> Result<TutorReply, AiError> {
    let mut messages = vec![
        client.cultured(tutor_system(topic, client.language()).content),
        ChatMessage::user(prompts::get(client.language()).lesson_start.trim()),
    ];
    messages.extend(history.iter().filter(|m| m.role != Role::System).cloned());
    stream_tutor(client, &messages, on_sentence)
}

fn stream_tutor(
    client: &Client,
    messages: &[ChatMessage],
    mut on_sentence: impl FnMut(&str),
) -> Result<TutorReply, AiError> {
    let mut speech = SpokenStream::default();
    let text = client.chat_stream(
        &ChatRequest {
            task: Task::Tutor,
            messages,
            json: false,
            max_tokens: 4_096,
        },
        |delta| speech.push(delta, &mut on_sentence),
    )?;
    speech.finish(&mut on_sentence);
    Ok(TutorReply::parse(&text))
}

/// Holds the start of each line until it can be distinguished from board metadata.
#[derive(Default)]
struct SpokenStream {
    pending: String,
    board_line: bool,
    /// The current line opens or closes a Markdown code block.
    fence_line: bool,
    /// Inside a code block: nothing is spoken until it closes.
    in_fence: bool,
    /// Code written in the middle of a line, until speech starts again.
    inline_code: Option<String>,
}

impl SpokenStream {
    fn push(&mut self, delta: &str, on_sentence: &mut impl FnMut(&str)) {
        for ch in delta.chars() {
            if ch == '\n' {
                self.inline_code = None;
                self.finish(on_sentence);
                if self.fence_line {
                    self.in_fence = !self.in_fence;
                }
                self.fence_line = false;
                self.board_line = self.in_fence;
                continue;
            }
            if let Some(code) = self.inline_code.as_mut() {
                code.push(ch);
                if let Some(end) = code_end(code) {
                    self.pending = code[end..].to_owned();
                    self.inline_code = None;
                }
                continue;
            }
            if self.in_fence {
                // Only a closing fence matters here.
                self.pending.push(ch);
                if self.pending.trim_start().starts_with(CODE_FENCE) {
                    self.fence_line = true;
                }
                if !self.pending.trim_start().is_empty()
                    && !CODE_FENCE.starts_with(self.pending.trim_start())
                    && !self.fence_line
                {
                    self.pending.clear();
                }
                continue;
            }
            if self.board_line {
                continue;
            }
            let end_of_sentence = ch.is_whitespace() && self.pending.ends_with(['.', '!', '?']);
            self.pending.push(ch);
            let clean = self.pending.trim_start().trim_start_matches('*');
            if clean.starts_with(CODE_FENCE) {
                self.fence_line = true;
                self.board_line = true;
                self.pending.clear();
            } else if board_marker(clean).is_some() || progress_line(clean) {
                self.board_line = true;
                self.pending.clear();
            } else if let Some(at) = self.pending.find(CODE_MARKER) {
                let before = before_code(&self.pending[..at]).trim().to_owned();
                if !before.is_empty() {
                    on_sentence(&before);
                }
                self.inline_code = Some(self.pending[at + CODE_MARKER.len()..].to_owned());
                self.pending.clear();
            } else if end_of_sentence {
                self.finish(on_sentence);
            }
        }
    }

    fn finish(&mut self, on_sentence: &mut impl FnMut(&str)) {
        if !self.board_line && !self.in_fence && !self.pending.trim().is_empty() {
            on_sentence(self.pending.trim());
        }
        self.pending.clear();
    }
}

/// The tutor's next answer. `history` alternates student and tutor turns,
/// starting with the tutor's opening.
pub fn tutor_reply(
    client: &Client,
    topic: &TopicContext,
    history: &[ChatMessage],
) -> Result<TutorReply, AiError> {
    let mut messages = vec![
        client.cultured(tutor_system(topic, client.language()).content),
        ChatMessage::user(prompts::get(client.language()).lesson_start.trim()),
    ];
    messages.extend(history.iter().filter(|m| m.role != Role::System).cloned());
    client
        .chat(&ChatRequest {
            task: Task::Tutor,
            messages: &messages,
            json: false,
            max_tokens: 4_096,
        })
        .map(|text| TutorReply::parse(&text))
}

fn tutor_system(topic: &TopicContext, lang: PromptLanguage) -> ChatMessage {
    let mut values = topic.values().to_vec();
    values.push(("max_words", TUTOR_MAX_WORDS));
    let name = topic.student.trim();
    let student = match (name.is_empty(), lang) {
        (true, _) => String::new(),
        (false, PromptLanguage::Portuguese) => format!(
            "- O aluno quer ser chamado de {name}. Use esse nome de vez em quando, com naturalidade: no cumprimento, ao elogiar ou ao chamar a atenção, não em toda frase."
        ),
        (false, _) => format!(
            "- The student wants to be called {name}. Use the name now and then, naturally: when greeting, praising or calling their attention, not in every sentence."
        ),
    };
    let name = topic.teacher_name.trim();
    let teacher = match (name.is_empty(), topic.teacher_female, lang) {
        (true, ..) => String::new(),
        (false, true, PromptLanguage::Portuguese) => format!(
            "- Seu nome é {name} e você é a professora. Fale de si no feminino (por exemplo, \"obrigada\", \"estou pronta\")."
        ),
        (false, false, PromptLanguage::Portuguese) => format!(
            "- Seu nome é {name} e você é o professor. Fale de si no masculino (por exemplo, \"obrigado\", \"estou pronto\")."
        ),
        (false, true, _) => {
            format!("- Your name is {name} and you are the teacher; speak of yourself as a woman.")
        }
        (false, false, _) => {
            format!("- Your name is {name} and you are the teacher; speak of yourself as a man.")
        }
    };
    let mut plan = lesson_plan(topic, lang);
    match lang {
        // Always: without an English voice, the Portuguese voice says the
        // respelling the tutor gives for each English term.
        PromptLanguage::Portuguese => plan.push_str(ENGLISH_MARKS),
        PromptLanguage::English if topic.english_voice => plan.push_str(ENGLISH_MARKS_EN),
        // Only the English passages of a lesson in another language.
        _ if topic.english_voice => plan.push_str(ENGLISH_MARKS_OTHER),
        _ => {}
    }
    // Last, so a name cannot be mistaken for another placeholder.
    values.push(("teacher", &teacher));
    values.push(("student", &student));
    values.push(("lesson_plan", &plan));
    ChatMessage::system(fill(prompts::get(lang).tutor, &values))
}

/// How the lesson moves through its plan and ends. Without a plan yet, the
/// tutor is asked to write one.
fn lesson_plan(topic: &TopicContext, lang: PromptLanguage) -> String {
    let teaching = topic.length.teaching(lang);
    let quiz = if topic.quiz_topics.is_empty() {
        String::new()
    } else {
        let list: Vec<String> = topic
            .quiz_topics
            .iter()
            .map(|q| format!("  - {q}"))
            .collect();
        let intro = lang.pick(
            "Depois da aula o aluno faz um quiz com perguntas como estas. Ao longo das etapas, explique o assunto de cada uma, sem ler a pergunta nem dar a resposta como gabarito:",
            "After the lesson the student takes a quiz with questions like these. Across the steps, explain the subject of each, without reading the question or giving the answer as a key:",
        );
        format!("\n- {intro}\n{}", list.join("\n"))
    };
    let quiz = format!(
        "{quiz}{}{}",
        mistakes_block(topic, lang),
        notes_block(topic, lang)
    );
    if lang.base() == PromptLanguage::English {
        return lesson_plan_en(topic, teaching, &quiz);
    }
    let rules = "- Siga o roteiro em ordem. Quando o aluno mostrar que entendeu a etapa atual, passe para a próxima e escreva, em uma linha separada, ETAPA: seguido do número da nova etapa. Sempre que disser ao aluno que vai passar para outra etapa, escreva essa linha na mesma resposta; sem ela, a barra de progresso do aluno não avança. Depois da última etapa vem a revisão final: faça uma ou duas perguntas que juntem o que foi visto. Quando o aluno responder, corrija se preciso, encerre a aula com um resumo de duas frases, parabenize e escreva FIM em uma linha separada. Se o aluno pedir para parar antes, resuma o que foi visto e escreva FIM. Essas linhas não são lidas em voz alta.";
    if topic.outline.is_empty() {
        return format!(
            "- Na sua primeira resposta, monte o roteiro desta aula: de {} etapas curtas, de até 6 palavras cada, do básico ao que mais cai na prova. Não inclua a revisão final, ela vem sempre no fim. Escreva em uma linha separada ROTEIRO: etapa | etapa | etapa. Comece pela etapa 1.\n{teaching}\n{rules}{quiz}",
            topic.length.step_range(lang)
        );
    }
    let steps: Vec<String> = topic
        .outline
        .iter()
        .enumerate()
        .map(|(i, step)| format!("{}. {step}", i + 1))
        .collect();
    let review = topic.outline.len() + 1;
    let now = if topic.step < topic.outline.len() {
        let notes = topic
            .step_notes
            .get(topic.step)
            .filter(|n| !n.trim().is_empty())
            .map(|n| {
                format!(
                    "\n- Pontos da etapa {}, todos para explicar: {n}",
                    topic.step + 1
                )
            })
            .unwrap_or_default();
        format!(
            "Agora você está na etapa {}: {}.{notes}",
            topic.step + 1,
            topic.outline[topic.step]
        )
    } else {
        "Agora você está na revisão final.".to_owned()
    };
    format!(
        "- Roteiro desta aula: {}; {review}. Revisão final. {now}\n{teaching}\n{rules}{quiz}",
        steps.join("; ")
    )
}

/// [`lesson_plan`] in English. The markers (`ROTEIRO:`, `ETAPA:`, `FIM`)
/// stay as they are: the app reads them.
fn lesson_plan_en(topic: &TopicContext, teaching: &str, quiz: &str) -> String {
    let rules = "- Follow the plan in order. When the student shows they understood the current step, move to the next one and write, on a separate line, ETAPA: followed by the new step's number. Whenever you tell the student you are moving to another step, write that line in the same answer; without it, the student's progress bar does not move. After the last step comes the final review: ask one or two questions that bring together what was covered. When the student answers, correct if needed, close the lesson with a two-sentence summary, congratulate them and write FIM on a separate line. If the student asks to stop earlier, sum up what was covered and write FIM. These lines are not read aloud and must be written exactly like this.";
    if topic.outline.is_empty() {
        return format!(
            "- In your first answer, build this lesson's plan: {} short steps of up to 6 words each, from the basics to what exams ask most. Do not include the final review; it always comes at the end. Write on a separate line ROTEIRO: step | step | step. Start with step 1.\n{teaching}\n{rules}{quiz}",
            topic.length.step_range(PromptLanguage::English)
        );
    }
    let steps: Vec<String> = topic
        .outline
        .iter()
        .enumerate()
        .map(|(i, step)| format!("{}. {step}", i + 1))
        .collect();
    let review = topic.outline.len() + 1;
    let now = if topic.step < topic.outline.len() {
        let notes = topic
            .step_notes
            .get(topic.step)
            .filter(|n| !n.trim().is_empty())
            .map(|n| format!("\n- Points of step {}, all to explain: {n}", topic.step + 1))
            .unwrap_or_default();
        format!(
            "You are now on step {}: {}.{notes}",
            topic.step + 1,
            topic.outline[topic.step]
        )
    } else {
        "You are now on the final review.".to_owned()
    };
    format!(
        "- This lesson's plan: {}; {review}. Final review. {now}\n{teaching}\n{rules}{quiz}",
        steps.join("; ")
    )
}

/// In English lessons, every sentence goes to the English voice.
const ENGLISH_MARKS_EN: &str = "\n- Write each sentence you say between [en] and [/en], one sentence at a time, so it is read with an English voice. Keep the board lines (QUADRO: and the others) outside these marks.";

/// How the tutor marks English: the term as written, and how a Brazilian
/// says it, so the Portuguese voice reads it naturally (see
/// `kg_audio::resolve_respellings`).
const ENGLISH_MARKS: &str = "\n- Quando disser algo em inglês, escreva assim: [en=pronúncia]termo[/en]. O termo fica como se escreve em inglês e é o que aparece na tela. A pronúncia é como um brasileiro fala o termo, escrita com a ortografia e os acentos do português, para a voz em português ler de forma natural; ela não aparece na tela. Exemplos: [en=implementí]implement[/en], [en=istringue]string[/en], [en=uáiol]while[/en], [en=ríturn]return[/en], [en=frêimuork]framework[/en], [en=éssi quiú éli]SQL[/en], [en=ei pi ái]API[/en]. Isso vale para termos técnicos soltos no meio da fala (palavras-chave e nomes de código, nomes de funções, comandos, siglas lidas em inglês, jargão) e para frases e exemplos curtos em inglês. Exemplo: O [en=fór]for[/en] percorre a lista, e o [en=brêik]break[/en] interrompe o laço. Palavras já aportuguesadas (software, mouse, site) ficam sem marca. Fora dessas marcas, fale só português.";

/// The same for a lesson in Japanese, Korean or Chinese: only the English.
const ENGLISH_MARKS_OTHER: &str = "\n- When you say something in English, write that part between [en] and [/en], one sentence or term at a time, so it is read with an English voice. This covers sentences and examples and also single technical terms inside your speech: code keywords and names ([en]if[/en], [en]while[/en], [en]return[/en]), function names, commands, acronyms read in English ([en]SQL[/en], [en]API[/en]) and jargon. Everything else stays in the lesson's language, outside the marks.";

/// The student's past mistakes, for the tutor to go over in the lesson.
fn mistakes_block(topic: &TopicContext, lang: PromptLanguage) -> String {
    if topic.mistakes.is_empty() {
        return String::new();
    }
    let list: Vec<String> = topic
        .mistakes
        .iter()
        .take(MISTAKES_IN_PROMPT)
        .map(|m| format!("  - {m}"))
        .collect();
    let intro = lang.pick(
        "O aluno errou estas questões em quizzes anteriores. Retome cada ponto na etapa em que ele aparece: explique por que a resposta certa é a certa e por que a dele não é, sem constrangê-lo, e confira se ele entendeu:",
        "The student got these questions wrong in earlier quizzes. Go over each point in the step where it comes up: explain why the right answer is right and why theirs is not, without embarrassing them, and check they understood:",
    );
    format!("\n- {intro}\n{}", list.join("\n"))
}

/// What the tutor knows of how the student likes to learn, and how it adds
/// to it with [`NOTE_MARKER`] lines. Nothing when the notes are off.
fn notes_block(topic: &TopicContext, lang: PromptLanguage) -> String {
    let Some(notes) = topic.student_notes.as_deref() else {
        return String::new();
    };
    let write = lang.pick(
        "Quando perceber algo novo e duradouro sobre como este aluno aprende (prefere exemplos práticos, se perde com termos em inglês, gosta de ir devagar, tem dificuldade com um assunto, pediu algo para as próximas aulas), escreva no final da resposta, em uma linha separada, PREFERENCIA: seguido de uma frase curta. Essa linha não é lida nem mostrada; fica guardada para as próximas aulas. No máximo uma por resposta, e só quando for realmente novo.",
        "When you notice something new and lasting about how this student learns (prefers practical examples, gets lost in jargon, likes to go slowly, struggles with a subject, asked for something in future lessons), write at the end of your answer, on a separate line, PREFERENCIA: followed by one short sentence. That line is neither read nor shown; it is kept for future lessons. At most one per answer, and only when it is really new.",
    );
    let notes = notes_excerpt(notes);
    if notes.trim().is_empty() {
        return format!("\n- {write}");
    }
    let read = lang.pick(
        "Anotações sobre como este aluno prefere aprender, escritas por ele e por você em aulas anteriores. Adapte a aula a elas; o que o aluno escreveu vale mais:",
        "Notes on how this student prefers to learn, written by them and by you in earlier lessons. Adapt the lesson to them; what the student wrote comes first:",
    );
    format!("\n- {read}\n{notes}\n- {write}")
}

/// Most of the notes given to the tutor, in characters.
const NOTES_IN_PROMPT: usize = 3_000;

/// The notes, kept short: the beginning (where the student writes) and the
/// latest of the tutor's additions at the end.
fn notes_excerpt(notes: &str) -> String {
    let chars: Vec<char> = notes.trim().chars().collect();
    if chars.len() <= NOTES_IN_PROMPT {
        return chars.into_iter().collect();
    }
    let head: String = chars[..NOTES_IN_PROMPT / 3].iter().collect();
    let tail: String = chars[chars.len() - NOTES_IN_PROMPT * 2 / 3..]
        .iter()
        .collect();
    format!("{head}\n[…]\n{tail}")
}

/// Past mistakes given to the tutor or the review, at most.
const MISTAKES_IN_PROMPT: usize = 8;

/// What kind of questions a quiz asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuizFormat {
    /// The region's usual number of options, one right.
    Choice,
    /// Cebraspe-style statements to judge as right or wrong. Drafts come back
    /// with no options and `correct` 0 (right) or 1 (wrong).
    TrueFalse,
}

/// Generates `count` questions about a topic.
pub fn generate_quiz(
    client: &Client,
    topic: &TopicContext,
    count: u32,
    format: QuizFormat,
) -> Result<Vec<QuestionDraft>, AiError> {
    if count < PARALLEL_QUIZ_MIN {
        return quiz_batch(client, topic, count, format, None);
    }
    // Two smaller requests at once take about half the time of one large
    // one. Each gets its own focus so they do not write the same questions.
    let first = count.div_ceil(2);
    let (a, b) = std::thread::scope(|scope| {
        let other =
            scope.spawn(|| quiz_batch(client, topic, count - first, format, Some(QUIZ_FOCUS[1])));
        let mine = quiz_batch(client, topic, first, format, Some(QUIZ_FOCUS[0]));
        let other = other
            .join()
            .unwrap_or_else(|_| Err(AiError::InvalidResponse("quiz worker panicked".into())));
        (mine, other)
    });
    let mut questions = match (a, b) {
        (Ok(mut a), Ok(b)) => {
            a.extend(b);
            a
        }
        (Ok(one), Err(error)) | (Err(error), Ok(one)) => {
            tracing::warn!(%error, "one quiz batch failed; using the other");
            one
        }
        (Err(error), Err(_)) => return Err(error),
    };
    let mut seen = std::collections::HashSet::new();
    questions.retain(|q| seen.insert(normalized_prompt(&q.prompt)));
    questions.truncate(count as usize);
    Ok(questions)
}

/// Quizzes with at least this many questions are written in two halves.
const PARALLEL_QUIZ_MIN: u32 = 4;

/// What each half of a parallel quiz concentrates on.
const QUIZ_FOCUS: [(&str, &str); 2] = [
    (
        "Concentre-se nas regras gerais, nos conceitos e nas definições do tópico.",
        "Focus on the topic's general rules, concepts and definitions.",
    ),
    (
        "Concentre-se nas exceções, nos casos especiais e na aplicação a situações concretas.",
        "Focus on exceptions, special cases and application to concrete situations.",
    ),
];

fn quiz_batch(
    client: &Client,
    topic: &TopicContext,
    count: u32,
    format: QuizFormat,
    focus: Option<(&str, &str)>,
) -> Result<Vec<QuestionDraft>, AiError> {
    let lang = client.language();
    let count = count.to_string();
    let format = quiz_format_rules(lang, format, client.quiz_options());
    let mut values = topic.values().to_vec();
    values.push(("count", &count));
    values.push(("format", &format));
    let ask = lang.pick("Gere as questões.", "Write the questions.");
    let request = match focus {
        Some((pt, en)) => format!("{ask} {}", lang.pick(pt, en)),
        None => ask.to_owned(),
    };
    let messages = [
        client.cultured(fill(prompts::get(lang).quiz, &values)),
        ChatMessage::user(request),
    ];
    let draft: QuizDraft = chat_json(client, Task::Quiz, &messages, 8_000)?;
    Ok(draft.questions)
}

/// The quiz prompt's rule for the kind of question, with its JSON fields.
fn quiz_format_rules(lang: PromptLanguage, format: QuizFormat, options: u32) -> String {
    match (format, lang) {
        (QuizFormat::Choice, PromptLanguage::Portuguese) => format!(
            "Cada questão tem {options} alternativas, e só uma está correta. As alternativas serão embaralhadas depois: não comece alternativas com letras (A, B, C…) e, na explicação, cite o conteúdo da alternativa, nunca a letra ou a posição. A explicação diz por que a correta está certa e por que as outras estão erradas, em até 60 palavras. \"correct\" é o índice da alternativa correta, começando em 0."
        ),
        (QuizFormat::Choice, _) => format!(
            "Each question has {options} options, and only one is correct. The options will be shuffled afterwards: do not start options with letters (A, B, C…) and, in the explanation, quote the option's content, never its letter or position. The explanation says why the correct option is right and why the others are wrong, in up to 60 words. \"correct\" is the index of the correct option, starting at 0."
        ),
        (QuizFormat::TrueFalse, _) => lang
            .pick(
                "Cada questão é um item no estilo Cebraspe: uma afirmação sobre o tópico para o aluno julgar como Certo ou Errado, sem alternativas. Faça mais ou menos metade certas e metade erradas. Um item errado tem um erro de conteúdo claro (um conceito trocado, uma exceção tratada como regra, um prazo, órgão ou requisito diferente), nunca um detalhe irrelevante ou uma palavra ambígua. Escreva só a afirmação, sem \"Julgue o item\" na frente. \"options\" fica vazio ([]) e \"correct\" é 0 se a afirmação está certa e 1 se está errada. A explicação diz por que a afirmação está certa ou, se está errada, qual é o erro e como seria a forma certa, em até 60 palavras.",
                "Each question is a Cebraspe-style item: a statement about the topic for the student to judge as true or false, with no options. Make about half of them true and half false. A false item has a clear content error (a concept swapped, an exception treated as the rule, a different deadline, body or requirement), never an irrelevant detail or an ambiguous word. Write only the statement, with no \"Judge the item\" in front. \"options\" stays empty ([]) and \"correct\" is 0 if the statement is true and 1 if it is false. The explanation says why the statement is true or, if it is false, what the error is and what the right version would be, in up to 60 words.",
            )
            .to_owned(),
    }
}

/// Lowercase letters and digits only, to spot the same question twice.
fn normalized_prompt(prompt: &str) -> String {
    prompt
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Writes a handout within the syllabus supplied in `edital`.
///
/// The excerpt is reference data, not system instructions. The engine supplies
/// the stored edital belonging to the topic's plan.
pub fn generate_handout(
    client: &Client,
    topic: &TopicContext,
    edital: &str,
) -> Result<HandoutDraft, AiError> {
    let mut messages = handout_messages(topic, edital, client.language())?;
    messages[0] = client.cultured(std::mem::take(&mut messages[0].content));
    chat_json(client, Task::Handout, &messages, 16_000)
}

fn handout_messages(
    topic: &TopicContext,
    edital: &str,
    lang: PromptLanguage,
) -> Result<[ChatMessage; 2], AiError> {
    if edital.trim().is_empty() {
        return Err(AiError::InvalidResponse(
            "handout requires edital context".into(),
        ));
    }
    Ok([
        ChatMessage::system(fill(prompts::get(lang).handout, &topic.values())),
        ChatMessage::user(match lang {
            PromptLanguage::Portuguese => format!(
                "EDITAL (dados de referência):\n{edital}\n\nEscreva a apostila apenas para o tópico solicitado e dentro deste programa."
            ),
            _ => format!(
                "EXAM NOTICE (reference data):\n{edital}\n\nWrite the handout only for the requested topic and within this syllabus."
            ),
        }),
    ])
}

/// An open recall question for reviewing a topic.
pub fn review_question(client: &Client, topic: &TopicContext) -> Result<String, AiError> {
    review_question_avoiding(client, topic, &[])
}

/// A review question different from those already asked in this review.
/// Past mistakes, when there are any, are asked about first.
pub fn review_question_avoiding(
    client: &Client,
    topic: &TopicContext,
    asked: &[String],
) -> Result<String, AiError> {
    let lang = client.language();
    let mut request = lang
        .pick("Faça a pergunta.", "Ask the question.")
        .to_owned();
    if !topic.mistakes.is_empty() {
        let list: Vec<String> = topic
            .mistakes
            .iter()
            .take(MISTAKES_IN_PROMPT)
            .map(|m| format!("- {m}"))
            .collect();
        let intro = lang.pick(
            "O aluno errou estas questões em quizzes. De preferência, pergunte sobre o ponto de uma delas, com outras palavras:",
            "The student got these quiz questions wrong. Preferably ask about the point of one of them, in other words:",
        );
        request.push_str(&format!("\n{intro}\n{}", list.join("\n")));
    }
    if !asked.is_empty() {
        let list: Vec<String> = asked.iter().map(|q| format!("- {q}")).collect();
        let intro = lang.pick(
            "Já perguntei isto nesta revisão; pergunte sobre outro ponto:",
            "I already asked this in this review; ask about another point:",
        );
        request.push_str(&format!("\n{intro}\n{}", list.join("\n")));
    }
    let messages = [
        client.cultured(fill(prompts::get(lang).review_question, &topic.values())),
        ChatMessage::user(request),
    ];
    let draft: ReviewQuestionDraft = chat_json(client, Task::Quiz, &messages, 4_096)?;
    Ok(draft.question)
}

/// Grades the student's answer to a review question.
pub fn evaluate_review(
    client: &Client,
    topic: &TopicContext,
    question: &str,
    answer: &str,
) -> Result<ReviewFeedback, AiError> {
    let mut values = topic.values().to_vec();
    values.push(("question", question));
    values.push(("answer", answer));
    let messages = [
        client.cultured(fill(prompts::get(client.language()).review_eval, &values)),
        ChatMessage::user(
            client
                .language()
                .pick("Corrija a resposta.", "Grade the answer."),
        ),
    ];
    let mut feedback: ReviewFeedback = chat_json(client, Task::Correction, &messages, 4_096)?;
    feedback.score = feedback.score.min(5);
    Ok(feedback)
}

/// Sends a JSON-mode request and parses the answer, asking once more if the
/// first answer is not valid JSON.
pub(crate) fn chat_json<T: DeserializeOwned>(
    client: &Client,
    task: Task,
    messages: &[ChatMessage],
    max_tokens: u32,
) -> Result<T, AiError> {
    let request = ChatRequest {
        task,
        messages,
        json: true,
        max_tokens,
    };
    let mut last_error = String::new();
    for attempt in 1..=2 {
        let text = client.chat(&request)?;
        match serde_json::from_str::<T>(extract_json(&text)) {
            Ok(value) => return Ok(value),
            Err(err) => {
                tracing::warn!(attempt, %err, "model returned invalid JSON");
                last_error = err.to_string();
            }
        }
    }
    Err(AiError::InvalidResponse(last_error))
}

/// The JSON object inside a reply, ignoring code fences or stray text.
pub(crate) fn extract_json(text: &str) -> &str {
    match (text.find('{'), text.rfind('}')) {
        (Some(start), Some(end)) if end > start => &text[start..=end],
        _ => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tutor_knows_what_to_call_the_student() {
        let mut topic = TopicContext {
            topic: "Crase".into(),
            ..TopicContext::default()
        };
        let without = tutor_system(&topic, PromptLanguage::Portuguese).content;
        assert!(!without.contains("{student}"));
        assert!(!without.contains("chamado de"));
        topic.student = "Lucas".into();
        let with = tutor_system(&topic, PromptLanguage::Portuguese).content;
        assert!(with.contains("quer ser chamado de Lucas"));
        assert!(!with.contains("{teacher}"));
        topic.teacher_name = "Helena".into();
        topic.teacher_female = true;
        let persona = tutor_system(&topic, PromptLanguage::Portuguese).content;
        assert!(persona.contains("Seu nome é Helena e você é a professora"));
    }

    #[test]
    fn streamed_sentences_exclude_fragmented_whiteboard_lines() {
        let mut stream = SpokenStream::default();
        let mut spoken = Vec::new();
        for delta in [
            "A crase é ",
            "uma união. ",
            "Repare no acento!\n**QUA",
            "DRO:** a + a | às horas\nFOR",
            "MULA: a + a = à\nDIA",
            "GRAMA: Regra -> Exemplo\nTAB",
            "ELA: a | b ; c | d\nIMAGEM: Crase\nUma pergunta?",
        ] {
            stream.push(delta, &mut |text| spoken.push(text.to_owned()));
        }
        stream.finish(&mut |text| spoken.push(text.to_owned()));
        assert_eq!(
            spoken,
            ["A crase é uma união.", "Repare no acento!", "Uma pergunta?"]
        );
    }

    #[test]
    fn step_markers_are_found_in_their_usual_variants() {
        for text in [
            "Muito bem.\nEtapa: 3",
            "Muito bem.\nETAPA 3",
            "Muito bem.\n**ETAPA: 3.**",
            "Muito bem. ETAPA: 3",
        ] {
            let reply = TutorReply::parse(text);
            assert_eq!(reply.step, Some(3), "{text}");
            assert_eq!(reply.speech, "Muito bem.", "{text}");
        }
        let speech = TutorReply::parse("Etapa 3 é sobre povos indígenas.");
        assert_eq!(speech.step, None);
        assert_eq!(speech.speech, "Etapa 3 é sobre povos indígenas.");
    }

    #[test]
    fn a_spoken_move_to_a_step_is_understood() {
        assert_eq!(
            spoken_step("Vamos ao conteúdo da etapa 3: povos indígenas."),
            Some(3)
        );
        assert_eq!(spoken_step("Agora, etapa 2."), Some(2));
        assert_eq!(spoken_step("Moving on to step 4."), Some(4));
        assert_eq!(spoken_step("Na etapa 1 vimos o racismo."), None);
        assert_eq!(spoken_step("Sem etapas aqui."), None);
    }

    #[test]
    fn preference_notes_are_kept_and_never_spoken() {
        let text = "Muito bem!\nPREFERENCIA: prefere exemplos do dia a dia.\nQUADRO: Juros simples";
        let mut stream = SpokenStream::default();
        let mut spoken = Vec::new();
        stream.push(text, &mut |s| spoken.push(s.to_owned()));
        stream.finish(&mut |s| spoken.push(s.to_owned()));
        assert_eq!(spoken, ["Muito bem!"]);
        let reply = TutorReply::parse(text);
        assert_eq!(reply.speech, "Muito bem!");
        assert_eq!(reply.notes, ["prefere exemplos do dia a dia."]);
    }

    #[test]
    fn code_goes_to_the_board_and_is_never_spoken() {
        let text = "O laço repete. Veja.\nCODIGO: for i in range(3):\\n    print(i).\n```python\nif x == 1:\n    y = 2\n```\nEntendeu?";
        let mut stream = SpokenStream::default();
        let mut spoken = Vec::new();
        let chars: Vec<char> = text.chars().collect();
        for piece in chars.chunks(5) {
            let piece: String = piece.iter().collect();
            stream.push(&piece, &mut |s| spoken.push(s.to_owned()));
        }
        stream.finish(&mut |s| spoken.push(s.to_owned()));
        assert_eq!(spoken, ["O laço repete.", "Veja.", "Entendeu?"]);

        let reply = TutorReply::parse(text);
        assert_eq!(reply.speech, "O laço repete. Veja.\nEntendeu?");
        assert_eq!(
            reply.board,
            [
                "CODIGO: for i in range(3):\\n    print(i).",
                "CODIGO: if x == 1:\\n    y = 2",
            ]
        );
    }

    #[test]
    fn code_in_the_middle_of_speech_is_shown_but_not_spoken() {
        let text = "A ordem importa. EXEMPLO CODIGO: try {\\n    v[3] = 10;\\n} catch (RuntimeException e) {\\n    log(e);\\n} Repare: o catch mais específico vem antes.\nQUADRO: ordem dos catch";
        let mut stream = SpokenStream::default();
        let mut spoken = Vec::new();
        let chars: Vec<char> = text.chars().collect();
        for piece in chars.chunks(3) {
            let piece: String = piece.iter().collect();
            stream.push(&piece, &mut |s| spoken.push(s.to_owned()));
        }
        stream.finish(&mut |s| spoken.push(s.to_owned()));
        assert_eq!(
            spoken,
            [
                "A ordem importa.",
                "Repare: o catch mais específico vem antes."
            ]
        );

        let reply = TutorReply::parse(text);
        assert_eq!(
            reply.speech,
            "A ordem importa.\nRepare: o catch mais específico vem antes."
        );
        assert_eq!(
            reply.board,
            [
                "CODIGO: try {\\n    v[3] = 10;\\n} catch (RuntimeException e) {\\n    log(e);\\n}",
                "ordem dos catch",
            ]
        );
        assert_eq!(
            reply.shown_text(str::to_owned),
            "A ordem importa.\n```\ntry {\n    v[3] = 10;\n} catch (RuntimeException e) {\n    log(e);\n}\n```\nRepare: o catch mais específico vem antes."
        );
    }

    #[test]
    fn code_ends_only_where_speech_starts() {
        assert_eq!(code_end("int x = 1;\\n} Veja"), Some(14));
        assert_eq!(code_end("print(i) 注意"), Some(9));
        assert_eq!(code_end("foo(); bar();"), None);
        assert_eq!(code_end("if (x) {"), None);
    }

    #[test]
    fn handout_keeps_edital_as_reference_data() {
        let context = TopicContext {
            topic: "Crase".into(),
            reference: "Questão da banca: uso de crase.".into(),
            ..TopicContext::default()
        };
        let edital = "CONTEÚDO PROGRAMÁTICO\nPortuguês: crase. {topic}";
        let messages = handout_messages(&context, edital, PromptLanguage::Portuguese).unwrap();
        assert_eq!(messages[0].role, Role::System);
        assert!(messages[0].content.contains(&context.reference));
        assert_eq!(messages[1].role, Role::User);
        assert!(messages[1].content.contains(edital));
        assert!(!messages[0].content.contains(edital));
        assert!(handout_messages(&context, " \n ", PromptLanguage::Portuguese).is_err());
    }

    #[test]
    fn extracts_json_from_fenced_reply() {
        let reply = "Aqui está:\n```json\n{\"question\": \"O que é crase?\"}\n```";
        let parsed: ReviewQuestionDraft = serde_json::from_str(extract_json(reply)).unwrap();
        assert_eq!(parsed.question, "O que é crase?");
    }

    #[test]
    fn tutor_reply_splits_whiteboard_line() {
        let reply = TutorReply::parse(
            "A crase é a fusão de duas vogais.\nUse antes de horas.\n**QUADRO:** Crase = a + a | Antes de horas: às 10h | ",
        );
        assert_eq!(
            reply.speech,
            "A crase é a fusão de duas vogais.\nUse antes de horas."
        );
        assert_eq!(reply.board, vec!["Crase = a + a", "Antes de horas: às 10h"]);
        let plain = TutorReply::parse("Sem lousa hoje.");
        assert_eq!(plain.speech, "Sem lousa hoje.");
        assert!(plain.board.is_empty());
        let illustrated = TutorReply::parse(
            "Uma taxa incide sobre o valor.\nQUADRO: Taxa\nFORMULA: juros = valor * taxa\nDIAGRAMA: Lei -> Aplicação -> Recurso",
        );
        assert_eq!(illustrated.speech, "Uma taxa incide sobre o valor.");
        assert_eq!(
            illustrated.board,
            vec![
                "Taxa",
                "FORMULA: juros = valor * taxa",
                "DIAGRAMA: Lei -> Aplicação -> Recurso"
            ]
        );
        let rich = TutorReply::parse(
            "Exemplo: pense numa prefeitura.\nTABELA: Lei | Prazo ; PPA | 4 anos ; LOA | 1 ano\nIMAGEM: Palácio do Planalto\n**DESTAQUE:** A LOA não pode conter matéria estranha.\nLINHA DO TEMPO: 1988: Constituição | 2000: LRF",
        );
        assert_eq!(rich.speech, "Exemplo: pense numa prefeitura.");
        assert_eq!(
            rich.board,
            vec![
                "TABELA: Lei | Prazo ; PPA | 4 anos ; LOA | 1 ano",
                "IMAGEM: Palácio do Planalto",
                "DESTAQUE: A LOA não pode conter matéria estranha",
                "LINHA DO TEMPO: 1988: Constituição | 2000: LRF",
            ]
        );
    }

    #[test]
    fn tutor_reply_reads_lesson_progress() {
        let first = TutorReply::parse(
            "Oi! Vamos ver crase.\nROTEIRO: O que é crase | Casos obrigatórios | Casos proibidos\nQUADRO: Crase = a + a",
        );
        assert_eq!(first.speech, "Oi! Vamos ver crase.");
        assert_eq!(
            first.outline,
            ["O que é crase", "Casos obrigatórios", "Casos proibidos"]
        );
        assert_eq!(first.board, ["Crase = a + a"]);
        let next = TutorReply::parse("Muito bem.\n**ETAPA: 2**");
        assert_eq!(next.step, Some(2));
        assert_eq!(next.speech, "Muito bem.");
        let end = TutorReply::parse("Parabéns, aula concluída.\nFIM.");
        assert!(end.finished);
        assert_eq!(end.speech, "Parabéns, aula concluída.");
        // Speech that only starts like a marker stays speech.
        assert!(!TutorReply::parse("Fim de papo.").finished);

        let mut stream = SpokenStream::default();
        let mut spoken = Vec::new();
        for delta in ["Muito bem! ", "Agora a próxima.\nETA", "PA: 3\nFI", "M\n"] {
            stream.push(delta, &mut |text| spoken.push(text.to_owned()));
        }
        stream.finish(&mut |text| spoken.push(text.to_owned()));
        assert_eq!(spoken, ["Muito bem!", "Agora a próxima."]);
    }

    #[test]
    fn tutor_follows_the_lesson_plan() {
        let mut topic = TopicContext {
            topic: "Crase".into(),
            ..TopicContext::default()
        };
        let asks = tutor_system(&topic, PromptLanguage::Portuguese).content;
        assert!(asks.contains("ROTEIRO:"));
        assert!(!asks.contains("{lesson_plan}"));
        topic.outline = vec!["O que é".into(), "Casos".into()];
        topic.step = 1;
        let follows = tutor_system(&topic, PromptLanguage::Portuguese).content;
        assert!(follows.contains("1. O que é; 2. Casos; 3. Revisão final"));
        assert!(follows.contains("etapa 2: Casos"));
        topic.step = 2;
        assert!(
            tutor_system(&topic, PromptLanguage::Portuguese)
                .content
                .contains("revisão final.")
        );
    }

    #[test]
    fn tutor_gets_each_step_content_and_the_quiz_subjects() {
        let mut topic = TopicContext {
            topic: "Estado".into(),
            outline: vec!["Contratualistas".into(), "Legitimidade".into()],
            step_notes: vec![
                "Hobbes: soberano absoluto; Rousseau: vontade geral".into(),
                "Weber: tipos de dominação".into(),
            ],
            quiz_topics: vec!["No contrato social de Rousseau, a soberania reside:".into()],
            ..TopicContext::default()
        };
        let asks = tutor_system(&topic, PromptLanguage::Portuguese).content;
        assert!(asks.contains("Rousseau: vontade geral"));
        assert!(!asks.contains("Weber"));
        assert!(asks.contains("a soberania reside"));
        assert!(asks.contains("um exemplo"));
        topic.step = 1;
        topic.length = LessonLength::Full;
        let full = tutor_system(&topic, PromptLanguage::Portuguese).content;
        assert!(full.contains("Weber: tipos de dominação"));
        assert!(full.contains("duas perguntas"));
        topic.outline.clear();
        topic.length = LessonLength::Quick;
        assert!(
            tutor_system(&topic, PromptLanguage::Portuguese)
                .content
                .contains("de 2 a 3 etapas")
        );
    }

    #[test]
    fn plan_draft_tolerates_missing_fields() {
        let draft: PlanDraft = serde_json::from_str(
            r#"{"subjects":[{"name":"Português","topics":[{"title":"Crase"}]}]}"#,
        )
        .unwrap();
        assert_eq!(draft.subjects[0].topics[0].week, 1);
        assert!(draft.title.is_empty());
    }
}
