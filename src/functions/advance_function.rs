fn add_one(x: i32) -> i32 {
    x + 1
}

// fn do_twice(f: fn(i32) -> i32, arg: i32) -> i32 {
//     f(arg) + f(arg)
// }

fn do_twice<T>(f: T, arg: i32) -> i32
where
    T: Fn(i32) -> i32,
{
    f(arg) + f(arg)
}
#[test]
fn feature_advance_fn() {
    {
        let answer = do_twice(|x: i32| x + 1, 5);
        println!("The answer is : {}", answer);
        let answer = do_twice(add_one, 5);
        println!("The answer is : {}", answer);
    }
    {
        let list_of_numbers = vec![1, 2, 3];
        let list_of_strings: Vec<String> = list_of_numbers
            .iter()
            // .map(|i| i.to_string())
            .map(ToString::to_string)
            .collect();

        println!("{:?}", list_of_strings);
    }
    {
        enum Status {
            Value(u32),
            Stop,
        }
        let list_of_statues: Vec<Status> = (0u32..20).map(Status::Value).collect();
    }

    {
        fn main_test() {}

        // fn return_closure_1() -> impl Fn(i32) -> i32 {
        //     |x| x + 1
        // }

        fn return_closure(a: i32) -> Box<dyn Fn(i32) -> i32> {
            if a > 0 {
                Box::new(move |b| a + b)
            } else {
                Box::new(move |b| a - b)
            }
        }
    }
}
