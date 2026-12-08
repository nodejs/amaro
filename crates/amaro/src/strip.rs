//! SWC Next adapter for fixed-width TypeScript stripping.

use crate::options::{Options, TransformOutput};
use swc_common::{
    errors::{DiagnosticId, Handler},
    sync::Lrc,
    BytePos, FileName, SourceMap, Span,
};
use swc_next_allocator::Allocator;
use swc_next_ecma_ast::{
    Ast, AstNode, GetSpan, NodeId, NodeKind, TsModuleDeclaration, TsModuleDeclarationKind,
};
use swc_next_ecma_parser::{CommentMode, NoTokenParserConfig, Options as ParserOptions, Parser};
use swc_next_type_strip::{
    strip_types, Diagnostic, Lang, SourceType, UnsupportedSyntax, UnsupportedSyntaxKind,
};

const BOM: char = '\u{feff}';

/// Amaro error code of a diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ErrorCode {
    InvalidSyntax,
    UnsupportedSyntax,
}

impl ErrorCode {
    fn as_str(self) -> &'static str {
        match self {
            Self::InvalidSyntax => "InvalidSyntax",
            Self::UnsupportedSyntax => "UnsupportedSyntax",
        }
    }
}

/// The error of [`operate`]. The diagnostics are in the [`Handler`].
#[derive(Debug)]
pub struct Reported;

pub fn operate(
    cm: &Lrc<SourceMap>,
    handler: &Handler,
    mut input: String,
    options: Options,
) -> Result<TransformOutput, Reported> {
    // `SourceMap::new_source_file` removes a leading BOM, so diagnostic
    // offsets are only valid for text without it. A BOM before a hashbang
    // also makes the output invalid JavaScript. `swc_ts_fast_strip` removed
    // it from the output too.
    if input.starts_with(BOM) {
        input.drain(..BOM.len_utf8());
    }

    let parser_options = ParserOptions {
        source_type: match options.module {
            Some(true) => SourceType::Module,
            Some(false) => SourceType::Script,
            None => SourceType::Unambiguous,
        },
        lang: if options.parser.tsx {
            Lang::Tsx
        } else {
            Lang::Ts
        },
        preserve_parens: true,
        comments: CommentMode::None,
        ..ParserOptions::default()
    };
    // Parse once and reuse the AST for both type stripping and Amaro's
    // additional syntax checks.
    let allocator = Allocator::default();
    let parsed = Parser::init(&allocator, &input, parser_options, NoTokenParserConfig).parse();
    let output = strip_types(&parsed.ast);

    let mut diagnostics = Vec::new();
    if let Some(unsupported) = output.unsupported_syntax {
        diagnostics.push(classify(unsupported));
    }
    if parsed.diagnostics.is_empty() {
        // SAFETY: All handles come from this AST, which is never mutated.
        let ast = unsafe { parsed.ast.ast() };
        validate(ast, &options, &mut diagnostics);
    } else {
        let parsed_diagnostics = parsed.diagnostics.into_iter();
        let parsed_diagnostics =
            parsed_diagnostics.map(|diagnostic| (ErrorCode::InvalidSyntax, diagnostic));
        diagnostics.extend(parsed_diagnostics);
    }
    report(cm, handler, &input, &options, diagnostics)?;

    Ok(TransformOutput {
        code: output.code.into_owned(),
    })
}

/// Converts a `strip_types` rejection into an Amaro diagnostic with its error code.
///
/// Only non-erasable TypeScript syntax reports `UnsupportedSyntax`. Unsafe
/// directive prologue changes report `InvalidSyntax`.
fn classify(unsupported: UnsupportedSyntax) -> (ErrorCode, Diagnostic) {
    let mut diagnostic = Diagnostic::from(unsupported);
    if unsupported.kind == UnsupportedSyntaxKind::DirectivePrologueChange {
        return (ErrorCode::InvalidSyntax, diagnostic);
    }
    // Amaro reports only the message, so add the fix, for example
    // ``Use `expr as T` instead.``, to it, as for the deprecated `module`
    // keyword. Parser help text refers to the snippet, so it is not added.
    if let Some(help) = diagnostic.help.take() {
        diagnostic.message = format!("{}. {help}", diagnostic.message).into();
    }
    (ErrorCode::UnsupportedSyntax, diagnostic)
}

/// Adds errors for syntax that SWC Next accepts but Amaro rejects.
fn validate(ast: &Ast<'_>, options: &Options, diagnostics: &mut Vec<(ErrorCode, Diagnostic)>) {
    // SWC Next accepts import and export declarations in scripts, so check
    // top-level statements here.
    if options.module == Some(false) {
        for statement in ast.root_program().body(ast).iter() {
            let statement = ast.get_node_in_sub_range(statement);
            if statement.is_module_indicator(ast) {
                diagnostics.push((
                    ErrorCode::InvalidSyntax,
                    Diagnostic::error(
                        "Import and export declarations are not allowed in scripts",
                        statement.span(ast),
                    ),
                ));
            }
        }
    }

    // Keep Amaro's restriction on the deprecated identifier-named `module`
    // declaration. String-named ambient modules remain supported.
    if options.deprecated_ts_module_as_error.unwrap_or_default() {
        for node_id in node_ids_of_kind(ast, NodeKind::TsModuleDeclaration) {
            // SAFETY: `node_kinds` identifies this node as `TsModuleDeclaration`.
            let node = unsafe { TsModuleDeclaration::from_node_id_unchecked(node_id) };
            if node.kind(ast) == TsModuleDeclarationKind::Module
                && !node.id(ast).is_string_literal(ast)
            {
                diagnostics.push((
                    ErrorCode::UnsupportedSyntax,
                    Diagnostic::error(
                        "`module` keyword is not supported. Use `namespace` instead.",
                        node.span(ast),
                    ),
                ));
            }
        }
    }

    // SWC Next always parses decorators, so honor `parser.decorators` here.
    if !options.parser.decorators {
        for node_id in node_ids_of_kind(ast, NodeKind::Decorator) {
            let start = ast.span(node_id).start;
            diagnostics.push((
                ErrorCode::InvalidSyntax,
                Diagnostic::error(
                    "Unexpected token '@'",
                    swc_next_type_strip::Span::new(start, start + 1),
                ),
            ));
        }
    }
}

fn node_ids_of_kind<'a>(ast: &'a Ast<'_>, target: NodeKind) -> impl Iterator<Item = NodeId> + 'a {
    const { assert!(std::mem::size_of::<NodeKind>() == 1) };
    let kinds = &ast.node_kinds().raw;
    // SAFETY: `NodeKind` is `#[repr(u8)]`.
    let bytes = unsafe { std::slice::from_raw_parts(kinds.as_ptr().cast::<u8>(), kinds.len()) };
    memchr::memchr_iter(target as u8, bytes).map(NodeId::from_usize)
}

fn report(
    cm: &Lrc<SourceMap>,
    handler: &Handler,
    input: &str,
    options: &Options,
    mut diagnostics: Vec<(ErrorCode, Diagnostic)>,
) -> Result<(), Reported> {
    if diagnostics.is_empty() {
        return Ok(());
    }

    // Callers report the first diagnostic, so keep source order across the
    // `strip_types` diagnostics and the ones added by `validate`.
    diagnostics.sort_by_key(|(_, diagnostic)| (diagnostic.span.start, diagnostic.span.end));

    let filename = options
        .filename
        .clone()
        .map_or(FileName::Anon, |name| FileName::Real(name.into()));
    let file = cm.new_source_file(filename.into(), input.to_owned());
    // `new_source_file` removes one more BOM if `input` starts with a second
    // one, so map the offsets into the text that it keeps.
    let src: &str = &file.src;
    let removed = input.len() - src.len();
    // Snippet rendering slices the source and panics, which aborts in
    // WebAssembly, if a span does not fall on character boundaries.
    let position = |offset: u32, round_up: bool| {
        let offset = (offset as usize).saturating_sub(removed).min(src.len());
        let offset = if round_up {
            src.ceil_char_boundary(offset)
        } else {
            src.floor_char_boundary(offset)
        };
        BytePos(file.start_pos.0 + offset as u32)
    };
    for (code, diagnostic) in diagnostics {
        let lo = position(diagnostic.span.start, false);
        let hi = position(diagnostic.span.end, true).max(lo);
        // `strip_types` prefixes its own messages with the JavaScript error
        // type, but parser messages have no prefix. Amaro's JavaScript errors
        // add the type already.
        let message = diagnostic.message.as_ref();
        let message = message.strip_prefix("SyntaxError: ").unwrap_or(message);
        handler
            .struct_span_err(Span::new(lo, hi), message)
            .code(DiagnosticId::Error(code.as_str().into()))
            .emit();
    }
    Err(Reported)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(
        source: &str,
        options: Options,
    ) -> Result<TransformOutput, Vec<crate::JsonDiagnostic>> {
        let cm = Lrc::new(SourceMap::default());
        crate::try_with_json_handler(cm.clone(), |handler| {
            operate(&cm, handler, source.into(), options)
        })
    }

    #[test]
    fn preserves_source_positions() {
        let source = "const value: '😀' = 'ok';\r\nvalue;";
        let result = strip(source, Options::default()).unwrap_or_else(|_| panic!("strip failed"));
        assert_eq!(result.code, "const value       = 'ok';\r\nvalue;");
        assert_eq!(
            result.code.encode_utf16().count(),
            source.encode_utf16().count()
        );
    }

    #[test]
    fn reports_errors_without_returning_recovery_output() {
        let errors = strip("enum Value { A }", Options::default()).err().unwrap();
        assert_eq!(errors[0].code.as_deref(), Some("UnsupportedSyntax"));
        assert_eq!(errors[0].start_line, Some(1));
        assert_eq!(
            errors[0].message,
            "TypeScript enum declarations are not supported in type stripping"
        );

        let errors = strip("const value;", Options::default()).err().unwrap();
        assert_eq!(errors[0].code.as_deref(), Some("InvalidSyntax"));
    }

    #[test]
    fn classifies_unsupported_syntax() {
        for (source, message) in [
            ("enum Value { A }", "TypeScript enum declarations"),
            (
                "namespace N { let x; }",
                "TypeScript namespace declarations",
            ),
            // An error inside a namespace keeps its own kind.
            (
                "namespace N { const enum E { A } }",
                "TypeScript enum declarations",
            ),
            (
                "import fs = require('fs');",
                "TypeScript `import =` declarations",
            ),
            (
                "import type T = require('t');",
                "TypeScript `import =` declarations",
            ),
            ("export = value;", "TypeScript `export =` assignments"),
            (
                "class C { constructor(public x: number) {} }",
                "TypeScript parameter properties",
            ),
            ("<number>value;", "TypeScript angle-bracket type assertions"),
        ] {
            let errors = strip(source, Options::default()).err().unwrap();
            assert_eq!(errors.len(), 1, "{source:?}");
            assert_eq!(
                errors[0].code.as_deref(),
                Some("UnsupportedSyntax"),
                "{source:?}"
            );
            assert!(
                errors[0].message.starts_with(message),
                "{source:?}: {}",
                errors[0].message
            );
        }

        // The help text of a type assertion is added to the message.
        let errors = strip("<number>value;", Options::default()).err().unwrap();
        assert_eq!(
            errors[0].message,
            "TypeScript angle-bracket type assertions are not supported in type stripping. Use \
             `expr as T` instead."
        );

        // Other `strip_types` errors are invalid syntax.
        for source in ["'use strict' as any;", "let x = ;"] {
            let errors = strip(source, Options::default()).err().unwrap();
            assert_eq!(
                errors[0].code.as_deref(),
                Some("InvalidSyntax"),
                "{source:?}"
            );
        }
    }

    #[test]
    fn removes_a_leading_bom() {
        let result = strip("\u{feff}const value: number = 1;", Options::default())
            .unwrap_or_else(|_| panic!("strip failed"));
        assert_eq!(result.code, "const value         = 1;");

        // A BOM before a hashbang is not valid JavaScript.
        let result = strip(
            "\u{feff}#!/usr/bin/env node\nconst value: number = 1;",
            Options::default(),
        )
        .unwrap_or_else(|_| panic!("strip failed"));
        assert_eq!(result.code, "#!/usr/bin/env node\nconst value         = 1;");

        // Diagnostics use positions in the text after the BOM.
        let errors = strip("\u{feff}enum Value { A }", Options::default())
            .err()
            .unwrap();
        assert_eq!(errors[0].code.as_deref(), Some("UnsupportedSyntax"));
        assert_eq!(errors[0].start_column, Some(0));

        // An offset shifted by the BOM must not split a character.
        let source = "const value = '\u{1d4b3}' }";
        let errors = strip(&format!("\u{feff}{source}"), Options::default())
            .err()
            .unwrap();
        let expected = strip(source, Options::default()).err().unwrap();
        assert_eq!(errors[0].code.as_deref(), Some("InvalidSyntax"));
        assert_eq!(errors[0].start_line, expected[0].start_line);
        assert_eq!(errors[0].start_column, expected[0].start_column);
        assert_eq!(errors[0].end_column, expected[0].end_column);

        // `SourceMap` removes a second BOM, which must not shift positions.
        for source in ["enum Value { A }", "let value: number = ;"] {
            let errors = strip(&format!("\u{feff}\u{feff}{source}"), Options::default())
                .err()
                .unwrap();
            let expected = strip(source, Options::default()).err().unwrap();
            assert_eq!(errors[0].code, expected[0].code, "{source:?}");
            assert_eq!(
                errors[0].start_column, expected[0].start_column,
                "{source:?}"
            );
            assert_eq!(errors[0].end_column, expected[0].end_column, "{source:?}");
        }
    }

    #[test]
    fn reports_the_first_error_in_source_order() {
        let options = Options {
            deprecated_ts_module_as_error: Some(true),
            ..Default::default()
        };
        let errors = strip(
            "module Types { export type A = 1 }\nenum Value { A }",
            options,
        )
        .err()
        .unwrap();
        assert_eq!(errors.len(), 2);
        assert_eq!(errors[0].start_line, Some(1));
        assert!(errors[0].message.starts_with("`module` keyword"));
        assert_eq!(errors[1].start_line, Some(2));

        let options = Options {
            module: Some(false),
            ..Default::default()
        };
        let errors = strip("import value from 'value';\nenum Value { A }", options)
            .err()
            .unwrap();
        assert_eq!(errors.len(), 2);
        assert_eq!(errors[0].code.as_deref(), Some("InvalidSyntax"));
        assert_eq!(errors[0].start_line, Some(1));
        assert_eq!(errors[1].code.as_deref(), Some("UnsupportedSyntax"));

        // Recoverable parse errors must not hide an earlier unsupported-syntax diagnostic.
        let errors = strip("enum E { A }\nconst x;", Options::default())
            .err()
            .unwrap();
        assert_eq!(errors.len(), 2);
        assert_eq!(errors[0].code.as_deref(), Some("UnsupportedSyntax"));
        assert_eq!(errors[0].start_line, Some(1));
        assert_eq!(errors[1].code.as_deref(), Some("InvalidSyntax"));
        assert_eq!(errors[1].start_line, Some(2));
    }

    #[test]
    fn forwards_module_and_filename_options() {
        let options = Options {
            module: Some(false),
            filename: Some("input.ts".into()),
            ..Default::default()
        };
        let errors = strip("export const value: number = 1;", options)
            .err()
            .unwrap();
        assert_eq!(errors[0].filename.as_deref(), Some("input.ts"));

        let options = Options {
            module: Some(true),
            ..Default::default()
        };
        assert!(strip("export const value: number = 1;", options).is_ok());
    }

    #[test]
    fn honors_the_decorators_option() {
        let source = "class A { @dec method() {} }\n@dec class B {}";
        assert!(strip(source, Options::default()).is_ok());

        let options = Options {
            parser: swc_ecma_parser::TsSyntax {
                decorators: false,
                ..Default::default()
            },
            ..Default::default()
        };
        let errors = strip(source, options).err().unwrap();
        assert_eq!(errors.len(), 2);
        assert_eq!(errors[0].code.as_deref(), Some("InvalidSyntax"));
        assert_eq!(errors[0].start_line, Some(1));
        assert_eq!(errors[0].start_column, Some(10));
        assert_eq!(errors[1].start_line, Some(2));
    }

    #[test]
    fn preserves_deprecated_module_option() {
        let source = "module Types { export type Value = number }";
        assert!(strip(source, Options::default()).is_ok());

        let options = Options {
            deprecated_ts_module_as_error: Some(true),
            ..Default::default()
        };
        let errors = strip(source, options).err().unwrap();
        assert_eq!(errors[0].code.as_deref(), Some("UnsupportedSyntax"));

        let options = Options {
            deprecated_ts_module_as_error: Some(true),
            ..Default::default()
        };
        assert!(strip(
            "declare module 'types' { export type Value = number }",
            options
        )
        .is_ok());
    }

    #[test]
    fn honors_the_decorators_option_in_cover_grammar() {
        let options = Options {
            parser: swc_ecma_parser::TsSyntax {
                decorators: false,
                ..Default::default()
            },
            ..Default::default()
        };
        let errors = strip("({ a = @dec class {} }) => a", options)
            .err()
            .unwrap();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].code.as_deref(), Some("InvalidSyntax"));
    }

    #[test]
    fn skips_validation_after_parse_errors() {
        let options = Options {
            module: Some(false),
            deprecated_ts_module_as_error: Some(true),
            parser: swc_ecma_parser::TsSyntax {
                decorators: false,
                ..Default::default()
            },
            ..Default::default()
        };
        let errors = strip(
            "import 'a';\n@dec class A {}\nmodule M {}\nlet x = ;",
            options,
        )
        .err()
        .unwrap();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].code.as_deref(), Some("InvalidSyntax"));
    }

    #[test]
    fn keeps_deprecated_module_errors_for_edge_cases() {
        let options = || Options {
            deprecated_ts_module_as_error: Some(true),
            ..Default::default()
        };
        let code = |source: &str| {
            strip(source, options())
                .err()
                .map(|errors| errors[0].code.clone().unwrap())
        };

        for source in [
            "module Foo { export type A = 1 }",
            "module /* c */ Foo { export type A = 1 }",
            "module A.B { export type A = 1 }",
            "declare module Foo { export type A = 1 }",
            "export module Foo { export type A = 1 }",
            "namespace X { module Y { export type A = 1 } }",
            "module Ñ { export type A = 1 }",
            "module \\u0046oo { export type A = 1 }",
            "module\u{a0}Foo { export type A = 1 }",
            "const value: '😀' = 1;\nmodule Foo { export type A = 1 }",
            "const value: '😀' = 1; // module x\nmodule Foo { export type A = 1 }",
            "module Foo { export const value = 1 }",
            "const a = 1\nmodule Foo { export type A = 1 }",
            "export declare module Foo { export type A = 1 }",
        ] {
            assert_eq!(
                code(source).as_deref(),
                Some("UnsupportedSyntax"),
                "{source:?}"
            );
        }

        for source in [
            "declare module \"foo\" { export type A = 1 }",
            "module.exports = 1; const m = require(\"node:module\");",
            "// this module handles requests\nconst value: number = 1;",
            "namespace module { export type A = 1 }",
        ] {
            assert_eq!(code(source), None, "{source:?}");
        }
    }
}
