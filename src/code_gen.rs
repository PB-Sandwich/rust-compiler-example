use crate::parser::{self, CompoundStatement, Expression, PrimaryExpression, Statement};

const HEADER: &str = "
format elf64 executable 3
segment readable executable

entry _start

_start:
    call main
    mov edi, eax
    mov eax, 60
    syscall
";

#[derive(Debug, Clone)]
pub struct FnDef<'a> {
    pub args: Vec<Var<'a>>,
    pub ret: VarDef<'a>,
}

impl<'a> FnDef<'a> {
    pub fn from_decl(f: &parser::FnDeclaration<'a>) -> Self {
        Self {
            args: f
                .args
                .iter()
                .map(|arg| Var::from_parser_var(&arg))
                .collect(),
            ret: VarDef::from_optional_parser_data_type(&f.return_type),
        }
    }
}

#[derive(Debug, Clone)]
pub enum DataType<'a> {
    None,
    Func(Box<FnDef<'a>>),
    U8,
    U16,
    U32,
    U64,
    U128,
    I8,
    I16,
    I32,
    I64,
    I128,
    Other(&'a str),
}

#[derive(Debug, Clone)]
pub enum AccessType {
    Dir,
    Ref,
    Ptr,
}

#[derive(Debug, Clone)]
pub struct VarDef<'a> {
    pub data_type: DataType<'a>,
    pub access_type: AccessType,
}

impl<'a> VarDef<'a> {
    pub fn from_parser_data_type(dt: &parser::DataType<'a>) -> Self {
        let data_type = match dt.name {
            "" => DataType::None,
            "u8" => DataType::U8,
            "u16" => DataType::U16,
            "u32" => DataType::U32,
            "u64" => DataType::U64,
            "u128" => DataType::U128,
            "i8" => DataType::I8,
            "i16" => DataType::I16,
            "i32" => DataType::I32,
            "i64" => DataType::I64,
            "i128" => DataType::I128,
            name => DataType::Other(name),
        };
        VarDef {
            data_type,
            access_type: AccessType::Dir,
        }
    }

    pub fn from_optional_parser_data_type(dt: &Option<parser::DataType<'a>>) -> Self {
        match dt {
            Some(dt) => VarDef::from_parser_data_type(dt),
            None => VarDef {
                data_type: DataType::None,
                access_type: AccessType::Dir,
            },
        }
    }

    pub fn from_parser_fn(f: &parser::FnDeclaration<'a>) -> Self {
        Self {
            data_type: DataType::Func(Box::new(FnDef::from_decl(f))),
            access_type: AccessType::Dir,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Var<'a> {
    pub name: &'a str,
    pub def: VarDef<'a>,
}

impl<'a> Var<'a> {
    pub fn from_parser_var(v: &parser::VarDeclaration<'a>) -> Self {
        Self {
            name: v.name,
            def: VarDef::from_parser_data_type(&v.data_type),
        }
    }

    pub fn from_parser_fn(f: &parser::FnDeclaration<'a>) -> Self {
        Self {
            name: f.name,
            def: VarDef::from_parser_fn(f),
        }
    }
}

#[derive(Debug)]
pub enum Value {
    UInt(u128),
}

#[derive(Debug)]
pub enum Instruction<'a> {
    None,
    Compound(Vec<Instruction<'a>>),
    Call {
        func: Box<Instruction<'a>>,
        args: Vec<Instruction<'a>>,
    },
    Create(Var<'a>, Box<Instruction<'a>>),   // var, init
    CreateFn(Var<'a>, Box<Instruction<'a>>), // var, body
    Store(Var<'a>, Box<Instruction<'a>>),
    Fetch(&'a str),
    Value(Value),
    Add(Box<Instruction<'a>>, Box<Instruction<'a>>),
    Sub(Box<Instruction<'a>>, Box<Instruction<'a>>),
    Mul(Box<Instruction<'a>>, Box<Instruction<'a>>),
    Div(Box<Instruction<'a>>, Box<Instruction<'a>>),
    Neg(Box<Instruction<'a>>),
    ReturnFunc(Box<Instruction<'a>>),
    ReturnBlock(Box<Instruction<'a>>),
}

pub struct CodeGenerator<'a> {
    program: &'a [Statement<'a>],
    functions: Vec<Instruction<'a>>,
}

impl<'a> CodeGenerator<'a> {
    pub fn new(program: &'a [Statement<'a>]) -> Self {
        Self {
            program,
            functions: Vec::new(),
        }
    }

    pub fn generate_expr(&mut self, expr: &Expression<'a>) -> Instruction<'a> {
        match expr {
            Expression::BinaryOp(lhs, operator, rhs) => match operator {
                crate::lexer::Operator::Add => Instruction::Add(
                    Box::new(self.generate_expr(lhs)),
                    Box::new(self.generate_expr(rhs)),
                ),
                crate::lexer::Operator::Minus => Instruction::Sub(
                    Box::new(self.generate_expr(lhs)),
                    Box::new(self.generate_expr(rhs)),
                ),
                crate::lexer::Operator::Star => Instruction::Mul(
                    Box::new(self.generate_expr(lhs)),
                    Box::new(self.generate_expr(rhs)),
                ),
                crate::lexer::Operator::Slash => Instruction::Div(
                    Box::new(self.generate_expr(lhs)),
                    Box::new(self.generate_expr(rhs)),
                ),
                _ => todo!(),
            },
            Expression::UnaryOp(operator, expression) => match operator {
                crate::lexer::Operator::Add => self.generate_expr(expression),
                crate::lexer::Operator::Minus => {
                    Instruction::Neg(Box::new(self.generate_expr(expression)))
                }
                _ => todo!(),
            },
            Expression::Primary(primary_expression) => match &**primary_expression {
                PrimaryExpression::Statement(statement) => self.generate_statement(statement),
                PrimaryExpression::Identifier(name) => Instruction::Fetch(name),
                PrimaryExpression::Integer(int) => Instruction::Value(Value::UInt(*int)),
                PrimaryExpression::Parentheses(expression) => self.generate_expr(expression),
            },
            Expression::Call(function, args) => Instruction::Call {
                func: Box::new(self.generate_expr(&Expression::Primary(function.clone()))),
                args: args.iter().map(|arg| self.generate_expr(arg)).collect(),
            },
        }
    }

    pub fn generate_compound_statement(
        &mut self,
        block: &CompoundStatement<'a>,
    ) -> Instruction<'a> {
        Instruction::Compound(
            block
                .0
                .iter()
                .map(|statement| self.generate_statement(statement))
                .collect(),
        )
    }

    pub fn generate_statement(&mut self, statement: &Statement<'a>) -> Instruction<'a> {
        match statement {
            Statement::CompoundStatement(compound_statement) => {
                self.generate_compound_statement(compound_statement)
            }
            Statement::Expr(expression) => self.generate_expr(expression),
            Statement::Let(var_declaration, expression) => {
                self.generate_let(var_declaration, expression)
            }
            Statement::Fn(fn_declaration, compound_statement) => {
                self.generate_function(fn_declaration, compound_statement)
            }
            Statement::AutoReturn(statement) => {
                Instruction::ReturnBlock(Box::new(self.generate_statement(statement)))
            }
            Statement::Return(expression) => {
                Instruction::ReturnFunc(Box::new(self.generate_expr(expression)))
            }
        }
    }

    pub fn generate_let(
        &mut self,
        decl: &parser::VarDeclaration<'a>,
        expr: &Expression<'a>,
    ) -> Instruction<'a> {
        let var = Var::from_parser_var(decl);
        let expr = self.generate_expr(expr);
        Instruction::Create(var, Box::new(expr))
    }

    pub fn generate_function(
        &mut self,
        decl: &parser::FnDeclaration<'a>,
        block: &CompoundStatement<'a>,
    ) -> Instruction<'a> {
        let func = Var::from_parser_fn(decl);
        let code = self.generate_compound_statement(block);
        // let mut code = Vec::new();
        // for statement in &block.0 {
        //     code.push(self.generate_statement(statement));
        // }
        self.functions
            .push(Instruction::CreateFn(func, Box::new(code)));
        Instruction::None
    }

    pub fn generate(&mut self) {
        for statement in self.program {
            match statement {
                Statement::CompoundStatement(compound_statement) => todo!(),
                Statement::Expr(expression) => todo!(),
                Statement::Let(var_declaration, expression) => todo!(),
                Statement::Fn(fn_declaration, compound_statement) => {
                    self.generate_function(fn_declaration, compound_statement);
                }
                Statement::AutoReturn(statement) => todo!(),
                Statement::Return(expression) => todo!(),
            }
        }
    }

    pub fn functions(self) -> Vec<Instruction<'a>> {
        self.functions
    }
}
