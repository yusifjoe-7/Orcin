use inkwell::values::{BasicValueEnum, PointerValue};

use crate::Compiler::{code_gen::{Variable::{Variable, VariableType}, master::CodeGenerator}, lexer::tokens::Value, parser::expression::Expr};




impl<'ctx> CodeGenerator<'ctx> {
  pub fn define_var(&mut self, name: String, ast: &Expr) {
    let value = dbg!(self.compile_expr(ast));
    let (ptr, ty) = match value {
       BasicValueEnum::IntValue(v) => {
    let llvm_ty = v.get_type();

    let ptr = self.builder
        .build_alloca(llvm_ty, &name)
        .unwrap();

    let ty = match dbg!(llvm_ty.get_bit_width()) {
        1 => VariableType::Bool,
        32 => VariableType::Int,
        bits => panic!("Unsupported integer type: i{bits}"),
    };

    (ptr, ty)
    }

    BasicValueEnum::FloatValue(v) => {
        let llvm_ty = v.get_type();

        let ptr = self.builder
            .build_alloca(llvm_ty, &name)
            .unwrap();

        (ptr, VariableType::Float)
    }

        BasicValueEnum::PointerValue(_) => {
            panic!("Pointer variables are not supported yet");
        }

        _ => panic!("Unsupported variable type"),
    };

    self.builder.build_store(ptr, value).unwrap();

    self.variables.insert(
        name,
        Variable { ptr, ty },
    );
}
}