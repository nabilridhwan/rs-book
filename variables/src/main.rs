fn main() {
    u32_panic();
}

/**
 * This function demonstrates the use of u32 values and how they can panic when they go out of bounds.
 */
fn u32_panic() {
    let mut item: u32 = 5;
    item -= 6;
    println!("The value of item is: {}", item);
}
