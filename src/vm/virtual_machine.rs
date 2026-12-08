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

    fn add(a: i32, b: i32) -> Value {
        Value::Int(a + b)
    }

    fn div(a: i32, b: i32) -> Value {
        Value::Int(a / b)
    }

    fn mul(a: i32, b: i32) -> Value {
        Value::Int(a * b)
    }

    fn sub(a: i32, b: i32) -> Value {
        Value::Int(a - b)
    }


    // fn add(a: f64, b: f64) -> Value {
    //     Value::Int(a + b)
    // }

    // fn div(a: i32, b: i32) -> Value {
    //     Value::Int(a / b)
    // }

    // fn mul(a: i32, b: i32) -> Value {
    //     Value::Int(a * b)
    // }

    // fn sub(a: i32, b: i32) -> Value {
    //     Value::Int(a - b)
    // }


    fn equal_cmp<T: PartialEq>(a: T, b: T) -> Value {
        Value::Bool(a == b)
    }

    fn not_equal_cmp<T: PartialEq>(a: T, b: T) -> Value {
       Value::Bool(a != b)
    }

    fn less_equal_cmp<T: Num + PartialOrd>(a: T, b: T) -> Value {
       Value::Bool(a <= b)
    }
    fn more_equal_cmp<T: Num + PartialOrd>(a: T, b: T) -> Value {
        Value::Bool(a >= b)
    }

     fn less_cmp<T: Num + PartialOrd>(a: T, b: T) -> Value {
        Value::Bool(a < b)
    }
     fn more_cmp<T: Num + PartialOrd>(a: T, b: T) -> Value {
       Value::Bool(a > b)
    }

    


    fn handle_exp_op(& mut self, thefun: fn(i32, i32) -> Value){
        let p1 = self.stack.pop();
        let p2 = self.stack.pop();
        p1.unwrap();
        p2.unwrap();
        match (p1, p2) {
            (Some(Value::Int(x)), Some(Value::Int(y)),) =>self.stack.push(thefun(y , x)),
            _ => panic!("shit")

        }
        
    }
}