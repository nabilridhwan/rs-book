fn main() {
    // 3x3 2d array
    let two_d_array = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];

    let target = 5;

    for number in (1..=3).rev() {
        println!("{}", number)
    }

    // Goes through the 2d array to find the coordinates of the target value
    let coords: Option<[usize; 2]> = find_coords(&two_d_array, &target);

    match coords {
        Some([x, y]) => println!("Found {} at coordinates: ({}, {})", target, x, y),
        None => println!("Value {} not found in the array.", target),
    }

    println!("{}", fibonacci(10));
}

fn fibonacci(n: u32) -> u32 {
    if n <= 1 {
        return n;
    }

    return fibonacci(n - 1) + fibonacci(n - 2);
}

fn find_coords(array: &[[i32; 3]; 3], target: &i32) -> Option<[usize; 2]> {
    'y: loop {
        for (y, row) in array.iter().enumerate() {
            for (x, element) in row.iter().enumerate() {
                if *element == *target {
                    break 'y Some([x, y]);
                }
            }
        }

        break 'y None;
    }
}
