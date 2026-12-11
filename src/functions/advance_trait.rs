mod example1 {
    pub trait Iterator {
        type Item;
        fn next(&mut self) -> Option<Self::Item>;
    }

    struct Counter {}

    impl Iterator for Counter {
        type Item = u32;

        fn next(&mut self) -> Option<Self::Item> {
            Some(0)
        }
    }
    // impl Iterator for Counter {
    //     type Item = u16;//error

    //     fn next(&mut self) -> Option<Self::Item> {
    //         Some(0)
    //     }
    // }
}
mod example2 {
    pub trait Iterator<T> {
        fn next(&mut self) -> Option<T>;
    }
    struct Counter {}

    impl Iterator<u32> for Counter {
        fn next(&mut self) -> Option<u32> {
            Some(0)
        }
    }
    impl Iterator<u16> for Counter {
        fn next(&mut self) -> Option<u16> {
            Some(0)
        }
    }
}

#[derive(Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}
use core::fmt;
use std::{iter::Skip, ops::Add};

// trait Add<Rhs = Self> {
//     type Output;
//     fn add(self, rhs: Rhs) -> Self::Output;
// }

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

struct Millimeters(u32);
struct Meters(u32);

impl Add<Meters> for Millimeters {
    type Output = Millimeters;
    fn add(self, other: Meters) -> Millimeters {
        Millimeters(self.0 + (other.0 * 1000))
    }
}

#[test]
fn feature_test_trait() {
    assert_eq!(
        Point { x: 1, y: 0 } + Point { x: 2, y: 3 },
        Point { x: 3, y: 3 }
    );

    {
        trait Pilot {
            fn fly(&self);
        }

        trait Wizard {
            fn fly(&self);
        }

        struct Human;

        impl Human {
            fn fly(&self) {
                println!("*waving arms furiously*")
            }
        }

        impl Pilot for Human {
            fn fly(&self) {
                println!("This is your captain speaking.")
            }
        }

        impl Wizard for Human {
            fn fly(&self) {
                println!("Up!");
            }
        }
        // ----------------
        let person = Human;
        Pilot::fly(&person);
        Wizard::fly(&person);
        person.fly();
    }

    {
        trait Pilot {
            fn fly();
        }

        trait Wizard {
            fn fly();
        }

        struct Human;

        impl Human {
            fn fly() {
                println!("*waving arms furiously*")
            }
        }

        impl Pilot for Human {
            fn fly() {
                println!("This is your captain speaking.")
            }
        }

        impl Wizard for Human {
            fn fly() {
                println!("Up!");
            }
        }
        // ----------------
        let person = Human::fly();
        let person = <Human as Wizard>::fly();
        let person = <Human as Pilot>::fly();
    }
    {
        trait OutlinePrint: fmt::Display {
            fn outline_print(&self) {
                let output = self.to_string();
                let len = output.len();
                println!("{}", "*".repeat(len + 4));
                println!("*{}*", " ".repeat(len + 2));
                println!("* {} *", output);
                println!("*{}*", " ".repeat(len + 2));
                println!("{}", "*".repeat(len + 4));
            }
        }

        struct Point {
            x: i32,
            y: i32,
        }

        impl OutlinePrint for Point {}

        impl fmt::Display for Point {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "({}, {})", self.x, self.y)
            }
        }
    }
    {
        struct Wrapper(Vec<String>);
        impl fmt::Display for Wrapper {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "[{}]", self.0.join(", "))
            }
        }

        let w = Wrapper(vec![String::from("Hello"), String::from("world")]);
        println!("w = {}", w);
    }
}
