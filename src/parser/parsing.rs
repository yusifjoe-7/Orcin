use std::{iter::Peekable, vec::IntoIter};
use crate::lexer::tokens::Operation;
use crate::parser::expression::Expr;
use crate::{lexer::{scanning::Scanner, tokens::{Token, Value}}};


fn infix_binding_power(c:Operation) -> (f32, f32){
    match c{
        Operation::Plus | Operation::Minus => (1.0, 1.1),
        Operation::Star | Operation::Slash  => (2.0, 2.1),
        _ => panic!("fuck you and your {:?}", c)
    }
}

pub struct Parser {
    tokens: Peekable<IntoIter<Token>>,
}

impl Parser {
    pub fn new(data: String) -> Self {
        Parser {
            tokens: Scanner::new().scan_tokens(&data).into_iter().peekable()
        }
    }

    pub fn expression (&mut self, min_bp:f32) -> Expr{
        let mut l = match self.tokens.next() {
           Some(Token::Literals(x)) => Expr::Atom(x),
           Some(Token::Operators(Operation::LParen))=> {
                let lhs = self.expression(0.0);
                assert_eq!(self.tokens.next().unwrap(), Token::Operators(Operation::RParen));
                lhs
           },
           t => panic!("Bad Token {:?}", t)
        };
        loop{
            let op = match self.tokens.peek() {
                Some(Token::EOF) => break,
                Some(Token::Operators(Operation::RParen)) => break,
                Some(Token::Operators(x)) => *x,
                t => panic!("Bad Token {:?}", t)  
            };
            let (l_bp, r_bp) = infix_binding_power(op);
            if l_bp < min_bp {
                break;
            }
            self.tokens.next();
            let r = self.expression(r_bp);
            l = Expr::Opration(op, vec![l, r])
        }
        l
    }

}