// use crate::Compiler::{lexer::tokens::Value, parser::{expression::Expr, parsing::Parser}};


// #[test]
// fn test3() {
//     let mut p = Parser::new(String::from("1 == 1"));
    

//     assert_eq!(p.expression(0.0),
//         Expr::Binary{
//              left:Box::new(Expr::Literals(Value::Int(1))),
//              op: crate::Compiler::lexer::tokens::Operation::DouEqual,
//              right: Box::new(Expr::Literals(Value::Int(1))),
//         }
             
//     );

    
//     // assert!(true);
// }


// #[test]
// fn fun_test1() {
//     let mut p = Parser::new(String::from("print(1+4 * 2)"));
    

//     assert_eq!(p.expression(0.0),
//         Expr::Call { name: String::from("print"), args: vec![
//             Expr::Binary { left: Box::new(Expr::Literals(Value::Int(1))), op: crate::Compiler::lexer::tokens::Operation::Plus, right:
//                 Box::new( Expr::Binary { left: Box::new(Expr::Literals(Value::Int(4))), op: crate::Compiler::lexer::tokens::Operation::Star, right: Box::new(Expr::Literals(Value::Int(2))) })
//              }
//         ] }
             
//     );

    
//     // assert!(true);
// }

// #[test]
// fn fun_test2() {
//     let mut p = Parser::new(String::from("print(1+4 * 2, 1)"));
    

//     assert_eq!(p.expression(0.0),
//         Expr::Call { name: String::from("print"), args: vec![
//             Expr::Binary { left: Box::new(Expr::Literals(Value::Int(1))), op: crate::Compiler::lexer::tokens::Operation::Plus, right:
//                 Box::new( Expr::Binary { left: Box::new(Expr::Literals(Value::Int(4))), op: crate::Compiler::lexer::tokens::Operation::Star, right: Box::new(Expr::Literals(Value::Int(2))) })
//              }
//         ,
//         Expr::Literals(Value::Int(1))
//         ] }
             
//     );

    
//     // assert!(true);
// }