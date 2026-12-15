
use super::tokens::Value;

use crate::Compiler::lexer::tokens::{Operation, Token, TokenKind};

pub struct Scanner{
     tokens:Vec<Token>,
     line: usize,
     column: usize
}

impl Scanner {
    pub fn new() -> Self {
            Scanner {
                tokens: vec![],
                line: 1,
                column: 1,
            }
        } 


    fn token_push(&mut self, kind: TokenKind){
        self.tokens.push(
            Token{
                kind:kind,
                line: self.line,
                column: self.column
            }
        );
        self.column += 1;
    }

    fn numbs(&mut self, d:String){
        if d.contains('.'){
            self.token_push(
                TokenKind::Literals(Value::Float(d.parse::<f64>().unwrap()))
            );
        }else {
            self.token_push(
                TokenKind::Literals(Value::Int(d.parse::<i32>().unwrap()))
            );
        }
        self.column += d.len() - 1;
    }


    fn handle_string(&mut self, s: String){
        match s.as_str() {
           "let" => self.token_push(TokenKind::Let),
            _ => self.token_push(TokenKind::Identifiers(s))
        }
       
    }

    pub fn scan_tokens(mut self, data: &str) -> Vec<Token>{
        let mut data = data.chars().peekable();
        
        while let Some(c) = data.next() {
            match c {
                '+' => self.token_push(TokenKind::Operators(Operation::Plus)),
                '-' => self.token_push(TokenKind::Operators(Operation::Minus)),
                '*' => self.token_push(TokenKind::Operators(Operation::Star)),
                '/' => self.token_push(TokenKind::Operators(Operation::Slash)),
                '0'..='9' => {
                    let mut buf = String::from(c);
                    while let Some(c) = data.next_if(|c| c.is_ascii_digit() ||  c == &'.') {
                        buf.push(c);
                    }
                    self.numbs(buf);
                },
                ',' => self.token_push(TokenKind::Operators(Operation::Comma)),
                ';' => self.token_push(TokenKind::Semicolon),

                
                ' ' => self.column += 1,
                '\t' => self.column += 4,
                '\n' => { self.line += 1; self.column = 1; },

                '=' => {
                    if let Some(x) = data.peek() {
                        match x {
                           '=' => {self.token_push(TokenKind::Operators(Operation::DouEqual)); self.column +=1; data.next();}, 
                           _ => {self.token_push(TokenKind::Operators(Operation::Equal)); self.column +=1}
                        }
                    }
                },
                '!' => {if let Some(x) = data.peek() {
                        match x {
                           '=' => {self.token_push(TokenKind::Operators(Operation::NotEqual)); self.column +=1; data.next();}, 
                           _ => continue
                        }}},

                '<' => {if let Some(x) = data.peek() {
                        match x {
                           '=' => {self.token_push(TokenKind::Operators(Operation::LessEqual)); self.column +=1; data.next();},
                           _ => { self.token_push(TokenKind::Operators(Operation::Less));
                            continue}
                        }}},
                '>' => {if let Some(x) = data.peek() {
                        match x {
                           '=' => {self.token_push(TokenKind::Operators(Operation::MoreEqual)); self.column +=1; data.next();},
                           _ => { self.token_push(TokenKind::Operators(Operation::More));
                            continue}
                        }}},
                    


                '(' => self.token_push(TokenKind::Operators(Operation::LParen)),
                ')' => self.token_push(TokenKind::Operators(Operation::RParen)),


                'A'..='z' => {
                    let mut buf = String::from(c);
                    while let Some(c) = data.next_if(|c| c.is_ascii_alphabetic()) {
                        buf.push(c);
                    }
                    self.handle_string(buf);
                },
                _ => panic!("unkown token {c}")
            }
        }
        self.token_push(TokenKind::EOF);
      self.tokens
    }
}