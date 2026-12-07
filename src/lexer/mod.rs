use crate::lexer::keyword::Keyword;
use crate::lexer::position::Position;
use crate::lexer::token::{LiteralKind, Token};

mod keyword;
mod position;
mod token;

const NEWLINE: char = '\n';

#[derive(Debug)]
pub enum LexError<'src> {
    InvalidNumericLiteral(&'src str),
    UnexpectedCharacter(char),
    UnterminatedString,
}

#[derive(Debug)]
pub struct Lexer<'src> {
    src: &'src str,
    position: Position,
}

// basic stuffs
impl<'src> Lexer<'src> {
    fn remaining(&self) -> &'src str {
        self.src.get(self.position.offset..).unwrap_or_default()
    }

    fn peek(&self) -> Option<char> {
        self.remaining().chars().next()
    }

    fn peek_next(&self) -> Option<char> {
        self.remaining().chars().nth(1)
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.peek()?;

        if c == NEWLINE {
            self.position.line = self.position.line.saturating_add(1);
            self.position.column = 1;
        } else {
            self.position.column = self.position.column.saturating_add(1);
        }

        self.position.offset = self.position.offset.saturating_add(c.len_utf8());

        Some(c)
    }

    fn eat_next(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn skip_while(&mut self, keep_going: impl Fn(char) -> bool) {
        while let Some(c) = self.peek()
            && keep_going(c)
        {
            self.advance();
        }
    }

    fn slice_from(&self, start: usize) -> &'src str {
        self.src
            .get(start..self.position.offset)
            .unwrap_or_default()
    }
}

// parsers
impl<'src> Lexer<'src> {
    fn parse_lex(&mut self, keep_going: impl Fn(char) -> bool) -> &'src str {
        let start = self.position.offset;

        self.skip_while(keep_going);
        self.slice_from(start)
    }

    fn parse_numeric_literal(&mut self) -> Result<Token<'src>, LexError<'src>> {
        let start = self.position.offset;

        self.skip_while(|c| c.is_ascii_digit());

        let is_float = self.peek() == Some('.')
            && self.peek_next().is_some_and(|c| c.is_ascii_digit());

        if is_float {
            self.advance();
            self.skip_while(|c| c.is_ascii_digit());
        }

        // hex is a lie from big math, not allowed
        if self.peek().is_some_and(char::is_alphabetic) {
            self.skip_while(char::is_alphanumeric);

            return Err(LexError::InvalidNumericLiteral(self.slice_from(start)));
        }

        let text = self.slice_from(start);

        let literal = if is_float {
            text.parse()
                .map(LiteralKind::Float)
                .map_err(|_| LexError::InvalidNumericLiteral(text))?
        } else {
            text.parse()
                .map(LiteralKind::Integer)
                .map_err(|_| LexError::InvalidNumericLiteral(text))?
        };

        Ok(Token::Literal(literal))
    }

    fn parse_string_literal(
        &mut self,
        quote: char,
    ) -> Result<Token<'src>, LexError<'src>> {
        self.advance();

        let body = self.parse_lex(|c| c != quote && c != NEWLINE);

        if !self.eat_next(quote) {
            return Err(LexError::UnterminatedString);
        }

        Ok(Token::Literal(LiteralKind::Str(body)))
    }

    fn parse_word(&mut self) -> Token<'src> {
        let word = self.parse_lex(|c| c.is_alphanumeric() || c == '_');

        if let Some(k) = Keyword::new(word) {
            return Token::Key(k);
        }

        if word.eq_ignore_ascii_case("verdadero") {
            Token::Literal(LiteralKind::Bool(true))
        } else if word.eq_ignore_ascii_case("falso") {
            Token::Literal(LiteralKind::Bool(false))
        } else {
            Token::Identifier(word)
        }
    }
}

// USER API!!!
impl<'src> Lexer<'src> {
    pub const fn new(src: &'src str) -> Self {
        Self {
            src,
            position: Position::new(),
        }
    }

    pub fn tokenize(self) -> Result<Vec<Token<'src>>, LexError<'src>> {
        self.collect()
    }
}

impl<'src> Iterator for Lexer<'src> {
    type Item = Result<Token<'src>, LexError<'src>>;

    fn next(&mut self) -> Option<Self::Item> {
        self.skip_while(char::is_whitespace);

        let c = self.peek()?;

        let token = match c {
            '"' | '\'' => self.parse_string_literal(c),
            c if c.is_ascii_digit() => self.parse_numeric_literal(),
            c if c.is_alphabetic() => Ok(self.parse_word()),
            c => {
                self.advance();
                Err(LexError::UnexpectedCharacter(c))
            },
        };

        Some(token)
    }
}
