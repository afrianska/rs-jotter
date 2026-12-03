// move block macro_rules! to the top main fn. (solved) "where you define and where you use it, it's matter in macros"
macro_rules! my_macro {
    () => {
        println!("Check out my macro!");
    };
}

fn main() {
    my_macro!();
}

// TODO: Fix the compiler error by moving the whole definition of this macro.
/*
macro_rules! my_macro {
    () => {
        println!("Check out my macro!");
    };
}
*/
