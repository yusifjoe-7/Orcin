use inkwell::context::Context;

use crate::Compiler::{self, code_gen::master::CodeGenerator, lexer::tokens::{Operation, TokenKind}, parser::{expression::Expr, parsing::Parser}};




impl<'ctx>  Parser<'ctx> {
    pub fn parse(&mut self,){
        self.compiler.set_up();
        while self.tokens.peek().map(|t| &t.kind) != Some(&TokenKind::EOF) {
            match self.tokens.peek().map(|t| &t.kind) {
           Some(&TokenKind::Let) => self.vars(),
           Some(&TokenKind::Identifiers(_)) => self.expr(),
           t => panic!("undefind token {:?}", t)

        }
        }
        
    }

    fn vars(&mut self){
        self.tokens.next();
        if let Some(TokenKind::Identifiers(i))  = dbg!(self.tokens.next().map(|t| t.kind)){
            if let Some(TokenKind::Operators(Operation::Equal))  = self.tokens.next().map(|t| t.kind){
                let expr = self.expression(0.0);
                if self.tokens.peek().map(|t| &t.kind) != Some(&TokenKind::Semicolon){
                    panic!("expect: ;")
                }
                self.compiler.define_var(i, dbg!(&expr));
            }else {
                panic!("expect: =")
            }
            

        }else{
            panic!("expect: Identifiers")
        }
        self.tokens.next();
    }

    fn expr(&mut self){
        let exp = self.expression(0.0);
        self.tokens.next_if(|x| x.kind != TokenKind::Semicolon);
        if dbg!(self.tokens.peek().map(|t| &t.kind)) != Some(&TokenKind::Semicolon){
            panic!("expect: ;")
        }else {
            self.compiler.compile_expr(dbg!(&exp));
        }
         self.tokens.next();
    }
}