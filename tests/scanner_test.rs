use orcin::lexer::scanning::Scanner;
use orcin::lexer::tokens::{Token, Value};

    #[test]
    fn test1(){
        let data = "2+2- 5*4";
        let scanner = Scanner::new();
        let result = scanner.scan_tokens(data);
        let ex_result = vec![
            Token::Literals(Value::Int(2)),
            Token::Operators(orcin::lexer::tokens::Operation::Plus),
            Token::Literals(Value::Int(2)),
            Token::Operators(orcin::lexer::tokens::Operation::Minus),
            Token::Literals(Value::Int(5)),
            Token::Operators(orcin::lexer::tokens::Operation::Star),
            Token::Literals(Value::Int(4)),
             Token::EOF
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
            Token::Literals(Value::Int(2)),
            Token::Operators(orcin::lexer::tokens::Operation::DouEqual),
            Token::Literals(Value::Int(2)),
            
             Token::EOF
        ];

        

        assert_eq!(result, ex_result);
    }

    
#[test]
    fn scan_equal2(){
        let data = "2 > 2";
        let scanner = Scanner::new();
        let result = scanner.scan_tokens(data);
        let ex_result = vec![
            Token::Literals(Value::Int(2)),
            Token::Operators(orcin::lexer::tokens::Operation::More),
            Token::Literals(Value::Int(2)),
            
             Token::EOF
        ];

        

        assert_eq!(result, ex_result);
    }