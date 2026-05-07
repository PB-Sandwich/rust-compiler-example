use crate::lexer::{Keyword, Operator, Punctuator, Token, TokenKind};

fn operator_binop_precedence(op: Operator) -> usize {
    match op {
        Operator::Star => 150,
        Operator::Slash => 150,
        Operator::Add => 140,
        Operator::Minus => 140,
        Operator::Equal => 50,
        Operator::AddEqual => 50,
        Operator::MinusEqual => 50,
        Operator::StarEqual => 50,
        Operator::SlashEqual => 50,
    }
}

#[derive(Debug, Clone)]
pub enum PrimaryExpression<'a> {
    Statement(Box<Statement<'a>>),
    Identifier(&'a str),
    Integer(u128),
    Parentheses(Expression<'a>),
}

#[derive(Debug, Clone)]
pub enum Expression<'a> {
    BinaryOp(Box<Expression<'a>>, Operator, Box<Expression<'a>>),
    UnaryOp(Operator, Box<Expression<'a>>),
    Primary(Box<PrimaryExpression<'a>>),
    Call(Box<PrimaryExpression<'a>>, Vec<Expression<'a>>),
}

#[derive(Debug, Clone)]
pub struct DataType<'a> {
    pub name: &'a str,
}

#[derive(Debug, Clone)]
pub struct VarDeclaration<'a> {
    pub name: &'a str,
    pub data_type: DataType<'a>,
}

#[derive(Debug, Clone)]
pub struct FnDeclaration<'a> {
    pub name: &'a str,
    pub args: Vec<VarDeclaration<'a>>,
    pub return_type: Option<DataType<'a>>,
}

#[derive(Debug, Clone)]
pub struct CompoundStatement<'a>(pub Vec<Statement<'a>>);

#[derive(Debug, Clone)]
pub enum Statement<'a> {
    CompoundStatement(CompoundStatement<'a>),
    Expr(Expression<'a>),
    Let(VarDeclaration<'a>, Expression<'a>),
    Fn(FnDeclaration<'a>, CompoundStatement<'a>),
    AutoReturn(Box<Statement<'a>>),
    Return(Expression<'a>),
}

#[derive(Debug)]
pub enum ParseErrorKind {
    ExpectedToken,
    ExpectedExpression,
}

#[derive(Debug)]
pub struct ParseError<'a> {
    kind: ParseErrorKind,
    token: Token<'a>,
    expected: Vec<&'static str>,
}

impl<'a> ParseError<'a> {
    fn new(kind: ParseErrorKind, token: Token<'a>) -> Self {
        ParseError {
            kind,
            token,
            expected: Vec::new(),
        }
    }

    fn with_expected(mut self, expected: &'static str) -> Self {
        self.expected.push(expected);
        self
    }
}

trait ErrWithExpected {
    fn err_with_expected(self, expected: &'static str) -> Self;
}

impl<T> ErrWithExpected for Result<T, ParseError<'_>> {
    fn err_with_expected(mut self, expected: &'static str) -> Self {
        if let Err(e) = self {
            self = Err(e.with_expected(expected))
        }
        self
    }
}

pub struct Parser<'a> {
    input: &'a [Token<'a>],
    tokens: core::iter::Peekable<core::slice::Iter<'a, Token<'a>>>,
    program: Vec<Statement<'a>>,
}

macro_rules! expect_token_pattern {
    ($self:expr, $pattern:pat) => {{
        let token = $self.next_token();
        match token.kind() {
            $pattern => Ok(token),
            _ => Err(ParseError::new(
                ParseErrorKind::ExpectedToken,
                token.clone(),
            )),
        }
    }};
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a [Token<'a>]) -> Self {
        Parser {
            input,
            tokens: input.iter().peekable(),
            program: Vec::new(),
        }
    }

    pub fn peek_token(&mut self) -> &Token<'a> {
        if let Some(token) = self.tokens.peek() {
            token
        } else if let Some(last) = self.input.last() {
            assert!(last.kind() == TokenKind::Eof, "last token should be EOF");
            last
        } else {
            static EOF: Token = Token::new(TokenKind::Eof, "", 0, 0);
            &EOF
        }
    }

    pub fn next_token(&mut self) -> Token<'a> {
        if let Some(token) = self.tokens.next() {
            token.clone()
        } else if let Some(last) = self.input.last() {
            assert!(last.kind() == TokenKind::Eof, "last token should be EOF");
            last.clone()
        } else {
            Token::new(TokenKind::Eof, "", 0, 0)
        }
    }

    pub fn next_token_if<F>(&mut self, func: F) -> Option<Token<'a>>
    where
        F: Fn(&Token<'a>) -> bool,
    {
        if func(self.peek_token()) {
            Some(self.next_token())
        } else {
            None
        }
    }

    fn expect_token(&mut self, kind: TokenKind) -> Result<Token<'a>, ParseError<'a>> {
        let token = self.next_token();
        if token.kind() == kind {
            Ok(token)
        } else {
            Err(ParseError::new(ParseErrorKind::ExpectedToken, token).with_expected(kind.as_str()))
        }
    }

    fn loop_between<F, T>(
        &mut self,
        open: TokenKind,
        separator: TokenKind,
        close: TokenKind,
        pattern: F,
    ) -> Result<Vec<T>, ParseError<'a>>
    where
        F: Fn(&mut Self) -> Result<T, ParseError<'a>>,
    {
        self.expect_token(open).err_with_expected(open.as_str())?;

        let mut results = Vec::new();

        if self.next_token_if(|token| token.kind() == close).is_some() {
            return Ok(results);
        }

        loop {
            results.push(pattern(self)?);

            let found_separator = self.next_token_if(|t| t.kind() == separator).is_some();

            if self.next_token_if(|t| t.kind() == close).is_some() {
                break;
            }

            if !found_separator {
                return Err(
                    ParseError::new(ParseErrorKind::ExpectedToken, self.next_token())
                        .with_expected(separator.as_str())
                        .with_expected(close.as_str()),
                );
            }
        }

        Ok(results)
    }

    fn peek_binop_precedence(&mut self) -> Option<usize> {
        if let TokenKind::Operator(op) = self.peek_token().kind() {
            Some(operator_binop_precedence(op))
        } else {
            None
        }
    }

    pub fn parse_parenthesis_expression(&mut self) -> Result<Expression<'a>, ParseError<'a>> {
        self.expect_token(TokenKind::Punctuator(Punctuator::OpenParenthesis))?;
        let expr = self.parse_expression()?;
        self.expect_token(TokenKind::Punctuator(Punctuator::ClosedParenthesis))?;
        Ok(expr)
    }

    pub fn parse_primary_expression(&mut self) -> Result<PrimaryExpression<'a>, ParseError<'a>> {
        let token = self.peek_token();
        match token.kind() {
            TokenKind::Identifier(name) => {
                self.next_token();
                Ok(PrimaryExpression::Identifier(name))
            }
            TokenKind::Integer(int) => {
                self.next_token();
                Ok(PrimaryExpression::Integer(int))
            }
            TokenKind::Punctuator(Punctuator::OpenParenthesis) => Ok(
                PrimaryExpression::Parentheses(self.parse_parenthesis_expression()?),
            ),
            _ => Ok(PrimaryExpression::Statement(Box::new(
                self.parse_statement()?,
            ))), // _ => Err(
                 //     ParseError::new(ParseErrorKind::ExpectedExpression, self.next_token())
                 //         .with_expected("expected primary expression"),
                 // ),
        }
    }

    pub fn parse_function_call(&mut self) -> Result<Expression<'a>, ParseError<'a>> {
        let primary = self.parse_primary_expression()?;
        if self.peek_token().kind() == TokenKind::Punctuator(Punctuator::OpenParenthesis) {
            let args = self.loop_between(
                TokenKind::Punctuator(Punctuator::OpenParenthesis),
                TokenKind::Punctuator(Punctuator::Comma),
                TokenKind::Punctuator(Punctuator::ClosedParenthesis),
                Self::parse_expression,
            )?;
            Ok(Expression::Call(Box::new(primary), args))
        } else {
            Ok(Expression::Primary(Box::new(primary)))
        }
    }

    pub fn parse_unary_expression(&mut self) -> Result<Expression<'a>, ParseError<'a>> {
        if let TokenKind::Operator(operator @ (Operator::Minus | Operator::Add)) =
            self.peek_token().kind()
        {
            self.next_token();
            let operand = self.parse_unary_expression()?;
            Ok(Expression::UnaryOp(operator, Box::new(operand)))
        } else {
            self.parse_function_call()
        }
    }

    pub fn parse_binary_expression_rhs(
        &mut self,
        expr_prec: Option<usize>,
        mut lhs: Expression<'a>,
    ) -> Result<Expression<'a>, ParseError<'a>> {
        loop {
            let token_prec = self.peek_binop_precedence();

            if token_prec < expr_prec {
                return Ok(lhs);
            }

            let TokenKind::Operator(operator) = self.next_token().kind() else {
                panic!("impossible state: token should be operator");
            };

            let mut rhs = self.parse_unary_expression()?;

            if token_prec < self.peek_binop_precedence() {
                rhs = self.parse_binary_expression_rhs(Some(token_prec.unwrap()), rhs)?;
            }

            lhs = Expression::BinaryOp(Box::new(lhs), operator, Box::new(rhs));
        }
    }

    pub fn parse_expression(&mut self) -> Result<Expression<'a>, ParseError<'a>> {
        let lhs = self.parse_unary_expression()?;
        self.parse_binary_expression_rhs(Some(0), lhs)
    }

    pub fn parse_type(&mut self) -> Result<DataType<'a>, ParseError<'a>> {
        let name = expect_token_pattern!(self, TokenKind::Identifier(_))
            .err_with_expected("identifier")?
            .str();
        Ok(DataType { name })
    }

    pub fn parse_var_declaration(&mut self) -> Result<VarDeclaration<'a>, ParseError<'a>> {
        let name = expect_token_pattern!(self, TokenKind::Identifier(_))
            .err_with_expected("identifier")?
            .str();
        self.expect_token(TokenKind::Punctuator(Punctuator::Colon))?;
        let data_type = self.parse_type()?;

        Ok(VarDeclaration { name, data_type })
    }

    pub fn parse_fn_declaration(&mut self) -> Result<FnDeclaration<'a>, ParseError<'a>> {
        self.expect_token(TokenKind::Keyword(Keyword::Fn))?;
        let name = expect_token_pattern!(self, TokenKind::Identifier(_))
            .err_with_expected("identifier")?
            .str();

        let args = self.loop_between(
            TokenKind::Punctuator(Punctuator::OpenParenthesis),
            TokenKind::Punctuator(Punctuator::Comma),
            TokenKind::Punctuator(Punctuator::ClosedParenthesis),
            Self::parse_var_declaration,
        )?;

        let return_type = if self
            .next_token_if(|token| token.kind() == TokenKind::Punctuator(Punctuator::SmallArrow))
            .is_some()
        {
            Some(self.parse_type()?)
        } else {
            None
        };

        Ok(FnDeclaration {
            name,
            args,
            return_type,
        })
    }

    pub fn parse_statement(&mut self) -> Result<Statement<'a>, ParseError<'a>> {
        let token = self.peek_token();
        match token.kind() {
            TokenKind::Keyword(Keyword::Let) => {
                self.expect_token(TokenKind::Keyword(Keyword::Let))?;
                let decl = self.parse_var_declaration()?;
                self.expect_token(TokenKind::Operator(Operator::Equal))?;
                let expr = self.parse_expression()?;
                Ok(Statement::Let(decl, expr))
            }
            TokenKind::Keyword(Keyword::Fn) => Ok(Statement::Fn(
                self.parse_fn_declaration()?,
                self.parse_compound_statement()?,
            )),
            TokenKind::Punctuator(Punctuator::OpenBrace) => Ok(Statement::CompoundStatement(
                self.parse_compound_statement()?,
            )),
            TokenKind::Keyword(Keyword::Return) => {
                self.expect_token(TokenKind::Keyword(Keyword::Return))?;
                Ok(Statement::Return(self.parse_expression()?))
            }
            _ => Ok(Statement::Expr(self.parse_expression()?)),
        }
    }

    pub fn parse_compound_statement(&mut self) -> Result<CompoundStatement<'a>, ParseError<'a>> {
        self.expect_token(TokenKind::Punctuator(Punctuator::OpenBrace))
            .err_with_expected("}")?;

        let mut statements = Vec::new();

        if !self
            .next_token_if(|token| token.kind() == TokenKind::Punctuator(Punctuator::ClosedBrace))
            .is_some()
        {
            loop {
                statements.push(self.parse_statement()?);

                let found_separator = self
                    .next_token_if(|t| t.kind() == TokenKind::Punctuator(Punctuator::Semicolon))
                    .is_some();

                if self
                    .next_token_if(|t| t.kind() == TokenKind::Punctuator(Punctuator::ClosedBrace))
                    .is_some()
                {
                    if !found_separator {
                        let last_statement = statements.pop().unwrap();
                        statements.push(Statement::AutoReturn(Box::new(last_statement)));
                    }
                    break;
                }

                if !found_separator {
                    return Err(
                        ParseError::new(ParseErrorKind::ExpectedToken, self.next_token())
                            .with_expected(";")
                            .with_expected("}"),
                    );
                }
            }
        }
        // let statements = self.loop_between(
        //     TokenKind::Punctuator(Punctuator::OpenBrace),
        //     TokenKind::Punctuator(Punctuator::Semicolon),
        //     TokenKind::Punctuator(Punctuator::ClosedBrace),
        //     Self::parse_statement,
        // )?;

        Ok(CompoundStatement(statements))
    }

    pub fn parse(&mut self) -> Result<(), ParseError<'a>> {
        while TokenKind::Eof != self.peek_token().kind() {
            let statment = self.parse_statement()?;
            self.program.push(statment)
        }
        Ok(())
    }

    pub fn results(self) -> Vec<Statement<'a>> {
        self.program
    }
}
