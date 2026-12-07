use orcin::parser::parsing::Parser;


#[test]
fn test3() {
    let mut p = Parser::new(String::from("1+2*3-2"));
    

    dbg!(p.expression(0.0));

    
    // assert!(true);
}