use crate::lexer::{self, Kind, Token};
use crate::number::parse_number;
use crate::{Diagnostic, Position, Resource, Value};

mod conditions;
mod expressions;
mod host_commands;
mod keywords;
mod program;
mod statements;

pub(crate) use keywords::is_builtin;
use keywords::{is_boundary, is_command, resource_verb};

pub(crate) type Expr = Vec<Instruction>;

#[derive(Clone)]
pub(crate) enum Instruction {
    Literal(Value),
    Actor(String, Position),
    Alternatives(Vec<Expr>, Position),
    NameOf(String, Position),
    Indirect(Expr, Position),
    Interpolate(Vec<Fragment>),
    Unary(String, Position),
    Binary(Binary, Position),
    Call(String, Vec<Expr>, Position),
    Casier(Vec<Expr>, Position),
    Select(Vec<Expr>, Position),
    Attribute(String, Position),
    Method(String, Vec<Expr>, Position),
}

#[derive(Clone)]
pub(crate) enum Fragment {
    Text(String),
    Expression(String, String),
}

#[derive(Clone, Copy)]
pub(crate) enum Binary {
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
    Modulo,
    LeftShift,
    RightShift,
    And,
    Or,
    Xor,
    Join,
    Compare(Comparison),
}

#[derive(Clone, Copy)]
pub(crate) enum Comparison {
    Equal,
    Unequal,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

#[derive(Clone)]
pub(crate) enum Condition {
    Truth(Expr, Position),
    Contains(Expr, Expr, Position),
    Empty(Expr, bool, Position),
    Collision(Expr, Expr, Position),
}

#[derive(Clone)]
pub(crate) struct Body {
    pub scoped: bool,
    pub statements: Vec<Statement>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Role {
    Number,
    Text,
    Casier(Option<Box<Role>>),
    Species(String),
    Dynamic,
}

#[derive(Clone)]
pub(crate) enum Initial {
    Default,
    Values(Vec<Expr>),
    File(Expr),
    Attributes(Vec<(String, Expr)>),
}

#[derive(Clone)]
pub(crate) enum Loop {
    While(Condition),
    Range {
        actor: Option<Expr>,
        start: Expr,
        end: Expr,
        next: Option<Expr>,
        position: Position,
    },
    Each {
        actor: Option<Expr>,
        source: Expr,
        position: Position,
    },
}

#[derive(Clone)]
pub(crate) enum Statement {
    Declare {
        actors: Vec<String>,
        role: Role,
        value: Initial,
        input: bool,
        position: Position,
    },
    Assign {
        actor: Expr,
        values: Vec<Expr>,
        op: Option<Binary>,
        position: Position,
    },
    Print(Vec<Expr>, Position),
    RawPrint(String, Position),
    Ask(Vec<Expr>, Position),
    If(Condition, Body, Option<Body>, Position),
    Try(Body, Body, Position),
    Loop(Loop, Body, Position),
    Block(Body, Position),
    Return(Option<Expr>, Position),
    Break(Position),
    Stop(Position),
    Call(Expr, Position),
    Lambda(String, Vec<String>, Expr, Position),
    Create(Expr, Role, Position),
    Jump(String, Position),
    Spawn(String, Vec<Expr>, Position),
    BookCall(String, String, Vec<Expr>, Position),
    Command(String, Vec<Expr>, Position),
    Host(Resource, String, Vec<Expr>, Position),
}

impl Statement {
    pub(crate) fn position(&self) -> Position {
        match self {
            Self::Declare { position, .. }
            | Self::Assign { position, .. }
            | Self::Print(_, position)
            | Self::RawPrint(_, position)
            | Self::Ask(_, position)
            | Self::Try(_, _, position)
            | Self::Break(position)
            | Self::BookCall(_, _, _, position)
            | Self::If(_, _, _, position)
            | Self::Loop(_, _, position)
            | Self::Return(_, position)
            | Self::Stop(position)
            | Self::Call(_, position)
            | Self::Block(_, position)
            | Self::Jump(_, position)
            | Self::Spawn(_, _, position)
            | Self::Create(_, _, position)
            | Self::Lambda(_, _, _, position)
            | Self::Command(_, _, position)
            | Self::Host(_, _, _, position) => *position,
        }
    }
}

#[derive(Clone)]
pub(crate) struct Function {
    pub name: String,
    pub parameters: Vec<String>,
    pub body: Vec<Statement>,
    pub position: Position,
}

pub(crate) struct Species {
    pub name: String,
    pub parent: Option<String>,
    pub attributes: Vec<String>,
    pub position: Position,
}

pub(crate) struct Program {
    pub global: Vec<Statement>,
    pub main: Vec<Statement>,
    pub functions: Vec<Function>,
    pub function_order: Vec<usize>,
    pub templates: Vec<Statement>,
    pub species: Vec<Species>,
    pub methods: Vec<(String, Vec<String>)>,
    pub imports: Vec<(String, String, Position)>,
    pub transcript: Vec<(bool, String)>,
}

impl Program {
    pub fn function(&self, name: &str) -> Option<&Function> {
        let index = self
            .function_order
            .partition_point(|&index| self.functions[index].name.as_str() < name);
        self.function_order
            .get(index)
            .map(|&index| &self.functions[index])
            .filter(|function| function.name == name)
    }
}

pub(crate) fn parse(source: &str) -> Result<Program, Diagnostic> {
    let tokens = lexer::tokenize(source)?;
    Parser {
        tokens: &tokens,
        current: 0,
        attribute_de: true,
        source,
    }
    .program()
}

pub(crate) fn parse_expression(source: &str) -> Result<Expr, Diagnostic> {
    let tokens = lexer::tokenize(source)?;
    let mut parser = Parser {
        tokens: &tokens,
        current: 0,
        attribute_de: true,
        source,
    };
    let expression = parser.expression()?;
    if parser.token().kind != Kind::Eof {
        return Err(parser.token().position.error("fin d’expression attendue"));
    }
    Ok(expression)
}

struct Parser<'a> {
    tokens: &'a [Token<'a>],
    current: usize,
    attribute_de: bool,
    source: &'a str,
}

impl<'a> Parser<'a> {
    fn token(&self) -> Token<'a> {
        self.tokens[self.current]
    }

    fn advance(&mut self) -> Token<'a> {
        let token = self.token();
        if token.kind != Kind::Eof {
            self.current += 1;
        }
        token
    }

    fn matches(&self, text: &str) -> bool {
        match self.token().kind {
            Kind::Word(word) => word.eq_ignore_ascii_case(text) || word.to_lowercase() == text,
            Kind::Symbol(symbol) => symbol == text,
            _ => false,
        }
    }

    fn take(&mut self, text: &str) -> bool {
        if self.matches(text) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn take_one(&mut self, words: &[&str]) -> bool {
        words.iter().any(|word| self.take(word))
    }

    fn require(&mut self, text: &str) -> Result<(), Diagnostic> {
        if self.take(text) {
            Ok(())
        } else {
            Err(self.token().position.error(format!("« {text} » attendu")))
        }
    }

    fn skip_lines(&mut self) {
        while self.token().kind == Kind::EndLine {
            self.advance();
        }
    }

    fn at_end(&self) -> bool {
        matches!(self.token().kind, Kind::EndLine | Kind::Eof)
    }

    fn line_end(&self) -> Result<(), Diagnostic> {
        if self.at_end() {
            Ok(())
        } else {
            Err(self.token().position.error("fin d’instruction attendue"))
        }
    }

    fn name(&mut self) -> Result<String, Diagnostic> {
        let mut parts = Vec::new();
        while let Kind::Word(word) = self.token().kind {
            if !parts.is_empty() && is_boundary(word) {
                break;
            }
            parts.push(word.to_lowercase());
            self.advance();
            while let Kind::Number(digits) = self.token().kind {
                parts.push(digits.to_owned());
                self.advance();
            }
        }
        if parts.is_empty() {
            return Err(self.token().position.error("nom d’acteur attendu"));
        }
        Ok(parts.join(" "))
    }

    fn names(&mut self) -> Result<Vec<String>, Diagnostic> {
        let mut names = vec![self.name()?];
        while self.take(",") {
            names.push(self.name()?);
        }
        Ok(names)
    }

    fn raw_line(&mut self) -> String {
        let start = self.token().offset;
        while !self.at_end() {
            self.advance();
        }
        let line = &self.source[start..self.token().offset];
        line.split_once("//")
            .map_or(line, |(text, _)| text)
            .trim_end()
            .to_owned()
    }
}
