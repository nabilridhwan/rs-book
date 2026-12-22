fn main() {
    let string1 = String::from("abcd");
    let string2 = String::from("xyz");

    let vec1 = vec!["Str", "Wow"];
    let vec2 = vec!["Str"];

    println!(
        "The longest item between \"{:?}\" and \"{:?}\" is {:?}",
        vec1,
        vec2,
        longest(&vec1, &vec2)
    );
}

trait HasLen {
    fn len(&self) -> usize;
}

impl HasLen for String {
    fn len(&self) -> usize {
        self.len()
    }
}

impl HasLen for Vec<&str> {
    fn len(&self) -> usize {
        self.len()
    }
}

fn longest<'a, T>(cmp1: &'a T, cmp2: &'a T) -> &'a T
where
    T: HasLen,
{
    if cmp1.len() > cmp2.len() { cmp1 } else { cmp2 }
}
