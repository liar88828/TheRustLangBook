#[test]
fn feature() {
    {
        let number_list = vec![12, 213, 3, 43, 5, 4];
        // let largest = get_largest_num(number_list);
        let largest = get_largest_generic(number_list);
        println!("The largest number is {} ", largest);

        let char_list = vec!['y', 'g', 'j', 'd', 'r', 'b', 'q'];
        // let largest = get_largest_char(char_list);
        let largest = get_largest_generic(char_list);
        println!("The largest number is {} ", largest);
    }

    {
        struct Point<T, U> {
            // x: i32,
            // y: i32,
            x: T,
            y: U,
        }
        let p1 = Point { x: 5, y: 6 };
        let p1 = Point { x: 5.34, y: 6.1 };
        let p1 = Point { x: 5.34, y: 6 };
    }

    {
        enum Option<T> {
            Some(T),
            None,
        }

        enum Result<T, E> {
            Ok(T),
            Err(E),
        }

        let integer = Option::Some(5);
        let float = Option::Some(5.0);
        
    }

    {
        struct Point<T> {
            x: T,
            y: T,
        }

        impl<U> Point<U> {
            fn x(&self) -> &U {
                &self.x
            }
        }

        impl Point<f64> {
            fn y(&self) -> f64 {
                self.y
            }
        }

        let p1 = Point { x: 4, y: 1 };
        p1.y;
        p1.x;
        // p1.y(); error karena data sekarang i32
        p1.x();
    }

    {
        struct Point<T, U> {
            x: T,
            y: U,
        }

        impl<T, U> Point<T, U> {
            fn mix_up<V, W>(self, order: Point<V, W>) -> Point<T, W> {
                Point {
                    x: self.x,
                    y: order.y,
                }
            }
        }
        let p1 = Point { x: 4, y: 1.12 };
        let p2 = Point { x: "Hello", y: 'c' };
        let p3 = p1.mix_up(p2);
        println!("p3.x = {}, p3.y = {}", p3.x, p3.y);
    }
}

fn get_largest_generic<T: PartialOrd + Copy>(number_list: Vec<T>) -> T {
    let mut largest = number_list[0];
    for number in number_list {
        if number > largest {
            largest = number
        }
    }
    largest
}

fn get_largest_num(number_list: Vec<i32>) -> i32 {
    let mut largest = number_list[0];
    for number in number_list {
        if number > largest {
            largest = number
        }
    }
    largest
}

fn get_largest_char(number_list: Vec<char>) -> char {
    let mut largest = number_list[0];
    for number in number_list {
        if number > largest {
            largest = number
        }
    }
    largest
}
