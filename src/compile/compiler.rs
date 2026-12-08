use crate::{compile::{chunk::Chunk, opcode::{self, Opcode}}, lexer::tokens::{Operation, Value}, parser::{expression::Expr::{self, Opration}, parsing::Parser}};



pub struct Compiler{
    code: Vec<usize>,
    Values: Vec<Value>,
}



impl Compiler {
    
    pub fn new() -> Self{
        Compiler { code: Vec::new(), Values: Vec::new()}
    }

    fn handle_plus(&mut self){
        self.code.push(Opcode::Add as usize);
    }
    fn handle_minus(&mut self){
        self.code.push(Opcode::Sub as usize);
    }
    fn handle_mul(&mut self){
        self.code.push(Opcode::Multiply as usize);
    }
    fn handle_div(&mut self){
        self.code.push(Opcode::Divide as usize);
    }


    fn handle_number(&mut self, v:Value){
        self.code.push(Opcode::Constant as usize);
        self.Values.push(v);
        self.code.push(self.Values.len() - 1);
    }

    fn handle_dou_cmp(&mut self){
        self.code.push(Opcode::DouEqualCmp as usize);
    }

    fn handle_not_cmp(&mut self){
        self.code.push(Opcode::NotEqualCmp as usize);
    }

    fn handle_less_equal_cmp(&mut self){
        self.code.push(Opcode::LessEqualCmp as usize);
    }

    fn handle_more_equal_cmp(&mut self){
        self.code.push(Opcode::MoreEqualCmp as usize);
    }

    fn handle_less_cmp(&mut self){
        self.code.push(Opcode::LessCmp as usize);
    }

    fn handle_more_cmp(&mut self){
        self.code.push(Opcode::MoreCmp as usize);
    }

    fn handle(&mut self, ast: Expr){
        match ast {
           Expr::Atom(v) => self.handle_number(v),
           Expr::Opration(op, e) => {
            for i in e  {
                if let Expr::Atom(b) = i{
                    self.handle_number(b);
                }else {
                    self.handle(i); 
                }
            }
            match op {
                Operation::Plus => self.handle_plus(),
                Operation::Minus => self.handle_minus(),
                Operation::Star=> self.handle_mul(),
                Operation::Slash => self.handle_div(),
                Operation::DouEqual => self.code.push(Opcode::DouEqualCmp as usize),
                Operation::NotEqual => self.code.push(Opcode::NotEqualCmp as usize),
                Operation::LessEqual => self.code.push(Opcode::LessEqualCmp as usize),
                Operation::MoreEqual => self.code.push(Opcode::MoreEqualCmp as usize),
                Operation::Less => self.code.push(Opcode::LessCmp as usize),
                Operation::More => self.code.push(Opcode::MoreCmp as usize),
               _ => panic!("!!!!!!") 
            }
           }
        }
    }
    pub fn compile(&mut self, ast: Expr){
        self.handle(ast);
        self.code.push(Opcode::Return as usize);
    }
    pub fn get_code(&self) -> &Vec<usize>{
        &self.code
    }
    pub fn get_Value(&self) -> &Vec<Value>{
        &self.Values
    }

    pub fn get_chunk(mut self) -> Chunk{
        Chunk{
            code: self.code,
            Values: self.Values
        }
    }
    
}