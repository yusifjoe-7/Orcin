use orcin::compiler::parser::parsing::Parser;


#[test]
fn test3() {
    let p = Parser::new(String::from("1+2+3+2"));
    p.expretion();
    // assert!(true);
}