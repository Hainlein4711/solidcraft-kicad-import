//! Clean-room S-expression parser for KiCad `.kicad_pcb` text files.

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Atom(String),
    List(Vec<Expr>),
}

impl Expr {
    pub fn as_list(&self) -> Option<&[Expr]> {
        match self {
            Expr::List(items) => Some(items),
            Expr::Atom(_) => None,
        }
    }

    pub fn as_atom(&self) -> Option<&str> {
        match self {
            Expr::Atom(s) => Some(s),
            Expr::List(_) => None,
        }
    }

    pub fn tag(&self) -> Option<&str> {
        self.as_list()?.first()?.as_atom()
    }

    pub fn as_f64(&self) -> Option<f64> {
        self.as_atom()?.parse::<f64>().ok().filter(|v| v.is_finite())
    }

    pub fn children<'a>(&'a self, name: &str) -> impl Iterator<Item = &'a [Expr]> {
        self.as_list()
            .into_iter()
            .flatten()
            .filter_map(move |e| {
                let items = e.as_list()?;
                (items.first()?.as_atom() == Some(name)).then_some(items)
            })
    }

    pub fn child(&self, name: &str) -> Option<&[Expr]> {
        self.children(name).next()
    }
}

pub fn parse(input: &str) -> Result<Expr, String> {
    let bytes = input.as_bytes();
    let mut pos = 0usize;
    skip_ws(bytes, &mut pos);
    if pos >= bytes.len() {
        return Err("empty file".into());
    }
    let expr = parse_expr(bytes, &mut pos, 0)?;
    skip_ws(bytes, &mut pos);
    if pos < bytes.len() {
        return Err("unexpected trailing tokens after root expression".into());
    }
    Ok(expr)
}

fn skip_ws(bytes: &[u8], pos: &mut usize) {
    while *pos < bytes.len() {
        let b = bytes[*pos];
        if b.is_ascii_whitespace() {
            *pos += 1;
        } else if b == b'#' {
            while *pos < bytes.len() && bytes[*pos] != b'\n' {
                *pos += 1;
            }
        } else {
            break;
        }
    }
}

fn parse_expr(bytes: &[u8], pos: &mut usize, depth: usize) -> Result<Expr, String> {
    if depth > 256 {
        return Err("S-expression nesting too deep".into());
    }
    skip_ws(bytes, pos);
    if *pos >= bytes.len() {
        return Err("unexpected end of file".into());
    }
    match bytes[*pos] {
        b'(' => {
            *pos += 1;
            let mut items = Vec::new();
            loop {
                skip_ws(bytes, pos);
                if *pos >= bytes.len() {
                    return Err("unclosed '(' in S-expression".into());
                }
                if bytes[*pos] == b')' {
                    *pos += 1;
                    return Ok(Expr::List(items));
                }
                items.push(parse_expr(bytes, pos, depth + 1)?);
            }
        }
        b')' => Err("unexpected ')' in S-expression".into()),
        b'"' => parse_quoted(bytes, pos).map(Expr::Atom),
        _ => parse_atom(bytes, pos).map(Expr::Atom),
    }
}

fn parse_quoted(bytes: &[u8], pos: &mut usize) -> Result<String, String> {
    *pos += 1; // skip opening '"'
    let mut out = String::new();
    while *pos < bytes.len() {
        let b = bytes[*pos];
        *pos += 1;
        match b {
            b'"' => return Ok(out),
            b'\\' => {
                if *pos >= bytes.len() {
                    return Err("unterminated escape in string".into());
                }
                let esc = bytes[*pos];
                *pos += 1;
                match esc {
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'\\' => out.push('\\'),
                    b'"' => out.push('"'),
                    other => out.push(other as char),
                }
            }
            _ => {
                if b < 0x80 {
                    out.push(b as char);
                } else {
                    // Decode UTF-8 sequence starting at *pos - 1
                    let start = *pos - 1;
                    let s = std::str::from_utf8(&bytes[start..])
                        .ok()
                        .and_then(|rest| rest.chars().next())
                        .ok_or_else(|| "invalid UTF-8 in string".to_string())?;
                    out.push(s);
                    *pos = start + s.len_utf8();
                }
            }
        }
    }
    Err("unterminated string literal".into())
}

fn parse_atom(bytes: &[u8], pos: &mut usize) -> Result<String, String> {
    let start = *pos;
    while *pos < bytes.len() {
        let b = bytes[*pos];
        if b.is_ascii_whitespace() || b == b'(' || b == b')' || b == b'"' {
            break;
        }
        *pos += 1;
    }
    let slice = std::str::from_utf8(&bytes[start..*pos]).map_err(|_| "invalid UTF-8 in atom".to_string())?;
    Ok(slice.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_list_and_quotes() {
        let e = parse(r#"(kicad_pcb (version 20240108) (property "Reference" "J1 \"USB\""))"#).unwrap();
        assert_eq!(e.tag(), Some("kicad_pcb"));
        let prop = e.child("property").unwrap();
        assert_eq!(prop[1].as_atom(), Some("Reference"));
        assert_eq!(prop[2].as_atom(), Some("J1 \"USB\""));
    }

    #[test]
    fn rejects_unclosed_paren() {
        assert!(parse("(kicad_pcb (version 1)").is_err());
    }
}
