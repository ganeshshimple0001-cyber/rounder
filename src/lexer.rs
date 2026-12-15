#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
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
                _ => TokenKind::Ident(ident_str),
            };
            tokens.push(Token {
                kind,
                line: start_line,
                col: start_col,
            });
            continue;
        }

        if ch == '=' && i + 1 < chars.len() && chars[i + 1] == '=' {
            tokens.push(Token {
                kind: TokenKind::EqEq,
                line: start_line,
                col: start_col,
            });
            i += 2;
            col += 2;
            continue;
        }

        if ch == '!' && i + 1 < chars.len() && chars[i + 1] == '=' {
            tokens.push(Token {
                kind: TokenKind::BangEq,
                line: start_line,
                col: start_col,
            });
            i += 2;
            col += 2;
            continue;
        }

        let kind = match ch {
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '=' => TokenKind::Assign,
            '<' => TokenKind::Lt,
            '>' => TokenKind::Gt,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            ',' => TokenKind::Comma,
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