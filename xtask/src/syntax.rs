use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Block, Expr, ExprCast, File, ImplItem, Item, ItemImpl, ItemMod, ItemTrait, Stmt};
use syn::{TraitItem, parse_file};

use crate::Violation;

/// Checks blank lines between statements and items, and chained `as` casts.
pub fn check(source: &str) -> Vec<Violation> {
    let mut checker = Checker {
        lines: source.lines().collect(),
        violations: Vec::new(),
    };

    match parse_file(source) {
        Ok(file) => checker.visit_file(&file),
        Err(error) => checker.violations.push(Violation {
            line: error.span().start().line,
            rule: "parse",
            message: error.to_string(),
        }),
    }

    checker.violations
}

struct Checker<'a> {
    lines: Vec<&'a str>,
    violations: Vec<Violation>,
}

impl Checker<'_> {
    fn require_blank_line(&mut self, previous: &impl Spanned, next: &impl Spanned) {
        let end = previous.span().end().line;
        let start = next.span().start().line;
        let between = self.lines.get(end..start.saturating_sub(1));

        if !between.is_some_and(|lines| lines.iter().any(|line| line.trim().is_empty())) {
            self.violations.push(Violation {
                line: start,
                rule: "readable-spacing",
                message: "Add a blank line before this.".into(),
            });
        }
    }

    fn space_items<T: Spanned>(&mut self, items: &[T], grouped: impl Fn(&T, &T) -> bool) {
        for pair in items.windows(2) {
            if !grouped(&pair[0], &pair[1]) {
                self.require_blank_line(&pair[0], &pair[1]);
            }
        }
    }
}

impl<'ast> Visit<'ast> for Checker<'_> {
    fn visit_file(&mut self, file: &'ast File) {
        self.space_items(&file.items, grouped_items);
        visit::visit_file(self, file);
    }

    fn visit_item_mod(&mut self, module: &'ast ItemMod) {
        if let Some((_, items)) = &module.content {
            self.space_items(items, grouped_items);
        }

        visit::visit_item_mod(self, module);
    }

    fn visit_item_impl(&mut self, block: &'ast ItemImpl) {
        self.space_items(&block.items, |previous, next| {
            matches!(
                (previous, next),
                (ImplItem::Const(_), ImplItem::Const(_)) | (ImplItem::Type(_), ImplItem::Type(_))
            ) && single_line(previous)
                && single_line(next)
        });

        visit::visit_item_impl(self, block);
    }

    fn visit_item_trait(&mut self, definition: &'ast ItemTrait) {
        self.space_items(&definition.items, |previous, next| {
            matches!(
                (previous, next),
                (TraitItem::Const(_), TraitItem::Const(_))
                    | (TraitItem::Type(_), TraitItem::Type(_))
            ) && single_line(previous)
                && single_line(next)
        });

        visit::visit_item_trait(self, definition);
    }

    fn visit_block(&mut self, block: &'ast Block) {
        for (index, pair) in block.stmts.windows(2).enumerate() {
            let (previous, next) = (&pair[0], &pair[1]);
            let is_tail = index + 2 == block.stmts.len() && matches!(next, Stmt::Expr(_, None));

            if is_tail
                || is_control_flow(next)
                || is_block_like(previous)
                || is_multiline_let(previous)
                || is_multiline_let(next)
            {
                self.require_blank_line(previous, next);
            }
        }

        visit::visit_block(self, block);
    }

    fn visit_expr_cast(&mut self, cast: &'ast ExprCast) {
        let mut inner = cast.expr.as_ref();

        while let Expr::Paren(paren) = inner {
            inner = &paren.expr;
        }

        if matches!(inner, Expr::Cast(_)) {
            self.violations.push(Violation {
                line: cast.span().start().line,
                rule: "no-chained-casts",
                message: "Chained `as` casts hide data loss. Use `From` or `TryFrom`.".into(),
            });
        }

        visit::visit_expr_cast(self, cast);
    }
}

fn single_line(node: &impl Spanned) -> bool {
    node.span().start().line == node.span().end().line
}

fn grouped_items(previous: &Item, next: &Item) -> bool {
    match (previous, next) {
        (Item::Use(_), Item::Use(_)) => true,
        (Item::Mod(_), Item::Mod(_))
        | (Item::Const(_), Item::Const(_))
        | (Item::ExternCrate(_), Item::ExternCrate(_)) => {
            single_line(previous) && single_line(next)
        }
        _ => false,
    }
}

fn is_multiline_let(statement: &Stmt) -> bool {
    matches!(statement, Stmt::Local(_)) && !single_line(statement)
}

fn is_block_like(statement: &Stmt) -> bool {
    matches!(
        statement,
        Stmt::Expr(
            Expr::If(_)
                | Expr::Match(_)
                | Expr::ForLoop(_)
                | Expr::While(_)
                | Expr::Loop(_)
                | Expr::Block(_)
                | Expr::Unsafe(_),
            _
        )
    )
}

fn is_control_flow(statement: &Stmt) -> bool {
    matches!(
        statement,
        Stmt::Expr(
            Expr::If(_)
                | Expr::Match(_)
                | Expr::ForLoop(_)
                | Expr::While(_)
                | Expr::Loop(_)
                | Expr::Return(_),
            _
        )
    )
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

    #[test]
    fn allows_grouped_lines() {
        let valid = [
            "use a;\nuse b;\n\nconst A: u8 = 1;\nconst B: u8 = 2;",
            "mod a;\nmod b;",
            "fn f() -> u8 {\n    let a = 1;\n    let b = 2;\n\n    a + b\n}",
            "fn f() {\n    let a = 1;\n    g(a);\n}",
        ];

        for source in valid {
            assert!(rules(source).is_empty(), "{source}");
        }
    }

    #[test]
    fn requires_blank_lines() {
        let invalid = [
            "fn a() {}\nfn b() {}",
            "use a;\nfn b() {}",
            "fn f() -> u8 {\n    let a = 1;\n    a\n}",
            "fn f() {\n    let a = 1;\n    if a > 0 {}\n}",
            "fn f() {\n    for _ in 0..1 {}\n    g();\n}",
            "fn f() {\n    let a = [\n        1,\n    ];\n    g(a);\n}",
            "impl A {\n    fn a() {}\n    fn b() {}\n}",
        ];

        for source in invalid {
            assert_eq!(rules(source), ["readable-spacing"], "{source}");
        }
    }

    #[test]
    fn rejects_chained_casts() {
        assert_eq!(
            rules("fn f(a: u32) -> u16 {\n    (a as u8) as u16\n}"),
            ["no-chained-casts"]
        );

        assert!(rules("fn f(a: u8) -> u16 {\n    a as u16\n}").is_empty());
    }
}
