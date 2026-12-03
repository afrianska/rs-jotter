// TODO: Fix the compiler error without taking the macro definition out of this
// module.
mod macros {
    #[macro_export] // add this line (solved)
    macro_rules! my_macro {
        () => {
            println!("Check out my macro!");
        };
    }
}

fn main() {
    my_macro!();
}
