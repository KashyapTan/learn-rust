#![allow(unused)]

#[derive(Debug)]
struct Point {
    x: f32,
    y: f32,
}

struct Point3D(f32, f32, f32);

struct Empty;

#[derive(Debug)]
struct Circle {
    center: Point,
    radius: u32,
}

fn main() {
    let p: Point = Point { x: 1.0, y: 2.0 };
    println!("(x: {}, y: {})", p.x, p.y);

    let p3d: Point3D = Point3D(1.0, 2.0, 3.0);
    println!("Point 3D: ({}, {}, {})", p3d.0, p3d.1, p3d.2);

    let empty: Empty = Empty;

    let circle: Circle = Circle {
        center: Point { x: 1.0, y: 2.0 },
        radius: 1,
    };

    println!("{:?}", circle);

    // Copy fields
    let p0: Point = Point { x: 1.0, y: 2.0 };
    let p1: Point = Point { x: 3.0, ..p0 };

    println!("{:?} | {:?}", p0, p1);

    // Mutate
    let mut p9: Point = Point { x: 0.0, y: 0.0 };
    p9.x += 1.0;
    p9.y += 1.0;

    println!("{:?}", p9)
}
