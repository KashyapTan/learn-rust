#![allow(unused)]

#[derive(Debug, PartialEq)]
enum Color {
    Red,
    Green,
    Blue,
    RGBA(u8, u8, u8, f32),
    HEX(String),
    HSL { h: u8, s: u8, l: u8 },
}

fn main() {
    let color: Color = Color::Red;
    let color: Color = Color::Green;
    let color: Color = Color::Blue;
    let color: Color = Color::RGBA(0, 0, 225, 0.5);
    let color: Color = Color::HEX("ffffff".to_string());
    let color: Color = Color::HSL { h: 0, s: 1, l: 200 };

    println!("{:?}", color);

    println!("{}", Color::Red == Color::Blue);
    println!("{}", Color::Red == Color::Red);

    let x: Option<i32> = None;
    let y: Option<i32> = Some(-11);

    println!("{:?}", x);
    println!("{:?}", y);

    let res: Result<i32, String> = Ok(5);
    let res: Result<i32, String> = Err("div by 0".to_string());

    println!("Result: {:?}", res);
}
