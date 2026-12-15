use crate::Compiler::lexer::scanning::Scanner;
use crate::Compiler::lexer::tokens::{Token, TokenKind, Value};

    #[test]
    fn test1(){
        let data = "2+2- 5*4";
        let scanner = Scanner::new();
        let result = scanner.scan_tokens(data);
        let ex_result = vec![
            Token{
                kind:TokenKind::Literals(Value::Int(2)),
                line:1,
                column:1
            
            },
            Token{
                kind:TokenKind::Operators(crate::Compiler::lexer::tokens::Operation::Plus),
                line:1,
                column:2
            
            },
            Token{
                kind:TokenKind::Literals(Value::Int(2)),
                line:1,
                column:3
            
            },
            Token{
                kind:TokenKind::Operators(crate::Compiler::lexer::tokens::Operation::Minus),
                line:1,
                column:4
            
            },
            Token{
                kind:TokenKind::Literals(Value::Int(5)),
                line:1,
                column:6
            
            },
            Token{
                kind:TokenKind::Operators(crate::Compiler::lexer::tokens::Operation::Star),
                line:1,
                column:7
            
            },
            Token{
                kind:TokenKind::Literals(Value::Int(4)),
                line:1,
                column:8
            
            },
            Token{
                kind:TokenKind::EOF,
                line:1,
                column:9
            
            }
            
            
            
        ];

        

        assert_eq!(result, ex_result);
    }

    // #[test]
    // fn test2(){
    //     let data = "2+\r2- 5*4";
    //     let scanner = Scanner::new();
    //     let result = scanner.scan_tokens(data);
    //     let ex_result = vec![
    //         Token::Literals(Value::Int(2)),
    //         Token::Operators(orcin::lexer::tokens::Operation::Plus),
    //         Token::Literals(Value::Int(2)),
    //         Token::Operators(orcin::lexer::tokens::Operation::Minus),
    //         Token::Literals(Value::Int(5)),
    //         Token::Operators(orcin::lexer::tokens::Operation::Star),
    //         Token::Literals(Value::Int(4)),
    //          Token::EOF
    //     ];

        

    //     assert_eq!(result, ex_result);
    // }


#[test]
    fn scan_equal1(){
        let data = "2 == 2";
        let scanner = Scanner::new();
        let result = scanner.scan_tokens(data);
        let ex_result = vec![
            Token{
                kind:TokenKind::Literals(Value::Int(2)),
                line:1,
                column:1
            
            },
            Token{
                kind:TokenKind::Operators(crate::Compiler::lexer::tokens::Operation::DouEqual),
                line:1,
                column:3
            
            },
            Token{
                kind:TokenKind::Literals(Value::Int(2)),
                line:1,
                column:6
            
            },
            Token{
                kind:TokenKind::EOF,
                line:1,
                column:7
            
            }
        ];

        

        assert_eq!(result, ex_result);
    }

    
#[test]
    fn scan_equal2(){
        let data = "2 > 2";
        let scanner = Scanner::new();
        let result = scanner.scan_tokens(data);
        let ex_result = vec![
            Token{
                kind:TokenKind::Literals(Value::Int(2)),
                line:1,
                column:1
            
            },
            Token{
                kind:TokenKind::Operators(crate::Compiler::lexer::tokens::Operation::More),
                line:1,
                column:3
            
            },
            Token{
                kind:TokenKind::Literals(Value::Int(2)),
                line:1,
                column:5
            
            },
            Token{
                kind:TokenKind::EOF,
                line:1,
                column:6
            }
            
        ];

        

        assert_eq!(result, ex_result);
    }