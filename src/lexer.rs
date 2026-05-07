#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operator {
    Add,
    Minus,
    Star,
    Slash,
    Equal,
    AddEqual,
    MinusEqual,
    StarEqual,
    SlashEqual,
}

impl Operator {
    fn from_str(s: &str) -> Option<Operator> {
        match s {
            "+" => Some(Operator::Add),
            "-" => Some(Operator::Minus),
            "*" => Some(Operator::Star),
            "/" => Some(Operator::Slash),
            "=" => Some(Operator::Equal),
            "+=" => Some(Operator::AddEqual),
            "-=" => Some(Operator::MinusEqual),
            "*=" => Some(Operator::StarEqual),
            "/=" => Some(Operator::SlashEqual),
            _ => None,
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            Operator::Add => "+",
            Operator::Minus => "-",
            Operator::Star => "*",
            Operator::Slash => "/",
            Operator::Equal => "=",
            Operator::AddEqual => "+=",
            Operator::MinusEqual => "-=",
            Operator::StarEqual => "*=",
            Operator::SlashEqual => "/=",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Punctuator {
    Semicolon,
    Colon,
    Comma,
    OpenParenthesis,
    ClosedParenthesis,
    OpenBrace,
    ClosedBrace,
    SmallArrow,
}

impl Punctuator {
    fn from_str(s: &str) -> Option<Punctuator> {
        match s {
            ";" => Some(Punctuator::Semicolon),
            ":" => Some(Punctuator::Colon),
            "," => Some(Punctuator::Comma),
            "(" => Some(Punctuator::OpenParenthesis),
            ")" => Some(Punctuator::ClosedParenthesis),
            "{" => Some(Punctuator::OpenBrace),
            "}" => Some(Punctuator::ClosedBrace),
            "->" => Some(Punctuator::SmallArrow),
            _ => None,
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            Punctuator::Semicolon => ";",
            Punctuator::Colon => ":",
            Punctuator::Comma => ",",
            Punctuator::OpenParenthesis => "(",
            Punctuator::ClosedParenthesis => ")",
            Punctuator::OpenBrace => "{",
            Punctuator::ClosedBrace => "}",
            Punctuator::SmallArrow => "->",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Keyword {
    Let,
    Fn,
    Return,
}

impl Keyword {
    fn from_str(s: &str) -> Option<Keyword> {
        match s {
            "let" => Some(Keyword::Let),
            "fn" => Some(Keyword::Fn),
            "return" => Some(Keyword::Return),
            _ => None,
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            Keyword::Let => "let",
            Keyword::Fn => "fn",
            Keyword::Return => "return",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TokenKind<'a> {
    Operator(Operator),
    Punctuator(Punctuator),
    Keyword(Keyword),
    Identifier(&'a str),
    Integer(u128),
    Eof,
}

impl TokenKind<'_> {
    pub fn as_str(&self) -> &'static str {
        match self {
            TokenKind::Operator(operator) => operator.as_str(),
            TokenKind::Punctuator(punctuator) => punctuator.as_str(),
            TokenKind::Keyword(keyword) => keyword.as_str(),
            TokenKind::Identifier(_) => "identifier",
            TokenKind::Integer(_) => "integer",
            TokenKind::Eof => "end of file",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Token<'a> {
    kind: TokenKind<'a>,
    orig: &'a str,
    line: usize,
    col: usize,
}

impl<'a> Token<'a> {
    pub const fn new(kind: TokenKind<'a>, orig: &'a str, line: usize, col: usize) -> Self {
        Self {
            kind,
            orig,
            line,
            col,
        }
    }

    pub fn kind(&self) -> TokenKind<'a> {
        self.kind
    }

    pub fn str(&self) -> &'a str {
        self.orig
    }

    pub fn line(&self) -> usize {
        self.line
    }

    pub fn col(&self) -> usize {
        self.col
    }
}

#[derive(Debug)]
pub struct LexerError<'a> {
    input: &'a str,
    current_str: &'a str,
    line: usize,
    col: usize,
}

impl core::fmt::Display for LexerError<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let line = self
            .input
            .lines()
            .nth(self.line)
            .expect("expected line number to be within input");
        writeln!(f, "Unknown token (line: {}, col: {}):", self.line, self.col)?;
        writeln!(f, "{line}")?;
        write!(f, "{:width$}", "", width = self.col - 1)?;
        writeln!(f, "{:~<width$}", "^", width = self.current_str.len())?;
        Ok(())
    }
}

pub struct Lexer<'a> {
    input: &'a str,
    chars_indices: core::iter::Peekable<core::str::CharIndices<'a>>,
    line: usize,
    col: usize,

    str_start: usize,
    str_end: usize,
    current_str: &'a str,

    str_start_line: usize,
    str_start_col: usize,

    results: Vec<Token<'a>>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Lexer {
            input,
            chars_indices: input.char_indices().peekable(),
            line: 0,
            col: 0,

            str_start: 0,
            str_end: 0,
            current_str: &input[0..0],

            str_start_line: 0,
            str_start_col: 0,

            results: Vec::new(),
        }
    }

    fn next_char(&mut self) -> Option<char> {
        self.chars_indices
            .next()
            .inspect(|(idx, ch)| {
                self.str_end = *idx + ch.len_utf8();
                if *ch == '\n' {
                    self.line += 1;
                    self.col = 0;
                } else {
                    self.col += 1;
                }
                self.current_str = &self.input[self.str_start..self.str_end];
            })
            .map(|(_, ch)| ch)
    }

    fn next_char_if<F>(&mut self, func: F) -> Option<char>
    where
        F: Fn(char) -> bool,
    {
        if func(self.chars_indices.peek().map(|(_, ch)| *ch)?) {
            self.next_char()
        } else {
            None
        }
    }

    fn next_char_while<F>(&mut self, func: F) -> usize
    where
        F: Fn(char) -> bool,
    {
        let mut count = 0;
        while self.next_char_if(&func).is_some() {
            count += 1
        }
        count
    }

    fn consume_str(&mut self) -> &'a str {
        let s = self.current_str;
        self.str_start = self.str_end;
        self.str_start_line = self.line;
        self.str_start_col = self.col;
        self.current_str = &self.input[self.str_start..self.str_end];
        s
    }

    fn peek_char(&mut self) -> Option<char> {
        self.chars_indices.peek().map(|(_, ch)| ch).copied()
    }

    fn push_result(&mut self, kind: TokenKind<'a>) {
        let line = self.str_start_line;
        let col = self.str_start_col;
        let orig = self.consume_str();
        self.results.push(Token {
            kind,
            orig,
            line,
            col,
        });
    }

    pub fn tokenize(&mut self) -> Result<(), LexerError<'a>> {
        while self.peek_char().is_some() {
            if !self.current_str.is_empty() {
                return Err(LexerError {
                    input: self.input,
                    current_str: self.current_str,
                    line: self.line,
                    col: self.col,
                });
            }

            self.next_char_while(char::is_whitespace);
            self.consume_str();

            if self
                .next_char_if(|ch| ch.is_alphabetic() || ch == '_')
                .is_some()
            {
                self.next_char_while(|ch| ch.is_alphabetic() || ch == '_' || ch.is_ascii_digit());

                if let Some(keyword) = Keyword::from_str(self.current_str) {
                    self.push_result(TokenKind::Keyword(keyword));
                } else {
                    self.push_result(TokenKind::Identifier(self.current_str));
                }
            } else if self.next_char_while(|ch| ch.is_ascii_digit()) > 0
                && let Ok(int) = self.current_str.parse()
            {
                self.push_result(TokenKind::Integer(int));
            } else {
                let ch = self.next_char_if(|ch| !ch.is_whitespace());

                match (ch, self.peek_char()) {
                    (Some('+' | '-' | '*' | '/'), Some('=')) => self.next_char(),
                    (Some('-'), Some('>')) => self.next_char(),
                    _ => None,
                };

                if let Some(operator) = Operator::from_str(self.current_str) {
                    self.push_result(TokenKind::Operator(operator));
                } else if let Some(punctuator) = Punctuator::from_str(self.current_str) {
                    self.push_result(TokenKind::Punctuator(punctuator));
                }
            }
        }
        self.push_result(TokenKind::Eof);
        Ok(())
    }

    pub fn results(self) -> Vec<Token<'a>> {
        self.results
    }
}
