use ra_ap_rustc_lexer::{DocStyle, FrontmatterAllowed, TokenKind, tokenize};

use crate::Violation;

const MAX_FN_WORDS: usize = 50;
const MAX_TYPE_WORDS: usize = 15;

struct Token<'a> {
    kind: TokenKind,
    text: &'a str,
    line: usize,
}

/// Checks comment placement, doc comment length and `static` items.
pub fn check(source: &str) -> Vec<Violation> {
    let tokens = lex(source);
    let mut violations = Vec::new();
    let mut index = 0;

    while let Some(token) = tokens.get(index) {
        match token.kind {
            TokenKind::LineComment { doc_style: None }
            | TokenKind::BlockComment {
                doc_style: None, ..
            } => violations.push(Violation {
                line: token.line,
                rule: "no-inline-comments",
                message: "Remove the comment. Make the code self-explanatory.".into(),
            }),
            _ if is_doc(token, DocStyle::Inner) => violations.push(misplaced(token.line)),
            _ if is_doc(token, DocStyle::Outer) => {
                index = check_doc_block(&tokens, index, &mut violations);
                continue;
            }
            TokenKind::Ident if token.text == "static" => violations.push(Violation {
                line: token.line,
                rule: "no-implicit-state",
                message: "A `static` is implicit shared state. Use `const` or pass the value in."
                    .into(),
            }),
            _ => {}
        }

        index += 1;
    }

    violations
}

fn lex(source: &str) -> Vec<Token<'_>> {
    let mut offset = 0;
    let mut line = 1;
    let mut tokens = Vec::new();

    for token in tokenize(source, FrontmatterAllowed::No) {
        let end = offset + token.len as usize;
        let text = &source[offset..end];

        if token.kind != TokenKind::Whitespace {
            tokens.push(Token {
                kind: token.kind,
                text,
                line,
            });
        }

        line += text.matches('\n').count();
        offset = end;
    }

    tokens
}

fn is_doc(token: &Token, style: DocStyle) -> bool {
    matches!(
        token.kind,
        TokenKind::LineComment { doc_style: Some(found) }
        | TokenKind::BlockComment { doc_style: Some(found), .. }
        if found == style
    )
}

fn misplaced(line: usize) -> Violation {
    Violation {
        line,
        rule: "doc-placement",
        message: "Only a fn, struct or trait takes a doc comment.".into(),
    }
}

/// Checks one doc block and returns the index of the token that it documents.
fn check_doc_block(tokens: &[Token], start: usize, violations: &mut Vec<Violation>) -> usize {
    let mut index = start;
    let mut lines = Vec::new();

    while let Some(token) = tokens.get(index) {
        if is_doc(token, DocStyle::Outer) {
            lines.extend(token.text.lines());
            index += 1;
        } else if token.kind == TokenKind::Pound {
            index = skip_group(
                tokens,
                index + 1,
                TokenKind::OpenBracket,
                TokenKind::CloseBracket,
            );
        } else {
            break;
        }
    }

    let item = skip_modifiers(tokens, index);
    let line = tokens[start].line;

    let max = match tokens.get(item).map(|token| token.text) {
        Some("fn") => MAX_FN_WORDS,
        Some("struct" | "trait") => MAX_TYPE_WORDS,
        _ => {
            violations.push(misplaced(line));

            return index;
        }
    };

    let count = count_words(&lines);

    if count > max {
        violations.push(Violation {
            line,
            rule: "max-doc-words",
            message: format!("The description has {count} words; the limit is {max}."),
        });
    }

    index
}

fn skip_group(tokens: &[Token], start: usize, open: TokenKind, close: TokenKind) -> usize {
    let mut depth = 0;

    for (index, token) in tokens.iter().enumerate().skip(start) {
        if token.kind == open {
            depth += 1;
        } else if token.kind == close {
            depth -= 1;
        }

        if depth == 0 {
            return index + 1;
        }
    }

    tokens.len()
}

fn skip_modifiers(tokens: &[Token], mut index: usize) -> usize {
    while let Some(token) = tokens.get(index) {
        match token.text {
            "pub" => {
                index += 1;

                if tokens
                    .get(index)
                    .is_some_and(|next| next.kind == TokenKind::OpenParen)
                {
                    index = skip_group(tokens, index, TokenKind::OpenParen, TokenKind::CloseParen);
                }
            }
            "const" | "async" | "unsafe" | "extern" | "default" => index += 1,
            _ if matches!(token.kind, TokenKind::Literal { .. }) => index += 1,
            _ => break,
        }
    }

    index
}

/// Counts description words, stopping at the first section heading such as `# Errors`.
fn count_words(lines: &[&str]) -> usize {
    lines
        .iter()
        .map(|line| {
            line.trim()
                .trim_start_matches("///")
                .trim_start_matches("/**")
                .trim_start_matches('*')
                .trim()
        })
        .take_while(|line| !line.starts_with("# "))
        .flat_map(str::split_whitespace)
        .filter(|word| word.chars().any(char::is_alphanumeric))
        .count()
}

#[cfg(test)]
mod tests {
    use super::check;

    fn rules(source: &str) -> Vec<&'static str> {
        check(source)
            .into_iter()
            .map(|violation| violation.rule)
            .collect()
    }

    fn words(count: usize) -> String {
        vec!["word"; count].join(" ")
    }

    #[test]
    fn allows_docs_on_fn_struct_and_trait() {
        let valid = [
            "/// Adds.\nfn add() {}",
            "/// Adds.\npub(crate) const fn add() {}",
            "/// Adds.\npub unsafe extern \"C\" fn add() {}",
            "/// A user.\n#[derive(Debug)]\npub struct User;",
            "/// Runs.\npub trait Run {\n    /// Runs once.\n    async fn run(&self);\n}",
            "const URL: &'static str = \"https://example.com /* no */\";",
        ];

        for source in valid {
            assert!(rules(source).is_empty(), "{source}");
        }
    }

    #[test]
    fn rejects_other_comments() {
        for source in [
            "// add one\nfn f() {}",
            "fn f() { /* loop */ }",
            "const A: u8 = 1; // one",
        ] {
            assert_eq!(rules(source), ["no-inline-comments"], "{source}");
        }
    }

    #[test]
    fn rejects_docs_elsewhere() {
        for source in [
            "/// The limit.\nconst A: u8 = 1;",
            "struct User {\n    /// The name.\n    name: String,\n}",
            "/// A kind.\nenum Kind {}",
            "//! A module.\nfn f() {}",
            "fn f() {\n    /// The limit.\n    let a = 1;\n}",
        ] {
            assert_eq!(rules(source), ["doc-placement"], "{source}");
        }
    }

    #[test]
    fn limits_description_words() {
        let allowed = [
            format!("/// {}\nfn f() {{}}", words(50)),
            format!("/// {}\nstruct A;", words(15)),
            format!(
                "/// Adds.\n///\n/// # Errors\n/// {}\nfn f() {{}}",
                words(60)
            ),
        ];

        let rejected = [
            format!("/// {}\nfn f() {{}}", words(51)),
            format!("/// {}\ntrait A {{}}", words(16)),
            format!("/// {}\n/// {}\nfn f() {{}}", words(30), words(30)),
        ];

        for source in allowed {
            assert!(rules(&source).is_empty(), "{source}");
        }

        for source in rejected {
            assert_eq!(rules(&source), ["max-doc-words"], "{source}");
        }
    }

    #[test]
    fn rejects_statics() {
        assert_eq!(rules("static mut A: u8 = 1;"), ["no-implicit-state"]);
        assert!(rules("fn f(a: &'static str) {}").is_empty());
    }
}
