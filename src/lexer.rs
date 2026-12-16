#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Existing tokens
    Number(i64),
    Ident(String),
    Set,
    Show,
    If,
    Then,
    Else,
    Fn,
    Plus,
    Minus,
    Star,
    Slash,
    Assign,
    EqEq,
    BangEq,
    Lt,
    Gt,
    LParen,
    RParen,
    Comma,

    // RounderGuard (v0.2.0) tokens
    Str(String),
    Const,
    Guard,
    Match,
    Contract,
    Null,
    Question,
    Question2,
    DotDot,
    FatArrow,
    Arrow,
    Colon,
    Underscore,
    LBrace,
    RBrace,

    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub col: usize,
}

pub fn tokenize(code: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0;
    let mut line: usize = 1;
    let mut col: usize = 1;

    while i < chars.len() {
        let ch = chars[i];

        if ch == '#' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
                col += 1;
            }
            continue;
        }

        if ch == '\n' {
            i += 1;
            line += 1;
            col = 1;
            continue;
        }

        if ch.is_whitespace() {
            i += 1;
            col += 1;
            continue;
        }

        let start_line = line;
        let start_col = col;

        if ch == '"' {
            i += 1;
            col += 1;
            let mut s = String::new();
            let mut closed = false;
            while i < chars.len() {
                let c = chars[i];
                if c == '"' {
                    i += 1;
                    col += 1;
                    closed = true;
                    break;
                }
                if c == '\\' && i + 1 < chars.len() {
                    let next_c = chars[i + 1];
                    match next_c {
                        'n' => s.push('\n'),
                        'r' => s.push('\r'),
                        't' => s.push('\t'),
                        '\\' => s.push('\\'),
                        '"' => s.push('"'),
                        other => {
                            return Err(format!(
                                "[line {}, col {}] Unknown escape sequence '\\{}'",
                                line, col, other
                            ));
                        }
                    }
                    i += 2;
                    col += 2;
                    continue;
                }
                if c == '\n' {
                    line += 1;
                    col = 1;
                } else {
                    col += 1;
                }
                s.push(c);
                i += 1;
            }

            if !closed {
                return Err(format!(
                    "[line {}, col {}] Unterminated string literal",
                    start_line, start_col
                ));
            }

            tokens.push(Token {
                kind: TokenKind::Str(s),
                line: start_line,
                col: start_col,
            });
            continue;
        }

        if ch.is_ascii_digit() {
            let mut num_str = String::new();
            while i < chars.len() && chars[i].is_ascii_digit() {
                num_str.push(chars[i]);
                i += 1;
                col += 1;
            }
            let val = num_str.parse::<i64>().map_err(|_| {
                format!(
                    "[line {}, col {}] Invalid number: {}",
                    start_line, start_col, num_str
                )
            })?;
            tokens.push(Token {
                kind: TokenKind::Number(val),
                line: start_line,
                col: start_col,
            });
            continue;
        }

        if ch.is_ascii_alphabetic() || ch == '_' {
            let mut ident_str = String::new();
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                ident_str.push(chars[i]);
                i += 1;
                col += 1;
            }
            let kind = match ident_str.as_str() {
                "set" => TokenKind::Set,
                "show" => TokenKind::Show,
                "if" => TokenKind::If,
                "then" => TokenKind::Then,
                "else" => TokenKind::Else,
                "fn" => TokenKind::Fn,
                "const" => TokenKind::Const,
                "guard" => TokenKind::Guard,
                "match" => TokenKind::Match,
                "contract" => TokenKind::Contract,
                "null" => TokenKind::Null,
                "_" => TokenKind::Underscore,
                _ => TokenKind::Ident(ident_str),
            };
            tokens.push(Token {
                kind,
                line: start_line,
                col: start_col,
            });
            continue;
        }

        if i + 1 < chars.len() {
            let next = chars[i + 1];
            let two_char_kind = match (ch, next) {
                ('=', '=') => Some(TokenKind::EqEq),
                ('!', '=') => Some(TokenKind::BangEq),
                ('?', '?') => Some(TokenKind::Question2),
                ('.', '.') => Some(TokenKind::DotDot),
                ('=', '>') => Some(TokenKind::FatArrow),
                ('-', '>') => Some(TokenKind::Arrow),
                _ => None,
            };

            if let Some(kind) = two_char_kind {
                tokens.push(Token {
                    kind,
                    line: start_line,
                    col: start_col,
                });
                i += 2;
                col += 2;
                continue;
            }
        }

        let kind = match ch {
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '=' => TokenKind::Assign,
            '<' => TokenKind::Lt,
            '>' => TokenKind::Gt,
            '?' => TokenKind::Question,
            ':' => TokenKind::Colon,
            ',' => TokenKind::Comma,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            _ => {
                return Err(format!(
                    "[line {}, col {}] Unexpected character: '{}'",
                    start_line, start_col, ch
                ));
            }
        };

        tokens.push(Token {
            kind,
            line: start_line,
            col: start_col,
        });
        i += 1;
        col += 1;
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        line,
        col,
    });
    Ok(tokens)
}