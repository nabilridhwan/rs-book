use std::{collections::HashMap, fs};

fn main() {
    let contents = fs::read_to_string("src/input.txt").expect("You are my 13th reason");

    let mut frequency: HashMap<u32, u8> = HashMap::new();

    for word in contents.lines() {
        let number: u32 = word.parse().expect("Can't parse as u32");
        let count = frequency.entry(number).or_insert(0);
        *count += 1;
    }

    let freq: Vec<_> = frequency.into_iter().collect();
    println!("Part 1: {:?}", process_top_three(&freq));
    println!("Part 2: {:?}", process_bottom_three(&freq));
}

fn process_top_three(freq: &[(u32, u8)]) -> u32 {
    let mut slots: [Option<(u32, u8)>; 3] = [None; 3];
    for (n, amt) in freq {
        if let Some((_, current_amt)) = slots[0] {
            if *amt > current_amt {
                slots[2] = slots[1];
                slots[1] = slots[0];
                slots[0] = Some((*n, *amt));
                continue;
            }
        } else {
            slots[0] = Some((*n, *amt));
            continue;
        }

        if let Some((_, current_amt)) = slots[1] {
            if *amt > current_amt {
                slots[2] = slots[1];
                slots[1] = Some((*n, *amt));
                continue;
            }
        } else {
            slots[1] = Some((*n, *amt));
            continue;
        }

        if let Some((_, current_amt)) = slots[2] {
            if *amt > current_amt {
                slots[2] = Some((*n, *amt));
                continue;
            }
        } else {
            slots[2] = Some((*n, *amt));
            continue;
        }
    }

    return slots
        .into_iter()
        .fold(1u32, |acc, item| acc * item.unwrap().0);
}

fn process_bottom_three(freq: &[(u32, u8)]) -> u32 {
    let mut slots: [Option<(u32, u8)>; 3] = [None; 3];
    for (n, amt) in freq {
        if let Some((_, current_amt)) = slots[0] {
            if *amt < current_amt {
                slots[2] = slots[1];
                slots[1] = slots[0];
                slots[0] = Some((*n, *amt));
                continue;
            }
        } else {
            slots[0] = Some((*n, *amt));
            continue;
        }

        if let Some((_, current_amt)) = slots[1] {
            if *amt < current_amt {
                slots[2] = slots[1];
                slots[1] = Some((*n, *amt));
                continue;
            }
        } else {
            slots[1] = Some((*n, *amt));
            continue;
        }

        if let Some((_, current_amt)) = slots[2] {
            if *amt < current_amt {
                slots[2] = Some((*n, *amt));
                continue;
            }
        } else {
            slots[2] = Some((*n, *amt));
            continue;
        }
    }

    return slots
        .into_iter()
        .fold(1u32, |acc, item| acc * item.unwrap().0);
}
