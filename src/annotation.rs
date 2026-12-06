//! Reading one `//tribrach:` comment line (core: annotations.json).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Directive {
    Link(String),
    Pure,
    Stamp(String),
    Step(String),
    Guard(String),
    Exempt(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    MissingArgument,
    ExtraArgument,
    BadStamp,
    BadStep,
    UnknownDirective,
}

impl Problem {
    pub fn name(self) -> &'static str {
        match self {
            Problem::MissingArgument => "missing-argument",
            Problem::ExtraArgument => "extra-argument",
            Problem::BadStamp => "bad-stamp",
            Problem::BadStep => "bad-step",
            Problem::UnknownDirective => "unknown-directive",
        }
    }
}

/// A stamp is exactly 16 lowercase hex digits.
pub fn is_stamp(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Splits on runs of spaces or tabs, keeping Lean «guillemets» together.
fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for c in s.chars() {
        match c {
            '«' => quoted = true,
            '»' => quoted = false,
            _ => {}
        }
        if (c == ' ' || c == '\t') && !quoted {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            continue;
        }
        cur.push(c);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Parses a line that starts with `//` (leading indentation already
/// stripped). `None`: not a directive. `Some(Err)`: a directive that can't
/// be read.
pub fn parse(line: &str) -> Option<Result<Directive, Problem>> {
    let rest = line.strip_prefix("//")?.strip_prefix("tribrach:")?;
    let rest = rest.trim_end_matches([' ', '\t']);
    if rest.is_empty() || rest.starts_with([' ', '\t']) {
        return Some(Err(Problem::UnknownDirective));
    }
    let words = split_args(rest);
    let (name, args) = (words[0].as_str(), &words[1..]);
    let arity = match name {
        "link" | "stamp" | "step" | "guard" | "exempt" => 1,
        "pure" => 0,
        _ => return Some(Err(Problem::UnknownDirective)),
    };
    if args.len() < arity {
        return Some(Err(Problem::MissingArgument));
    }
    if args.len() > arity {
        return Some(Err(Problem::ExtraArgument));
    }
    Some(match name {
        "link" => Ok(Directive::Link(args[0].clone())),
        "guard" => Ok(Directive::Guard(args[0].clone())),
        "exempt" => Ok(Directive::Exempt(args[0].clone())),
        "stamp" if is_stamp(&args[0]) => Ok(Directive::Stamp(args[0].clone())),
        "stamp" => Err(Problem::BadStamp),
        "step" => match args[0].as_str() {
            "lock" | "read" | "write" | "unlock" => Ok(Directive::Step(args[0].clone())),
            _ => Err(Problem::BadStep),
        },
        _ => Ok(Directive::Pure),
    })
}
