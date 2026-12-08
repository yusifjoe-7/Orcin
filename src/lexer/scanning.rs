use std::ops::ControlFlow::Continue;

use super::tokens::Value;

use crate::lexer::tokens::{Operation, Token};

pub struct Scanner{
     tokens:Vec<Token>,
     buffer: String,
     line: usize,
     column: usize
}

impl Scanner {
    pub fn new() -> Self {
            Scanner {
                tokens: vec![],
                buffer: String::from(""),
                line: 0,
                column: 0,
            }
        }
    pub fn scan_tokens(mut self, data: &str) -> Vec<Token>{
        let mut data = data.chars().peekable();
        
        while let Some(&c) = data.peek() {
            match c {
                '+' => self.tokens.push(Token::Operators(Operation::Plus)),
                '-' => self.tokens.push(Token::Operators(Operation::Minus)),
                '*' => self.tokens.push(Token::Operators(Operation::Star)),
                '/' => self.tokens.push(Token::Operators(Operation::Slash)),
                '0'..='9' => self.tokens.push(Token::Literals(Value::Int(c.to_digit(10).unwrap() as i32))),
                ' ' => self.column += 1,
                '\t' => self.column += 4,
                '\n' => self.line += 1,
                '\r' => {
                    data.next();
                    continue;
                },

                '=' => {
                    if let Some(x) = data.next() {
                        match x {
                           '=' => self.tokens.push(Token::Operators(Operation::DouEqual)), 
                           '!' => self.tokens.push(Token::Operators(Operation::NotEqual)),
                           _ => continue
                        }
                    }
                },

                '<' => {if let Some(x) = data.next() {
                        match x {
                           '=' => self.tokens.push(Token::Operators(Operation::LessEqual)), 
                           _ => continue
                        }}},
                '>' => {if let Some(x) = data.next() {
                        match x {
                           '=' => self.tokens.push(Token::Operators(Operation::MoreEqual)), 
                           _ => continue
                        }}},
                    


                '(' => self.tokens.push(Token::Operators(Operation::LParen)),
                ')' => self.tokens.push(Token::Operators(Operation::RParen)),
                _ => panic!("unkown token {c}")
            }
            data.next();
        }
        self.tokens.push(Token::EOF);
      self.tokens
    }
}