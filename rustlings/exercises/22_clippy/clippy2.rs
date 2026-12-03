fn main() {
    let mut res = 42;
    let option = Some(12);
    // TODO: Fix the Clippy lint.
    /*for x in option {
        res += x;
    }*/

    // res += option.unwrap_or(0); (not solved)

    // use if let (solved)
    if let Some(x) = option {
        res += x;
    }
    println!("{res}");
}
