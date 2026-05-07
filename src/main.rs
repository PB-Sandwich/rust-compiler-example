use crate::{code_gen::CodeGenerator, interpreter::Interpreter, lexer::Lexer, parser::Parser};

mod code_gen;
mod interpreter;
mod lexer;
mod parser;

fn main() {
    let mut lexer = Lexer::new(
        "
        fn add(a: i32, b: i32) -> i32 {
            let c: i32 = { (a + b) * 10 };
            -c
        }

        fn main() -> i32 {
            add(10, 5)
        }
        ",
    );

    if let Err(e) = lexer.tokenize() {
        eprintln!("{e}");
        return;
    };
    let tokens = lexer.results();
    // for r in &tokens {
    //     println!("{r:?}")
    // }

    let mut parser = Parser::new(&tokens);
    if let Err(e) = parser.parse() {
        eprintln!("{e:?}");
        return;
    }

    let parse_tree = parser.results();

    for n in &parse_tree {
        println!("{n:?}\n");
    }
    println!("----- ----- ----- ----- -----");

    let mut cg = CodeGenerator::new(&parse_tree);
    cg.generate();
    let functions = cg.functions();

    for f in &functions {
        println!("{f:?}\n");
    }
    println!("----- ----- ----- ----- -----");

    let mut i = Interpreter::new();
    for f in &functions {
        let value = i.run(f);
    }
    let call_main = code_gen::Instruction::Call {
        func: Box::new(code_gen::Instruction::Fetch("main")),
        args: Vec::new(),
    };
    let value = i.run(&call_main);
    println!("{value:?}");
}
