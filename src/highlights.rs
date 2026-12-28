use zed_extension_api::{
    lsp::{Completion, CompletionKind, Symbol, SymbolKind},
    CodeLabel, CodeLabelSpan,
};

fn completion_highlight_name(kind: Option<CompletionKind>) -> Option<&'static str> {
    match kind? {
        CompletionKind::Function => Some("function"),
        CompletionKind::Method | CompletionKind::Constructor => Some("function.method"),
        CompletionKind::Struct
        | CompletionKind::Enum
        | CompletionKind::Interface
        | CompletionKind::Class
        | CompletionKind::TypeParameter => Some("type"),
        CompletionKind::Constant | CompletionKind::EnumMember => Some("constant"),
        CompletionKind::Field | CompletionKind::Property => Some("property"),
        CompletionKind::Keyword => Some("keyword"),
        CompletionKind::Variable => Some("variable"),
        CompletionKind::Module => Some("type"),
        _ => None,
    }
}

/// Formats syntax-highlighted completion labels matching `languages/lin/highlights.scm`
/// and `languages/lins/highlights.scm`.
pub fn label_for_completion(completion: Completion) -> Option<CodeLabel> {
    let highlight = completion_highlight_name(completion.kind).map(ToString::to_string);
    let label_len = completion.label.len();

    let mut spans = vec![CodeLabelSpan::literal(completion.label.clone(), highlight)];
    let mut code = completion.label;

    if let Some(detail) = completion.detail.filter(|d| !d.trim().is_empty()) {
        spans.push(CodeLabelSpan::literal(" ", None));
        spans.push(CodeLabelSpan::literal(
            detail.clone(),
            Some("comment".to_string()),
        ));
        code.push(' ');
        code.push_str(&detail);
    }

    Some(CodeLabel {
        code,
        spans,
        filter_range: (0..label_len).into(),
    })
}

fn symbol_keyword_and_highlight(kind: SymbolKind) -> Option<(&'static str, &'static str)> {
    match kind {
        SymbolKind::Function | SymbolKind::Method | SymbolKind::Constructor => {
            Some(("fun ", "function"))
        }
        SymbolKind::Struct | SymbolKind::Class => Some(("struct ", "type")),
        SymbolKind::Enum => Some(("enum ", "type")),
        SymbolKind::Interface => Some(("trait ", "type")),
        SymbolKind::Constant => Some(("const ", "constant")),
        SymbolKind::Module | SymbolKind::Namespace | SymbolKind::Package => {
            Some(("import ", "type"))
        }
        SymbolKind::Variable => Some(("let ", "variable")),
        SymbolKind::Field | SymbolKind::Property => Some(("", "property")),
        SymbolKind::EnumMember => Some((".", "constant")),
        _ => None,
    }
}

/// Formats syntax-highlighted workspace and outline symbol labels for Lin and Lin Spec.
pub fn label_for_symbol(symbol: Symbol) -> Option<CodeLabel> {
    let (prefix, name_highlight) = symbol_keyword_and_highlight(symbol.kind)?;
    let mut spans = Vec::new();
    let mut code = String::new();

    if !prefix.is_empty() {
        let kw_highlight = if prefix == "." {
            "punctuation.delimiter"
        } else {
            "keyword"
        };
        spans.push(CodeLabelSpan::literal(
            prefix,
            Some(kw_highlight.to_string()),
        ));
        code.push_str(prefix);
    }

    let filter_start = code.len();
    spans.push(CodeLabelSpan::literal(
        symbol.name.clone(),
        Some(name_highlight.to_string()),
    ));
    code.push_str(&symbol.name);
    let filter_end = code.len();

    Some(CodeLabel {
        code,
        spans,
        filter_range: (filter_start..filter_end).into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_completion_label_with_detail() {
        let comp = Completion {
            label: "ReadU32Be".to_string(),
            label_details: None,
            detail: Some("(Slice[U8], I64) -> U32".to_string()),
            kind: Some(CompletionKind::Function),
            insert_text_format: None,
        };
        let label = label_for_completion(comp).expect("expected label");
        assert_eq!(label.code, "ReadU32Be (Slice[U8], I64) -> U32");
        assert_eq!(label.filter_range.start, 0);
        assert_eq!(label.filter_range.end, "ReadU32Be".len() as u32);
        assert_eq!(label.spans.len(), 3);
    }

    #[test]
    fn builds_symbol_label_for_struct_and_fun() {
        let sym = Symbol {
            kind: SymbolKind::Struct,
            name: "KeyDecoder".to_string(),
        };
        let label = label_for_symbol(sym).expect("expected symbol label");
        assert_eq!(label.code, "struct KeyDecoder");
        assert_eq!(label.filter_range.start, "struct ".len() as u32);
        assert_eq!(label.filter_range.end, "struct KeyDecoder".len() as u32);
    }

    #[test]
    fn builds_keyword_completion_and_module_symbol_labels() {
        let comp = Completion {
            label: "ensures".to_string(),
            label_details: None,
            detail: None,
            kind: Some(CompletionKind::Keyword),
            insert_text_format: None,
        };
        let label = label_for_completion(comp).expect("expected keyword label");
        assert_eq!(label.code, "ensures");
        assert_eq!(label.filter_range.start, 0);
        assert_eq!(label.filter_range.end, "ensures".len() as u32);
        assert_eq!(label.spans.len(), 1);

        let sym = Symbol {
            kind: SymbolKind::Module,
            name: "std.math".to_string(),
        };
        let sym_label = label_for_symbol(sym).expect("expected module symbol label");
        assert_eq!(sym_label.code, "import std.math");
        assert_eq!(sym_label.filter_range.start, "import ".len() as u32);
        assert_eq!(sym_label.filter_range.end, "import std.math".len() as u32);
    }
}
