use crate::constants::{LANGUAGES, MIN_FENCE, PLAIN_LANGUAGE, RUST_FENCE, RUST_LANGUAGE};

/// A Markdown code block that shows these lines exactly.
pub(crate) fn fence(path: &str, lines: &[String]) -> String {
    let language = path
        .rsplit_once('.')
        .and_then(|(_, extension)| LANGUAGES.iter().find(|(known, _)| *known == extension))
        .map_or(PLAIN_LANGUAGE, |(_, language)| language);
    let is_rust = language == RUST_LANGUAGE;
    let info = if is_rust { RUST_FENCE } else { language };

    let ticks = "`".repeat(
        lines
            .iter()
            .map(|line| longest_run(line, '`') + 1)
            .fold(MIN_FENCE, usize::max),
    );
    let mut block = format!("{ticks}{info}\n");
    for line in lines {
        if is_rust {
            block.push_str(&show_hidden(line));
        } else {
            block.push_str(line);
        }
        block.push('\n');
    }
    block.push_str(&ticks);

    block
}

fn longest_run(line: &str, wanted: char) -> usize {
    line.split(|character| character != wanted)
        .map(str::len)
        .max()
        .unwrap_or(0)
}

/// mdBook hides a Rust line that starts with `#` and a space, and drops the
/// first `#` of `##`. One more `#` shows the line as it is.
fn show_hidden(line: &str) -> String {
    let code = line.trim_start();
    let hides = code == "#" || code.starts_with("# ") || code.starts_with("##");
    if hides {
        let indent = &line[..line.len() - code.len()];
        format!("{indent}#{code}")
    } else {
        line.to_owned()
    }
}
