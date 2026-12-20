fn main() {
    let initial_str = String::from("Hello");
    let appended = append_str(&initial_str);

    println!("{}", return_a_string());
    println!("{}", appended);
    println!("{}", initial_str);
}

fn return_a_string() -> String {
    let s = String::from("Hello world");
    s
}

// Clones string as a new item and then returns it
fn append_str(str: &String) -> String {
    let mut new_str = str.clone();
    new_str.push_str(" world!");
    return new_str;
}
