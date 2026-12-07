use std::{iter::Peekable, sync::mpsc::Iter, vec::IntoIter};

use crate::{compiler::bytecode::generate, lexer::{scanning::Scanner, tokens::{Token, Value}}};

pub struct Parser {
    tokens: Vec<Token>,
}

fn infix_binding_power(c:char) -> (f32, f32){
    match c{
        '+' | '-' => (1.0, 1.1),
        '*' | '/'  => (2.0, 2.1),
        _ => panic!("fuck you and your {c}")
    }
}

impl Parser{
    


    pub fn new(data:String) -> Self{
        Parser{
            tokens: Scanner::new().scan_tokens(&data)
        }
    }


    pub fn expretion(&self) {
            let mut min_bp = 0.0;
            let mut i = 0;
            let mut l = match &self.tokens[i] {
                Token::Literals(x) => x,
                t =>panic!("bad token {:?}", t)
            };
            loop{
                match &self.tokens[i + 1]{
                    Token::EOF => break,
                    Token::Operators(x) => {
                        let(l_bp, r_bp) = infix_binding_power(*x);
                            match x {
                                '+' => {
                                    let mut g= match  &self.tokens[i + 1] {
                                        Token::Literals(x) => x,
                                        t =>panic!("bad token {:?}", t)
                                    };
                                        generate::add(g);
                                    }
                                    
                                t =>panic!("bad token {:?}", t)
                            }
                        
                        i+1;
                        min_bp = r_bp;
                    }
                    t =>panic!("bad token {:?}", t)
                }
            }
        
    }
}