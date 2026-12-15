use std::{iter::Peekable, vec::IntoIter};
use inkwell::context::Context;

use crate::Compiler::code_gen::master::CodeGenerator;
use crate::Compiler::lexer::tokens::{Operation, TokenKind};
use crate::Compiler::parser::expression::Expr;
use crate::Compiler::{lexer::{scanning::Scanner, tokens::{Token, Value}}};


fn infix_binding_power(c:Operation) -> (f32, f32){
    match c{
        Operation::DouEqual | Operation::NotEqual => (1.0, 1.1),
        Operation::MoreEqual | Operation::LessEqual => (2.0, 2.1),
        Operation::More | Operation::Less => (3.0, 3.1),
        Operation::Plus | Operation::Minus => (4.0, 4.1),
        Operation::Star | Operation::Slash  => (5.0, 5.1),
        _ => panic!("fuck you and your {:?}", c)
    }
}

pub struct Parser<'ctx> {
    pub tokens: Peekable<IntoIter<Token>>,
    pub compiler: CodeGenerator<'ctx>
}

impl<'ctx> Parser <'ctx>{
    pub fn new(data: String,  main_context:&'ctx Context) -> Self {
        Parser {
            tokens: Scanner::new().scan_tokens(&data).into_iter().peekable(),
            compiler: CodeGenerator::new(main_context, "main")
        }
    }

    pub fn expression (&mut self, min_bp:f32) -> Expr{



            let mut l = match self.tokens.next().map(|t| t.kind) {
           Some(TokenKind::Literals(value)) => Expr::Literals(value),
           Some(TokenKind::Identifiers(s)) => Expr::Identifiers(s),
           Some(TokenKind::Operators(Operation::LParen))=> {
                let lhs = self.expression(0.0);
                assert_eq!(self.tokens.next().unwrap().kind, TokenKind::Operators(Operation::RParen));
                lhs
           },
           t => panic!("Bad Token {:?}", t)
        };

        loop{
            let op = match self.tokens.peek().map(|t| &t.kind) {
                Some(TokenKind::EOF) => break,
                Some(TokenKind::Operators(Operation::RParen)) => break,
                Some(TokenKind::Operators(Operation::Comma)) => break,
                Some(TokenKind::Semicolon) => break,

                Some(TokenKind::Operators(Operation::LParen)) => {
                    if let Expr::Identifiers(s)= &l{

                        let mut the_args = Vec::new();


                        loop{
                            self.tokens.next();
                            the_args.push(self.expression(0.0));
                            if Some(&TokenKind::Operators(Operation::Comma)) == self.tokens.peek().map(|t| &t.kind)
                            {}else {
                                break;
                            }
                        }

                        let current = Expr::Call { name:s.clone() , args: the_args };

                        if self.tokens.peek().map(|t| &t.kind) == Some(&TokenKind::Operators(Operation::RParen)){
                            return current
                        }else{
                            panic!("expect )")
                        }


                        
                    }else {
                        panic!("cannot find the Identifiers");
                    }
                }

                Some(TokenKind::Operators(x)) => x,
                t => panic!("Bad Token 2 {:?}", t)
            };
            
            let (l_bp, r_bp) = infix_binding_power(*op);
            if l_bp < min_bp {
                break;
            }
            let op = match self.tokens.next().map(|f| f.kind) {
                Some(TokenKind::Operators(x)) => x,
                _ => unreachable!("how do you get here !?")
            };
            let r = self.expression(r_bp);
            l = Expr::Binary {
                left: Box::new(l),
                op,
                right: Box::new(r),
            };

        };
        l


        
    }

}