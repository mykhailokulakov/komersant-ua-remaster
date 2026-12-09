
pub fn glob(pattern: &str, path: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == path,
        Some((head, tail)) => {
            let Some(rest) = path.strip_prefix(head) else { return false };
            let seg = rest.find('/').unwrap_or(rest.len());
            (0..=seg).filter(|&i| rest.is_char_boundary(i)).any(|i| glob(tail, &rest[i..]))
        }
    }
}

fn matches(pattern: &str, path: &str) -> bool {
    match pattern.strip_suffix("/**") {
        Some(dir) => path.starts_with(&format!("{dir}/")),
        None => glob(pattern, path),
    }
}

pub fn is_public(list: &str, path: &str) -> bool {
    let lines = || list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines().any(|l| !l.starts_with('!') && matches(l, path)) && !lines().filter_map(|l| l.strip_prefix('!')).any(|l| matches(l, path))
}

pub fn strip_comments(source: &str) -> String {
    let c: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let blank = |out: &mut String, ch: char| out.push(if ch == '\n' { '\n' } else { ' ' });
    let mut i = 0;
    while i < c.len() {
        match (c[i], c.get(i + 1).copied()) {
            ('/', Some('/')) => {
                while i < c.len() && c[i] != '\n' {
                    blank(&mut out, c[i]);
                    i += 1;
                }
            }
            ('/', Some('*')) => {
                let mut depth = 0;
                while i < c.len() {
                    let pair = (c[i], c.get(i + 1).copied());
                    let step = if pair == ('/', Some('*')) || pair == ('*', Some('/')) { 2 } else { 1 };
                    depth += match pair {
                        ('/', Some('*')) => 1,
                        ('*', Some('/')) => -1,
                        _ => 0,
                    };
                    c[i..i + step].iter().for_each(|&ch| blank(&mut out, ch));
                    i += step;
                    if depth == 0 {
                        break;
                    }
                }
            }
            ('r', Some('"' | '#')) if i == 0 || !(c[i - 1].is_alphanumeric() || c[i - 1] == '_') => {
                let hashes = c[i + 1..].iter().take_while(|&&h| h == '#').count();
                if c.get(i + 1 + hashes) != Some(&'"') {
                    out.push(c[i]);
                    i += 1;
                    continue;
                }
                let end: String = std::iter::once('"').chain(std::iter::repeat('#').take(hashes)).collect();
                let body_start = i + 2 + hashes;
                let rest: String = c[body_start..].iter().collect();
                let body_len = rest.find(&end).map_or(rest.chars().count(), |b| rest[..b].chars().count() + end.chars().count());
                let stop = (body_start + body_len).min(c.len());
                out.extend(&c[i..stop]);
                i = stop;
            }
            ('"', _) => {
                out.push('"');
                i += 1;
                while i < c.len() && c[i] != '"' {
                    if c[i] == '\\' && i + 1 < c.len() {
                        out.push(c[i]);
                        i += 1;
                    }
                    out.push(c[i]);
                    i += 1;
                }
                if i < c.len() {
                    out.push('"');
                    i += 1;
                }
            }
            ('\'', Some('\\')) => {
                let stop = c[i + 2..].iter().position(|&ch| ch == '\'').map_or(c.len(), |p| i + 3 + p);
                out.extend(&c[i..stop]);
                i = stop;
            }
            ('\'', Some(_)) if c.get(i + 2) == Some(&'\'') => {
                out.extend(&c[i..i + 3]);
                i += 3;
            }
            (ch, _) => {
                out.push(ch);
                i += 1;
            }
        }
    }
    out
}
