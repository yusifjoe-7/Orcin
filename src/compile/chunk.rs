use crate::lexer::tokens::Value;



pub struct Chunk{
    pub code: Vec<usize>,
    pub Values: Vec<Value>,
}