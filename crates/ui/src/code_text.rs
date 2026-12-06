//! Text that may hold code: Markdown code blocks, or lines that plainly are
//! code (a quiz question that quotes a Java class). The code is drawn in a
//! monospace block, the rest as ordinary text.

use egui::{Color32, Stroke};

use crate::theme;

/// Background of a code block.
const CODE_FILL: Color32 = Color32::from_rgb(0x1E, 0x22, 0x28);

/// A piece of a text: code, or ordinary text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    Text(String),
    Code(String),
}

/// True for a line that ends or opens a block of code (`{`, `}`, `;`).
fn code_line(line: &str) -> bool {
    let line = line.trim();
    !line.is_empty()
        && (line.ends_with(['{', '}', ';']) || line.starts_with('}') || line.starts_with("//"))
}

/// Words that open a block ending in `:` (Python).
const BLOCK_WORDS: [&str; 10] = [
    "def", "for", "if", "elif", "else:", "while", "class", "try:", "with", "except",
];

fn indented(line: &str) -> bool {
    line.starts_with([' ', '\t']) && !line.trim().is_empty()
}

/// Splits ordinary text into prose and runs of code lines. A line ending in
/// `:` opens code only when an indented line follows it (Python).
fn split_lines(text: &str, parts: &mut Vec<Part>) {
    let lines: Vec<&str> = text.lines().collect();
    let mut is_code = vec![false; lines.len()];
    for (i, line) in lines.iter().enumerate() {
        let next_indented = lines.get(i + 1).is_some_and(|l| indented(l));
        // "Considere o código:" before indented code stays prose: the
        // opening line must itself look like code.
        let opens_block = line.trim_end().ends_with(':')
            && next_indented
            && (line.contains('(')
                || line
                    .split_whitespace()
                    .next()
                    .is_some_and(|word| BLOCK_WORDS.contains(&word)));
        is_code[i] = code_line(line) || opens_block;
    }
    // Indented lines next to code are code too (a body without `;`).
    for i in 0..lines.len() {
        if !is_code[i]
            && indented(lines[i])
            && (i > 0 && is_code[i - 1] || is_code.get(i + 1).copied().unwrap_or(false))
        {
            is_code[i] = true;
        }
    }
    let mut run: Vec<&str> = Vec::new();
    let mut run_code = false;
    let flush = |run: &mut Vec<&str>, code: bool, parts: &mut Vec<Part>| {
        let joined = run.join("\n");
        run.clear();
        if code {
            let joined = joined.trim_matches('\n').to_owned();
            if !joined.trim().is_empty() {
                parts.push(Part::Code(joined));
            }
        } else if !joined.trim().is_empty() {
            parts.push(Part::Text(joined.trim().to_owned()));
        }
    };
    for (line, code) in lines.iter().zip(is_code) {
        // A blank line inside prose stays; inside code it ends nothing yet.
        if code != run_code && !line.trim().is_empty() {
            flush(&mut run, run_code, parts);
            run_code = code;
        }
        run.push(line);
    }
    flush(&mut run, run_code, parts);
}

/// The pieces of `text`, in order.
pub fn parts(text: &str) -> Vec<Part> {
    let mut parts = Vec::new();
    for (i, piece) in text.split("```").enumerate() {
        if i % 2 == 1 {
            // A language name may follow the opening fence.
            let code = piece.split_once('\n').map_or(piece, |(first, rest)| {
                if first.trim().chars().all(|c| c.is_ascii_alphanumeric()) {
                    rest
                } else {
                    piece
                }
            });
            let code = code.trim_matches('\n');
            if !code.trim().is_empty() {
                parts.push(Part::Code(code.to_owned()));
            }
        } else {
            split_lines(piece, &mut parts);
        }
    }
    parts
}

/// `text` without its code, for captions: the code is on screen.
pub fn without_code(text: &str) -> String {
    parts(text)
        .into_iter()
        .filter_map(|part| match part {
            Part::Text(text) => Some(text),
            Part::Code(_) => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Draws `text`, its code in a monospace block. `size` sets the prose's
/// size; `label` draws prose that holds no code.
pub fn show(ui: &mut egui::Ui, text: &str, size: Option<f32>, label: impl Fn(&mut egui::Ui, &str)) {
    let parts = parts(text);
    if !parts.iter().any(|p| matches!(p, Part::Code(_))) {
        label(ui, text);
        return;
    }
    let p = theme::palette(ui.ctx());
    let font_size = size.map_or_else(
        || ui.text_style_height(&egui::TextStyle::Monospace),
        |size| size * 0.85,
    );
    for (index, part) in parts.iter().enumerate() {
        match part {
            Part::Code(code) => {
                // A dark editor-like block in both themes: the colors of
                // `code_colors` are made for a dark background.
                egui::Frame::new()
                    .fill(CODE_FILL)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        egui::ScrollArea::horizontal()
                            .id_salt(("code", index, code))
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                let font = egui::FontId::monospace(font_size);
                                for line in code.lines() {
                                    let job = crate::code_colors::layout(
                                        line,
                                        font.clone(),
                                        f32::INFINITY,
                                        1.0,
                                    );
                                    ui.add(egui::Label::new(job).extend());
                                }
                            });
                    });
            }
            Part::Text(text) => label(ui, text),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_code_in_a_question_is_found() {
        let text = "Considere a criação de uma exceção personalizada em Java:\n\nclass SaldoException extends Exception {\n   public SaldoException(String msg) { super(msg); }\n}\n\nSobre esse código, é correto afirmar que SaldoException";
        assert_eq!(
            parts(text),
            [
                Part::Text("Considere a criação de uma exceção personalizada em Java:".into()),
                Part::Code(
                    "class SaldoException extends Exception {\n   public SaldoException(String msg) { super(msg); }\n}"
                        .into()
                ),
                Part::Text("Sobre esse código, é correto afirmar que SaldoException".into()),
            ]
        );
    }

    #[test]
    fn fenced_and_python_code_is_found() {
        assert_eq!(
            parts("Veja:\n```python\nprint(1)\n```\nCerto?"),
            [
                Part::Text("Veja:".into()),
                Part::Code("print(1)".into()),
                Part::Text("Certo?".into()),
            ]
        );
        assert_eq!(
            parts("O que imprime?\nfor i in range(3):\n    print(i)"),
            [
                Part::Text("O que imprime?".into()),
                Part::Code("for i in range(3):\n    print(i)".into()),
            ]
        );
    }

    #[test]
    fn prose_stays_prose() {
        let text = "Julgue o item a seguir: a Lei 8.112 trata dos servidores.";
        assert_eq!(parts(text), [Part::Text(text.into())]);
        assert_eq!(
            without_code("Veja.\n```\nx = 1;\n```\nCerto?"),
            "Veja. Certo?"
        );
    }
}
