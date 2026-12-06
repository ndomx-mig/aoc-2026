use crate::utils::{to_base};

#[derive(Debug, Clone, Copy)]
pub enum Operation {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

impl Operation {
    pub fn apply(&self, arg: u32) -> u32 {
        match self {
            Operation::Append(x) => (10 * arg) + x,
            Operation::Multiply(x) => x * arg,
            Operation::Divide(x) => arg / x,
            Operation::Replace(from, to) => {
                let from_c = char::from_digit(*from, 10).unwrap();
                arg.to_string()
                    .replace(from_c, &to.to_string())
                    .parse()
                    .unwrap_or(0)
            }
            Operation::Oct => to_base(arg, 8, 0).parse().unwrap_or(0),
            Operation::Bksp => arg / 10,
        }
    }
}
