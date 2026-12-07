use crate::lexer::{scanning::Scanner, tokens::{Token, Value}};

pub struct Parser{
    tokens: Vec<Token>,
}

impl Parser{
    fn infix_binding_power(c:char) -> (f32, f32){
        match c{
            '+' | '-' => (1.0, 1.1),
            '*' | '/'  => (2.0, 2.1),
            _ => panic!("fuck you and your {c}")
        }
    }


    pub fn new(data:String) -> Self{
        Parser{
            tokens: Scanner::new().scan_tokens(&data)
        }
    }

    // pub fn expretion(&self){
    //     let mut data = self.tokens.iter().peekable();
    //     while let Some(&token) = data.peek() {
    //         match token {
    //             Token::Literals(x) => match x {
    //                 Value::Int(z) => 
    //             }
    //         }
    //     }
    // }
}