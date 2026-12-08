use std::usize;
use num_traits::Num;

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

            x if x == Opcode::DouEqualCmp as usize => self.handle_exp_op(Self::equal_cmp),
            x if x == Opcode::NotEqualCmp as usize => self.handle_exp_op(Self::not_equal_cmp),
            x if x == Opcode::LessEqualCmp as usize => self.handle_exp_op(Self::less_equal_cmp),
            x if x == Opcode::MoreEqualCmp as usize => self.handle_exp_op(Self::more_equal_cmp),
            x if x == Opcode::LessCmp as usize => self.handle_exp_op(Self::less_cmp),
            x if x == Opcode::MoreCmp as usize => self.handle_exp_op(Self::more_cmp),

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

    fn add(a: Value, b: Value) -> Value {
    match (a, b) {
        (Value::Int(a), Value::Int(b)) => Value::Int(a + b),

        (Value::Float(a), Value::Float(b)) => Value::Float(a + b),

        (Value::Int(a), Value::Float(b)) => Value::Float(a as f64 + b),

        (Value::Float(a), Value::Int(b)) => Value::Float(a + b as f64),
        e => panic!("Wrong Value: {:?}", e)
    }
}

    fn div(a: Value, b: Value) -> Value {
        match (a, b) {
            (Value::Int(a), Value::Int(b)) => Value::Int(a / b),
            (Value::Float(a), Value::Float(b)) => Value::Float(a / b),
            (Value::Int(a), Value::Float(b)) => Value::Float(a as f64 / b),
            (Value::Float(a), Value::Int(b)) => Value::Float(a / b as f64),
            e => panic!("Wrong Value: {:?}", e)
        }
    }

    fn mul(a: Value, b: Value) -> Value {
        match (a, b) {
            (Value::Int(a), Value::Int(b)) => Value::Int(a * b),
            (Value::Float(a), Value::Float(b)) => Value::Float(a * b),
            (Value::Int(a), Value::Float(b)) => Value::Float(a as f64 * b),
            (Value::Float(a), Value::Int(b)) => Value::Float(a * b as f64),
            e => panic!("Wrong Value: {:?}", e)
        }
    }

    fn sub(a: Value, b: Value) -> Value {
        match (a, b) {
            (Value::Int(a), Value::Int(b)) => Value::Int(a - b),
            (Value::Float(a), Value::Float(b)) => Value::Float(a - b),
            (Value::Int(a), Value::Float(b)) => Value::Float(a as f64 - b),
            (Value::Float(a), Value::Int(b)) => Value::Float(a - b as f64),
            e => panic!("Wrong Value: {:?}", e)
        }
    }


    fn equal_cmp(a: Value, b: Value) -> Value {
    match (a, b) {
        (Value::Int(a), Value::Int(b)) => Value::Bool(a == b),
        (Value::Float(a), Value::Float(b)) => Value::Bool(a == b),
        (Value::Int(a), Value::Float(b)) => Value::Bool(a as f64 == b),
        (Value::Float(a), Value::Int(b)) => Value::Bool(a == b as f64),
        _ => panic!("Invalid operands for equality comparison"),
    }
}

fn not_equal_cmp(a: Value, b: Value) -> Value {
    match (a, b) {
        (Value::Int(a), Value::Int(b)) => Value::Bool(a != b),
        (Value::Float(a), Value::Float(b)) => Value::Bool(a != b),
        (Value::Int(a), Value::Float(b)) => Value::Bool(a as f64 != b),
        (Value::Float(a), Value::Int(b)) => Value::Bool(a != b as f64),
        _ => panic!("Invalid operands for inequality comparison"),
    }
}

fn less_equal_cmp(a: Value, b: Value) -> Value {
    match (a, b) {
        (Value::Int(a), Value::Int(b)) => Value::Bool(a <= b),
        (Value::Float(a), Value::Float(b)) => Value::Bool(a <= b),
        (Value::Int(a), Value::Float(b)) => Value::Bool((a as f64) <= b),
        (Value::Float(a), Value::Int(b)) => Value::Bool(a <= b as f64),
        _ => panic!("Invalid operands for less-equal comparison"),
    }
}

fn more_equal_cmp(a: Value, b: Value) -> Value {
    match (a, b) {
        (Value::Int(a), Value::Int(b)) => Value::Bool(a >= b),
        (Value::Float(a), Value::Float(b)) => Value::Bool(a >= b),
        (Value::Int(a), Value::Float(b)) => Value::Bool((a as f64) >= b),
        (Value::Float(a), Value::Int(b)) => Value::Bool(a >= b as f64),
        _ => panic!("Invalid operands for greater-equal comparison"),
    }
}

fn less_cmp(a: Value, b: Value) -> Value {
    match (a, b) {
        (Value::Int(a), Value::Int(b)) => Value::Bool(a < b),
        (Value::Float(a), Value::Float(b)) => Value::Bool(a < b),
        (Value::Int(a), Value::Float(b)) => Value::Bool((a as f64) < b),
        (Value::Float(a), Value::Int(b)) => Value::Bool(a < b as f64),
        _ => panic!("Invalid operands for less-than comparison"),
    }
}

fn more_cmp(a: Value, b: Value) -> Value {
    match (a, b) {
        (Value::Int(a), Value::Int(b)) => Value::Bool(a > b),
        (Value::Float(a), Value::Float(b)) => Value::Bool(a > b),
        (Value::Int(a), Value::Float(b)) => Value::Bool((a as f64) > b),
        (Value::Float(a), Value::Int(b)) => Value::Bool(a > b as f64),
        _ => panic!("Invalid operands for greater-than comparison"),
    }
}

    


    fn handle_exp_op(& mut self, thefun: fn(Value, Value) -> Value){
        let p1 = self.stack.pop();
        let p2 = self.stack.pop();
        p1.unwrap();
        p2.unwrap();
        match (p1, p2) {
            (Some(x), Some(y),) =>self.stack.push(thefun(y , x)),
            _ => panic!("shit")

        }
        
    }
}