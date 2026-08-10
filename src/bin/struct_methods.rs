#![allow(unused)]

#[derive(Debug)]
struct Point {
    x: f32,
    y: f32,
}

impl Point {
    // Associated functions
    fn zero() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    // Methods
    fn update(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn dist_from_origin(&self) -> f32 {
        return (self.x * self.x + self.y * self.y).sqrt();
    }
}

fn main() {
    let mut p: Point = Point::zero();
    println!("Init: {:?}", p);

    p.update(2.0, 1.0);
    println!("Update: {:?}", p);

    let d: f32 = p.dist_from_origin();
    println!("{:?}", d);



}
