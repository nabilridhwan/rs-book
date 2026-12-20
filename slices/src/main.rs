fn main() {
    let mut v: Vec<String> = vec![String::from("Hello")];
    v.push(String::from("world"));
    v.push(String::from("world"));

    let res = find_contains(&v, String::from("world"));

    for item in res {
        println!("{}", item)
    }
}

fn find_contains(haystack: &[String], needle: String) -> Vec<&String> {
    let mut vec: Vec<&String> = vec![];
    for item in haystack {
        if item.to_lowercase() == needle.to_lowercase() {
            vec.push(item);
        }
    }

    return vec;
}
