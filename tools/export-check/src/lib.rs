use proc_macro2::{Delimiter, Group, LineColumn, TokenStream, TokenTree};
use toml_parser::lexer::TokenKind;
use toml_parser::Source;

pub fn rust_faults(source: &str, export: &str) -> Vec<String> {
    let tokens = match export.parse::<TokenStream>() {
        Ok(t) => t,
        Err(e) => return vec![format!("does not lex: {e}")],
    };
    let mut out = outside_tokens(export, &tokens);
    let bare = without_docs(tokens.clone()).to_string();
    if bare != tokens.to_string() {
        out.push("a doc comment is left".to_string());
    }
    match source.parse::<TokenStream>() {
        Ok(s) if without_docs(s.clone()).to_string() == bare => {}
        Ok(_) => out.push("its tokens differ from the source's without comments".to_string()),
        Err(e) => out.push(format!("the source does not lex: {e}")),
    }
    out
}

fn is_doc(g: &Group) -> bool {
    g.delimiter() == Delimiter::Bracket && matches!(g.stream().into_iter().next(), Some(TokenTree::Ident(i)) if i == "doc")
}

fn without_docs(stream: TokenStream) -> TokenStream {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    let mut out = Vec::with_capacity(tokens.len());
    let mut i = 0;
    while i < tokens.len() {
        if matches!(&tokens[i], TokenTree::Punct(p) if p.as_char() == '#') {
            let at = i + 1 + usize::from(matches!(tokens.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == '!'));
            if matches!(tokens.get(at), Some(TokenTree::Group(g)) if is_doc(g)) {
                i = at + 1;
                continue;
            }
        }
        out.push(match &tokens[i] {
            TokenTree::Group(g) => TokenTree::Group(Group::new(g.delimiter(), without_docs(g.stream()))),
            t => t.clone(),
        });
        i += 1;
    }
    out.into_iter().collect()
}

fn spans(stream: TokenStream, out: &mut Vec<(LineColumn, LineColumn)>) {
    for t in stream {
        match t {
            TokenTree::Group(g) => {
                out.push((g.span_open().start(), g.span_open().end()));
                spans(g.stream(), out);
                out.push((g.span_close().start(), g.span_close().end()));
            }
            t => out.push((t.span().start(), t.span().end())),
        }
    }
}

fn outside_tokens(text: &str, tokens: &TokenStream) -> Vec<String> {
    let lines: Vec<Vec<char>> = text.lines().map(|l| l.chars().collect()).collect();
    let mut covered: Vec<Vec<bool>> = lines.iter().map(|l| vec![false; l.len()]).collect();
    let mut all = vec![];
    spans(tokens.clone(), &mut all);
    for (from, to) in all {
        let (mut line, mut col) = (from.line, from.column);
        while (line, col) < (to.line, to.column) {
            match covered.get_mut(line - 1) {
                Some(row) if col < row.len() => {
                    row[col] = true;
                    col += 1;
                }
                Some(_) => (line, col) = (line + 1, 0),
                None => break,
            }
        }
    }
    let first = |(l, c): (&Vec<char>, &Vec<bool>)| l.iter().zip(c).position(|(ch, done)| !done && !ch.is_whitespace());
    let rows = lines.iter().zip(&covered).map(first).enumerate();
    rows.filter_map(|(n, col)| col.map(|c| format!("{}:{}: text outside every token, a comment", n + 1, c + 1))).collect()
}

pub fn toml_faults(source: &str, export: &str) -> Vec<String> {
    let mut out: Vec<String> = Source::new(export)
        .lex()
        .filter(|t| t.kind() == TokenKind::Comment)
        .map(|t| format!("byte {}: a comment", t.span().start()))
        .collect();
    if significant(source) != significant(export) {
        out.push("its tokens differ from the source's without comments".to_string());
    }
    out
}

fn significant(text: &str) -> Vec<(TokenKind, &str)> {
    let source = Source::new(text);
    let mut out: Vec<(TokenKind, &str)> = vec![];
    for t in source.lex() {
        let kind = t.kind();
        let repeat = kind == TokenKind::Newline && out.last().is_none_or(|l| l.0 == TokenKind::Newline);
        if repeat || matches!(kind, TokenKind::Whitespace | TokenKind::Comment | TokenKind::Eof) {
            continue;
        }
        out.push((kind, source.get(t.span()).map_or("", |r| r.as_str())));
    }
    out
}
