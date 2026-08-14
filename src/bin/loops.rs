#![allow(unused)]

fn main() {
    // loop
    let mut i = 0;
    loop {
        println!("Loop {i}");
        if i == 5 {
            break;
        }
        i += 1;
    }

    // while loops
    let mut i = 0;

    while i < 3 {
        println!("while {i}");
        i += 1;
    }

    // for loops

    for i in 0..=5 {
        println!("for loop {i}");
    }

    // loop array

    let arr = [1, 2, 3];

    for a in arr {
        println!("array element = {a}")
    }

    // usize and range

    let arraylen: usize = arr.len();

    for i in 0..arraylen {
        println!("arr element: {}", arr[i]);
    }

    // loop vectors

    let v = vec![1, 2, 3];

    // need to use .iter if you want to do for each more than once bevause of ownership transfer
    for vec in v.iter() {
        println!("Vector: {vec}");
    }
    for vec in v.iter() {
        println!("Vector: {vec}");
    }

    // labels for loops with 'loop_name
    'outer: for i in 0..5 {
        'inner: for j in 0..5 {
            println!("I: {i}, J: {j}");

            if i == 1 && j == 2 {
                break 'outer;
            }
        }
    }
}
