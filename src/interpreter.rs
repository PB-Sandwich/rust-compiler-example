use std::{collections::HashMap, ops::ControlFlow};

use crate::code_gen::{Instruction, Var, VarDef};

#[derive(Debug, Clone)]
pub enum Value<'a> {
    None,
    U128(u128),
    I128(i128),
    Func(&'a Instruction<'a>),
}

pub struct Interpreter<'a> {
    symbols: Vec<HashMap<String, (Var<'a>, Value<'a>)>>,
}

impl<'a> Interpreter<'a> {
    pub fn new() -> Self {
        Self {
            symbols: vec![HashMap::new()],
        }
    }

    pub fn new_scope(&mut self) {
        self.symbols.push(HashMap::new());
    }

    pub fn leave_scope(&mut self) {
        self.symbols.pop();
    }

    pub fn create_symbol(&mut self, var: Var<'a>, value: Value<'a>) {
        self.symbols
            .last_mut()
            .unwrap()
            .insert(var.name.to_string(), (var, value));
    }

    pub fn get_symbol(&self, name: &str) -> Option<&(Var<'a>, Value<'a>)> {
        for table in self.symbols.iter().rev() {
            if let Some(value) = table.get(name) {
                return Some(value);
            }
        }
        None
    }

    pub fn get_symbol_mut(&mut self, name: &str) -> Option<&mut (Var<'a>, Value<'a>)> {
        for table in self.symbols.iter_mut().rev() {
            if let Some(value) = table.get_mut(name) {
                return Some(value);
            }
        }
        None
    }

    pub fn run(&mut self, instruction: &'a Instruction<'a>) -> ControlFlow<Value<'a>, Value<'a>> {
        match instruction {
            Instruction::None => ControlFlow::Continue(Value::None),
            Instruction::Compound(instructions) => {
                self.new_scope();
                let mut ret = Value::None;
                for int in instructions {
                    if let Instruction::ReturnBlock(_) = int {
                        ret = self.run(int)?;
                    } else {
                        self.run(int)?;
                    }
                }
                self.leave_scope();
                ControlFlow::Continue(ret)
            }
            Instruction::Call { func, args } => {
                let Instruction::Fetch(func) = &**func else {
                    todo!()
                };
                let (
                    Var {
                        name: _,
                        def:
                            VarDef {
                                access_type,
                                data_type: crate::code_gen::DataType::Func(def),
                            },
                    },
                    Value::Func(func_body),
                ) = self.get_symbol(func).unwrap().clone()
                else {
                    todo!()
                };
                self.new_scope();
                for (name, arg) in def.args.iter().zip(args.iter()) {
                    let value = self.run(arg)?;
                    self.create_symbol(name.clone(), value);
                }
                let ret = ControlFlow::Continue(match self.run(func_body) {
                    ControlFlow::Continue(value) => value,
                    ControlFlow::Break(value) => value,
                });
                self.leave_scope();
                ret
            }
            Instruction::Create(var, instruction) => {
                let value = self.run(instruction)?;
                self.create_symbol(var.clone(), value);
                ControlFlow::Continue(Value::None)
            }
            Instruction::CreateFn(var, instruction) => {
                self.create_symbol(var.clone(), Value::Func(instruction));
                ControlFlow::Continue(Value::None)
            }
            Instruction::Store(var, instruction) => {
                self.get_symbol_mut(var.name).unwrap().1 = self.run(instruction)?;
                ControlFlow::Continue(Value::None)
            }
            Instruction::Fetch(name) => {
                ControlFlow::Continue(self.get_symbol(name).unwrap().1.clone())
            }
            Instruction::Value(value) => match value {
                crate::code_gen::Value::UInt(int) => ControlFlow::Continue(Value::U128(*int)),
            },
            Instruction::Add(lhs, rhs) => {
                let l = self.run(lhs)?;
                let r = self.run(rhs)?;
                ControlFlow::Continue(match (l, r) {
                    (Value::U128(l), Value::U128(r)) => Value::U128(l + r),
                    (Value::U128(l), Value::I128(r)) => Value::I128(l as i128 + r),
                    (Value::I128(l), Value::U128(r)) => Value::I128(l + r as i128),
                    (Value::I128(l), Value::I128(r)) => Value::I128(l + r),
                    _ => todo!(),
                })
            }
            Instruction::Sub(lhs, rhs) => {
                let l = self.run(lhs)?;
                let r = self.run(rhs)?;
                ControlFlow::Continue(match (l, r) {
                    (Value::U128(l), Value::U128(r)) => Value::U128(l - r),
                    (Value::U128(l), Value::I128(r)) => Value::I128(l as i128 - r),
                    (Value::I128(l), Value::U128(r)) => Value::I128(l - r as i128),
                    (Value::I128(l), Value::I128(r)) => Value::I128(l - r),
                    _ => todo!(),
                })
            }
            Instruction::Mul(lhs, rhs) => {
                let l = self.run(lhs)?;
                let r = self.run(rhs)?;
                ControlFlow::Continue(match (l, r) {
                    (Value::U128(l), Value::U128(r)) => Value::U128(l * r),
                    (Value::U128(l), Value::I128(r)) => Value::I128(l as i128 * r),
                    (Value::I128(l), Value::U128(r)) => Value::I128(l * r as i128),
                    (Value::I128(l), Value::I128(r)) => Value::I128(l * r),
                    _ => todo!(),
                })
            }
            Instruction::Div(lhs, rhs) => {
                let l = self.run(lhs)?;
                let r = self.run(rhs)?;
                ControlFlow::Continue(match (l, r) {
                    (Value::U128(l), Value::U128(r)) => Value::U128(l / r),
                    (Value::U128(l), Value::I128(r)) => Value::I128(l as i128 / r),
                    (Value::I128(l), Value::U128(r)) => Value::I128(l / r as i128),
                    (Value::I128(l), Value::I128(r)) => Value::I128(l / r),
                    _ => todo!(),
                })
            }
            Instruction::Neg(instruction) => {
                let value = self.run(instruction)?;
                ControlFlow::Continue(match value {
                    Value::U128(int) => Value::I128(-(int as i128)),
                    Value::I128(int) => Value::I128(-int),
                    _ => todo!(),
                })
            }
            Instruction::ReturnFunc(instruction) => ControlFlow::Break(self.run(instruction)?),
            Instruction::ReturnBlock(instruction) => self.run(instruction),
        }
    }
}
