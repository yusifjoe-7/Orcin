use inkwell::{
    FloatPredicate, IntPredicate, builder::Builder, context::Context, module::Module, values::{BasicValueEnum, FloatValue, IntValue},
};

use crate::Compiler::{lexer::tokens::{Operation, Value}, parser::expression::Expr};

pub struct CodeGenerator<'ctx> {
    context: &'ctx Context,
    module: Module<'ctx>,
    builder: Builder<'ctx>
}


impl<'ctx> CodeGenerator<'ctx> {
    pub fn new(context: &'ctx Context, module_name: &str) -> Self {
        Self {
            context,
            module: context.create_module(module_name),
            builder: context.create_builder(),
        }
    }

    fn hundle_bin_int(&self, l:IntValue<'ctx>, r:IntValue<'ctx>, op:&Operation) -> BasicValueEnum<'ctx>{
        dbg!(l, r, op);
        match op {
                    Operation::Plus => {
                        self.builder
                            .build_int_add(l, r, "add")
                            .unwrap()
                            .into()
                    }

                    Operation::Minus => {
                        self.builder
                            .build_int_sub(l, r, "sub")
                            .unwrap()
                            .into()
                    }

                    Operation::Star => {
                        self.builder
                            .build_int_mul(l, r, "mul")
                            .unwrap()
                            .into()
                    },

                    Operation::Slash => {
                        self.builder
                            .build_int_signed_div(l, r, "div")
                            .unwrap()
                            .into()
                    },
                   t => unreachable!("you reached unreachable op {:?}", t)
                }
    }


    fn handle_bin_float(
    &self,
    l: FloatValue<'ctx>,
    r: FloatValue<'ctx>,
    op: &Operation,
) -> BasicValueEnum<'ctx> {
    match op {
        Operation::Plus => {
            self.builder
                .build_float_add(l, r, "add")
                .unwrap()
                .into()
        }

        Operation::Minus => {
            self.builder
                .build_float_sub(l, r, "sub")
                .unwrap()
                .into()
        }

        Operation::Star => {
            self.builder
                .build_float_mul(l, r, "mul")
                .unwrap()
                .into()
        }

        Operation::Slash => {
            self.builder
                .build_float_div(l, r, "div")
                .unwrap()
                .into()
        }

        t => unreachable!("you reached unreachable op {:?}", t),
    }
}

fn handle_cmp_int(
    &self,
    l: IntValue<'ctx>,
    r: IntValue<'ctx>,
    op: &Operation,
) -> BasicValueEnum<'ctx> {
    let predicate = match op {
        Operation::DouEqual => IntPredicate::EQ,
        Operation::NotEqual => IntPredicate::NE,
        Operation::LessEqual => IntPredicate::SLE,
        Operation::MoreEqual => IntPredicate::SGE,
        Operation::Less => IntPredicate::SLT,
        Operation::More => IntPredicate::SGT,
        t => unreachable!("you reached unreachable op {:?}", t),
    };

    self.builder
        .build_int_compare(predicate, l, r, "cmp")
        .unwrap()
        .into()
}



    fn handle_cmp_float(
        &self,
        l: FloatValue<'ctx>,
        r: FloatValue<'ctx>,
        op: &Operation,
    ) -> BasicValueEnum<'ctx> {
        let predicate = match op {
            Operation::DouEqual => FloatPredicate::OEQ,
            Operation::NotEqual => FloatPredicate::ONE,
            Operation::LessEqual => FloatPredicate::OLE,
            Operation::MoreEqual => FloatPredicate::OGE,
            Operation::Less => FloatPredicate::OLT,
            Operation::More => FloatPredicate::OGT,
            t => unreachable!("you reached unreachable op {:?}", t),
        };

        self.builder
            .build_float_compare(predicate, l, r, "cmp")
            .unwrap()
            .into()
    }

    pub fn compile(&self, ast: &Expr) -> BasicValueEnum<'ctx> {
        let i32_type = self.context.i32_type();
        let fn_type = i32_type.fn_type(&[], false);
        let function = self.module.add_function("main", fn_type, None);
        let entry = self.context.append_basic_block(function, "entry");
        self.builder.position_at_end(entry);

        let value = self.compile_expr(ast);

        self.builder.build_return(Some(&value)).unwrap();
        value
    }


    pub fn compile_expr(&self, expr:&Expr) -> BasicValueEnum<'ctx>{
        
        match expr {
            Expr::Atom(value) => {
                match value {
                    Value::Float(f) => {
                        self.context
                    .f64_type()
                    .const_float(*f)
                    .into()
                    }
                    Value::Int(i) =>{
                        self.context
                    .i32_type()
                    .const_int(*i as u64, true)
                    .into()
                    },
                    Value::Bool(b) =>{
                        self.context
                    .bool_type()
                    .const_int(*b as u64, true)
                    .into()
                    },

                    t => unreachable!("you reached unreachable value {:?}", t)
                }
                
            }

            Expr::Binary {
                left,
                op,
                right,
            } => {
                let left = self.compile_expr(left);
                let right = self.compile_expr(right);

                match (left, right) {
                    (BasicValueEnum::IntValue(l), BasicValueEnum::IntValue(r)) => {
                        if(*op as u8 >= 7 && *op as u8 <= 12){
                            self.handle_cmp_int(l, r, op)
                        }else{
                            self.hundle_bin_int(l, r, op)
                        }
                    }

                    (BasicValueEnum::FloatValue(l), BasicValueEnum::FloatValue(r)) => {
                        if(*op as u8 >= 7 && *op as u8 <= 12){
                            self.handle_cmp_float(l, r, op)
                        }else{
                            self.handle_bin_float(l, r, op)
                        }
                    },

                    t=> {
                        unreachable!("unreachable BasicValueEnum: {:?}", t);
                    }
                }

                
                

                
            }
        }

    }
}