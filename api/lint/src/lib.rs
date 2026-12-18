use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};

pub const ALLOWED_PREFIX: &str = "// @ael-label ";

#[derive(Debug, PartialEq, Eq)]
pub struct Comment {
    pub line: usize,
    pub text: String,
}

pub fn comments(source: &str) -> Vec<Comment> {
    let mut found = Vec::new();
    let mut offset = 0;
    for token in tokenize(source, FrontmatterAllowed::No) {
        let end = offset + token.len as usize;
        let is_comment = matches!(
            token.kind,
            TokenKind::LineComment { .. } | TokenKind::BlockComment { .. }
        );
        let text = &source[offset..end];
        if is_comment && !text.starts_with(ALLOWED_PREFIX) {
            found.push(Comment {
                line: source[..offset].matches('\n').count() + 1,
                text: text.to_owned(),
            });
        }
        offset = end;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(source: &str) -> Vec<usize> {
        comments(source).iter().map(|c| c.line).collect()
    }

    #[test]
    fn finds_every_comment_kind() {
        let source = "//! inner\n/// outer\nfn f() {}\n// line\nlet x = 1; // trailing\n/* block */\n/** doc */\n";
        assert_eq!(lines(source), vec![1, 2, 4, 5, 6, 7]);
    }

    #[test]
    fn ignores_comment_markers_in_literals() {
        let source = "let a = \"http://x\";\nlet b = r#\"/* no */\"#;\nlet c = '/';\n";
        assert_eq!(comments(source), vec![]);
    }

    #[test]
    fn allows_ael_labels_only() {
        let source = "    // @ael-label p001\n// @ael-labelled\n";
        assert_eq!(
            comments(source),
            vec![Comment {
                line: 2,
                text: "// @ael-labelled".to_owned()
            }]
        );
    }
}
