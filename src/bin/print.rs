#![allow(unused)]

#[derive(Debug)]
struct Lang {
    language: String,
    version: String,
}

fn main() {
    let var = "cool";

    println!("I am so {var}");
    println!("I am so {var} {var}");

    let x = 2;

    println!("{0} x {0} = {1}", x, x * x);

    let lang = Lang {
        language: "Rust".to_string(),
        version: "2.0.0".to_string(),
    };

    println!("{:?}", lang);
    println!("{:#?}", lang);
}
