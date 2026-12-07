use std::usize;

use crate::{compile::{chunk::Chunk, opcode::Opcode}, lexer::tokens::Value};



pub struct VM{
    chunk: Chunk,
    stack: Vec<Value>,
    ip: usize
}


impl VM {
    pub fn new(chunk: Chunk)-> Self{
        Self { chunk, stack: Vec::new(), ip: 0 }
    }

    pub fn run(& mut self)-> Option<Value>{
        while  self.ip < self.chunk.code.len(){
            let current = self.chunk.code[self.ip];
            match current {
            x if x == Opcode::Add as usize => self.handle_exp_op(Self::add),
            x if x == Opcode::Sub as usize => self.handle_exp_op(Self::sub),
            x if x == Opcode::Multiply as usize => self.handle_exp_op(Self::mul),
            x if x == Opcode::Divide as usize => self.handle_exp_op(Self::div),
            x if x == Opcode::Constant as usize => self.handle_constans(),
            x if x == Opcode::Return as usize => {
            return self.stack.pop()
        },
            _ => panic!("unknown opcode: {}", current),
            }
            self.ip += 1;

        }
        None
    }

    fn handle_constans(& mut self){
        self.ip += 1;
        let v = self.chunk.Values[self.chunk.code[self.ip]];
        self.stack.push(v);
    }

    fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    fn div(a: i32, b: i32) -> i32 {
        a / b
    }

    fn mul(a: i32, b: i32) -> i32 {
        a * b
    }

    fn sub(a: i32, b: i32) -> i32 {
        a - b
    }


    fn handle_exp_op(& mut self, thefun: fn(i32, i32) -> i32){
        let p1 = self.stack.pop();
        let p2 = self.stack.pop();
        p1.unwrap();
        p2.unwrap();
        match (p1, p2) {
            (Some(Value::Int(x)), Some(Value::Int(y)),) =>self.stack.push(Value::Int(thefun(y , x))),
            _ => panic!("shit")

        }
        
    }
}