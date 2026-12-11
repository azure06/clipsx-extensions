#[derive(Default, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum OutputFormat {
    #[default]
    PlainText,
    Markdown,
    Auto,
}

impl OutputFormat {
    pub(super) fn instruction(&self) -> &'static str {
        match self {
            Self::PlainText => "return only the rewritten text.",
            Self::Markdown => "return only the rewritten Markdown. Do not wrap the entire response in a Markdown fence.",
            Self::Auto => "return only the rewritten content. Preserve intentional Markdown or HTML formatting when it fits the source or requested output. Return HTML directly and do not wrap the whole response in a Markdown fence.",
        }
    }

    pub(super) fn mime_type(&self, text: &str) -> &'static str {
        match self {
            Self::Markdown => "text/markdown",
            Self::Auto if looks_like_html(text) => "text/html",
            Self::Auto if looks_like_markdown(text) => "text/markdown",
            Self::PlainText | Self::Auto => "text/plain",
        }
    }
}

fn looks_like_html(text: &str) -> bool {
    const TAGS: &[&str] = &[
        "html",
        "body",
        "main",
        "article",
        "section",
        "div",
        "p",
        "h1",
        "h2",
        "h3",
        "ul",
        "ol",
        "table",
        "blockquote",
        "pre",
    ];

    let text = text
        .trim()
        .trim_start_matches('\u{feff}')
        .to_ascii_lowercase();
    let html = text
        .strip_prefix("<!doctype html>")
        .unwrap_or(&text)
        .trim_start();
    let Some((opening, rest)) = html.strip_prefix('<').and_then(|html| html.split_once('>')) else {
        return false;
    };
    let first_tag = opening
        .split(|c: char| c.is_ascii_whitespace())
        .next()
        .unwrap_or_default();
    if !TAGS.contains(&first_tag) || opening.trim_end().ends_with('/') {
        return false;
    }
    let Some((body, closing)) = rest.rsplit_once("</") else {
        return false;
    };
    let last_tag = closing.strip_suffix('>').unwrap_or_default().trim_end();
    // A fragment can contain sibling blocks, such as a heading followed by a paragraph.
    TAGS.contains(&last_tag)
        && !body.trim().is_empty()
        && (first_tag == last_tag || body.contains(&format!("</{first_tag}>")))
}

fn looks_like_markdown(text: &str) -> bool {
    let mut lines = text.trim_start_matches('\u{feff}').lines().peekable();
    let mut fence = None;
    while let Some(line) = lines.next() {
        let line_start = line.trim_start_matches(' ');
        if line.len() - line_start.len() > 3 || line_start.starts_with('\t') {
            continue;
        }
        let line = line_start.trim_end();
        if let Some((marker, length)) = fence {
            if line.len() >= length && line.bytes().all(|byte| byte == marker) {
                return true;
            }
            continue;
        }
        if let Some(marker @ (b'`' | b'~')) = line.bytes().next() {
            let length = line.bytes().take_while(|&byte| byte == marker).count();
            if length >= 3 && (marker == b'~' || !line[length..].contains('`')) {
                fence = Some((marker, length));
                continue;
            }
        }

        let heading = line.trim_start_matches('#');
        let heading_level = line.len() - heading.len();
        if (1..=6).contains(&heading_level) && heading.starts_with([' ', '\t']) {
            return true;
        }
        if let Some((bold, _)) = line
            .strip_prefix("**")
            .and_then(|line| line.split_once("**"))
        {
            if !bold.is_empty() && bold == bold.trim() {
                return true;
            }
        }
        if line.contains('|')
            && lines
                .peek()
                .is_some_and(|next| is_table_delimiter(line, next))
        {
            return true;
        }
    }
    false
}

fn is_table_delimiter(header: &str, delimiter: &str) -> bool {
    let header_columns = header.trim().trim_matches('|').split('|').count();
    let cells = delimiter.trim().trim_matches('|').split('|');
    header_columns >= 2
        && cells.clone().count() == header_columns
        && cells.into_iter().all(|cell| {
            let dashes = cell.trim().trim_matches(':');
            dashes.len() >= 3 && dashes.bytes().all(|byte| byte == b'-')
        })
}
