use std::collections::HashMap;
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(i64),
    Name(String),
    Plus,
    Minus,
    Star,
    Slash,
    LeftParen,
    RightParen,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    UnexpectedCharacter { ch: char, position: usize },
    UnexpectedEnd,
    UnexpectedToken(String),
    TrailingToken(String),
    DivisionByZero,
    UnknownVariable(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedCharacter { ch, position } => {
                write!(formatter, "unexpected character '{ch}' at {position}")
            }
            Self::UnexpectedEnd => write!(formatter, "unexpected end of input"),
            Self::UnexpectedToken(token) => write!(formatter, "unexpected token {token}"),
            Self::TrailingToken(token) => write!(formatter, "trailing token {token}"),
            Self::DivisionByZero => write!(formatter, "division by zero"),
            Self::UnknownVariable(name) => write!(formatter, "unknown variable {name}"),
        }
    }
}

impl Error for ParseError {}

fn token_name(token: &Token) -> String {
    match token {
        Token::Number(value) => value.to_string(),
        Token::Name(name) => name.clone(),
        Token::Plus => "+".to_owned(),
        Token::Minus => "-".to_owned(),
        Token::Star => "*".to_owned(),
        Token::Slash => "/".to_owned(),
        Token::LeftParen => "(".to_owned(),
        Token::RightParen => ")".to_owned(),
    }
}

fn lex(source: &str) -> Result<Vec<Token>, ParseError> {
    let characters: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut position = 0;
    while position < characters.len() {
        let ch = characters[position];
        if ch.is_whitespace() {
            position += 1;
        } else if ch.is_ascii_digit() {
            let start = position;
            while position < characters.len() && characters[position].is_ascii_digit() {
                position += 1;
            }
            let digits: String = characters[start..position].iter().collect();
            let value = digits
                .parse::<i64>()
                .map_err(|_| ParseError::UnexpectedToken(digits.clone()))?;
            tokens.push(Token::Number(value));
        } else if ch.is_alphabetic() || ch == '_' {
            let start = position;
            while position < characters.len()
                && (characters[position].is_alphanumeric() || characters[position] == '_')
            {
                position += 1;
            }
            tokens.push(Token::Name(characters[start..position].iter().collect()));
        } else {
            let token = match ch {
                '+' => Token::Plus,
                '-' => Token::Minus,
                '*' => Token::Star,
                '/' => Token::Slash,
                '(' => Token::LeftParen,
                ')' => Token::RightParen,
                _ => {
                    return Err(ParseError::UnexpectedCharacter { ch, position });
                }
            };
            tokens.push(token);
            position += 1;
        }
    }
    Ok(tokens)
}

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Number(i64),
    Variable(String),
    Negate(Box<Expr>),
    Binary {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>,
    },
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    fn parse(mut self) -> Result<Expr, ParseError> {
        let expression = self.expression()?;
        if let Some(token) = self.peek() {
            return Err(ParseError::TrailingToken(token_name(token)));
        }
        Ok(expression)
    }

    fn expression(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.term()?;
        while matches!(self.peek(), Some(Token::Plus | Token::Minus)) {
            let operator = self.take().ok_or(ParseError::UnexpectedEnd)?;
            let right = self.term()?;
            left = Expr::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn term(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.unary()?;
        while matches!(self.peek(), Some(Token::Star | Token::Slash)) {
            let operator = self.take().ok_or(ParseError::UnexpectedEnd)?;
            let right = self.unary()?;
            left = Expr::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        if matches!(self.peek(), Some(Token::Minus)) {
            self.take();
            return Ok(Expr::Negate(Box::new(self.unary()?)));
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        match self.take() {
            Some(Token::Number(value)) => Ok(Expr::Number(value)),
            Some(Token::Name(name)) => Ok(Expr::Variable(name)),
            Some(Token::LeftParen) => {
                let expression = self.expression()?;
                match self.take() {
                    Some(Token::RightParen) => Ok(expression),
                    Some(token) => Err(ParseError::UnexpectedToken(token_name(&token))),
                    None => Err(ParseError::UnexpectedEnd),
                }
            }
            Some(token) => Err(ParseError::UnexpectedToken(token_name(&token))),
            None => Err(ParseError::UnexpectedEnd),
        }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn take(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.position).cloned();
        self.position += usize::from(token.is_some());
        token
    }
}

fn evaluate(expression: &Expr, environment: &HashMap<String, i64>) -> Result<i64, ParseError> {
    match expression {
        Expr::Number(value) => Ok(*value),
        Expr::Variable(name) => environment
            .get(name)
            .copied()
            .ok_or_else(|| ParseError::UnknownVariable(name.clone())),
        Expr::Negate(inner) => Ok(-evaluate(inner, environment)?),
        Expr::Binary {
            left,
            operator,
            right,
        } => {
            let left_value = evaluate(left, environment)?;
            let right_value = evaluate(right, environment)?;
            match operator {
                Token::Plus => Ok(left_value + right_value),
                Token::Minus => Ok(left_value - right_value),
                Token::Star => Ok(left_value * right_value),
                Token::Slash if right_value == 0 => Err(ParseError::DivisionByZero),
                Token::Slash => Ok(left_value / right_value),
                _ => unreachable!("parser only builds binary operator nodes"),
            }
        }
    }
}

fn calculate(source: &str, environment: &HashMap<String, i64>) -> Result<i64, ParseError> {
    let expression = Parser::new(lex(source)?).parse()?;
    evaluate(&expression, environment)
}

pub fn main() {
    let environment = HashMap::from([
        ("apples".to_owned(), 12),
        ("boxes".to_owned(), 4),
        ("tax".to_owned(), 3),
    ]);
    for source in [
        "2 + 3 * 4",
        "(2 + 3) * 4",
        "apples / boxes + tax",
        "-apples + boxes * 5",
        "2 * (tax + boxes) - 1",
    ] {
        println!("{source:?} => {:?}", calculate(source, &environment));
    }
    for source in ["missing + 1", "8 / (3 - 3)", "1 +", "2 3", "1 @ 2"] {
        println!("{source:?} => {:?}", calculate(source, &environment));
    }
}

pub fn panic_case_parse_error() {
    let environment = HashMap::new();
    let error = calculate("(1 + 2", &environment).unwrap_err();
    panic!("{error}");
}
