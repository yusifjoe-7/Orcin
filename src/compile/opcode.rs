
#[repr(u8)]
pub enum Opcode {

    Constant,

    Add,
    Sub,
    Multiply,
    Divide,

    DouEqualCmp,
    NotEqualCmp,
    LessEqualCmp,
    MoreEqualCmp,
    LessCmp,
    MoreCmp,

    Return
}