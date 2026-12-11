use core::panic;
use std::fmt;

#[test]
fn feature_advance_type() {
    {
        struct Wrapper(Vec<String>);
        impl fmt::Display for Wrapper {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "[{}]", self.0.join(", "))
            }
        }

        struct Age(u32);
        struct Id(u32);

        let w = Wrapper(vec![String::from("Hello"), String::from("world")]);
        println!("w = {}", w);
    }

    {
        type Kilometer = i32;
        let x: i32 = 5;
        let y: Kilometer = 5;
        println!("x + y = {}", x + y);
    }
    {
        type Thunk = Box<dyn Fn() + Send + 'static>;
        let f: Thunk = Box::new(|| println!("hi"));

        fn takes_long_type(f: Thunk) {}

        // fn return_long_type() -> Thunk {
        // }
    }
    {
        let guest = String::from("");
        let game_in_progress = false;
        while game_in_progress {
            let guess: u32 = match guest.trim().parse() {
                Ok(num) => num,
                Err(_) => continue,
            };
        }
    }
    {
        // impl<T> Option<T> {
        //     pub fn unwrap(self) -> T {
        //         match self {
        //             Some(val) => val,
        //             None => panic!("called `Option::unwrap()` on a `None` value"),
        //         }
        //     }
        // }
    }
    {
        print!("forever ");

        loop {
            print!("and ever ")
        }
    }
    {
        let s1: &str = "Hello there";
        let s2: &str = "How's it going?";

        // fn generic<T: ?Sized>(t: T) {}
    }
}
