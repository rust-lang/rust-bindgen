//! Utilities for manipulating C/C++ comments.

/// The type of a comment.
#[derive(Debug, PartialEq, Eq)]
enum Kind {
    /// A `///` comment, or something of the like.
    /// All lines in a comment should start with the same symbol.
    SingleLines,
    /// A `/**` comment, where each other line can start with `*` and the
    /// entire block ends with `*/`.
    MultiLine,
}

/// Preprocesses a C/C++ comment so that it is a valid Rust comment.
pub(crate) fn preprocess(comment: &str) -> String {
    match kind(comment) {
        Some(Kind::SingleLines) => preprocess_single_lines(comment),
        Some(Kind::MultiLine) => preprocess_multi_line(comment),
        None => comment.to_owned(),
    }
}

/// Gets the kind of the doc comment, if it is one.
fn kind(comment: &str) -> Option<Kind> {
    if comment.starts_with("/*") {
        Some(Kind::MultiLine)
    } else if comment.starts_with("//") {
        Some(Kind::SingleLines)
    } else {
        None
    }
}

/// Preprocesses multiple single line comments.
///
/// Handles lines starting with both `//` and `///`.
fn preprocess_single_lines(comment: &str) -> String {
    debug_assert!(comment.starts_with("//"), "comment is not single line");

    // Clang can append a block comment whose body contains literal slashes.
    let mut seen_block = false;
    let lines: Vec<_> = comment
        .lines()
        .map(|line| {
            let line = line.trim();
            seen_block |= line.starts_with("/*");
            if seen_block {
                return line.trim_start_matches('/');
            }
            line.strip_prefix("///<")
                .or_else(|| line.strip_prefix("//!<"))
                .unwrap_or_else(|| line.trim_start_matches('/'))
        })
        .collect();
    lines.join("\n")
}

fn preprocess_multi_line(comment: &str) -> String {
    let comment = comment.trim_end_matches('/').trim_end_matches('*');

    // Strip any potential `*` characters preceding each line.
    let mut lines: Vec<_> = comment
        .lines()
        .enumerate()
        .map(|(i, line)| {
            let mut line = line.trim();
            if i == 0 {
                // Doxygen's trailing marker belongs to the opener only.
                if let Some(body) = line
                    .strip_prefix("/**<")
                    .or_else(|| line.strip_prefix("/*!<"))
                {
                    return body;
                }
                line = line.trim_start_matches('/');
            }
            line.trim_start_matches('*').trim_start_matches('!')
        })
        .skip_while(|line| line.trim().is_empty()) // Skip the first empty lines.
        .collect();

    // Remove the trailing line corresponding to the `*/`.
    if lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }

    lines.join("\n")
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn picks_up_single_and_multi_line_doc_comments() {
        assert_eq!(kind("/// hello"), Some(Kind::SingleLines));
        assert_eq!(kind("/** world */"), Some(Kind::MultiLine));
    }

    #[test]
    fn processes_single_lines_correctly() {
        assert_eq!(preprocess("///"), "");
        assert_eq!(preprocess("/// hello"), " hello");
        assert_eq!(preprocess("// hello"), " hello");
        assert_eq!(preprocess("//    hello"), "    hello");
    }

    #[test]
    fn removes_trailing_doc_markers() {
        assert_eq!(preprocess("///< first\n//!< second"), " first\n second");
        assert_eq!(preprocess("/**< field */"), " field");
        assert_eq!(preprocess("/*!<\n * field\n */"), " field");
    }

    #[test]
    fn keeps_angle_brackets_in_doc_text() {
        assert_eq!(preprocess("///< <tag>"), " <tag>");
        assert_eq!(preprocess("/**<<tag> */"), "<tag>");
        assert_eq!(preprocess("/// <tag>"), " <tag>");
        assert_eq!(preprocess("/** text\n *<tag>\n */"), " text\n<tag>");

        let mixed = "/// Intro\n/** Example:\n    ///< sample\n */";
        assert!(preprocess(mixed).contains("< sample"));
    }

    #[test]
    fn processes_multi_lines_correctly() {
        assert_eq!(preprocess("/**/"), "");

        assert_eq!(
            preprocess("/** hello \n * world \n * foo \n */"),
            " hello\n world\n foo"
        );

        assert_eq!(
            preprocess("/**\nhello\n*world\n*foo\n*/"),
            "hello\nworld\nfoo"
        );
    }
}
