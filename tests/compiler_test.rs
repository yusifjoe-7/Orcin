use orcin::{compile::{compiler::Compiler, opcode::Opcode}, parser::parsing::Parser};



#[test]
fn test4() {
    let mut c = Compiler::new();
    let mut p = Parser::new(String::from("1+2*3-2"));

    c.compile(p.expression(0.0));


    
   assert_eq!(
    c.get_code(),
    &vec![
        Opcode::Constant as usize, 0,   // push 1
        Opcode::Constant as usize, 1,   // push 2
        Opcode::Constant as usize, 2,   // push 3
        Opcode::Multiply as usize,      // 2 * 3
        Opcode::Add as usize,           // 1 + 6
        Opcode::Constant as usize, 3,   // push 2
        Opcode::Sub as usize,            // 7 - 2
        Opcode::Return as usize           
    ]
);
}



#[test]
fn test5() {
    let mut c = Compiler::new();
    let mut p = Parser::new(String::from("1+ 2*3 -2"));

    c.compile(p.expression(0.0));


    
   assert_eq!(
    c.get_code(),
    &vec![
        Opcode::Constant as usize, 0,   // push 1
        Opcode::Constant as usize, 1,   // push 2
        Opcode::Constant as usize, 2,   // push 3
        Opcode::Multiply as usize,      // 2 * 3
        Opcode::Add as usize,           // 1 + 6
        Opcode::Constant as usize, 3,   // push 2
        Opcode::Sub as usize,           // 7 - 2
        Opcode::Return as usize 
        
    ]
);
}

#[test]
fn equal_cmp1() {
    let mut c = Compiler::new();
    let mut p = Parser::new(String::from("3 == 1"));

    c.compile(p.expression(0.0));


    
   assert_eq!(
    c.get_code(),
    &vec![
        Opcode::Constant as usize, 0,   // push 3
        Opcode::Constant as usize, 1,   // push 1
        Opcode::DouEqualCmp as usize, // == 
        Opcode::Return as usize  
    ]
);
}


