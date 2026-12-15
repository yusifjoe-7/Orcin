use inkwell::values::PointerValue;

pub struct Variable<'ctx> {
    pub ptr: PointerValue<'ctx>,
    pub ty: VariableType,
}

pub enum VariableType {
    Int,
    Float,
    Bool,
}