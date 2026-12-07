pub fn prints_and_return_10(a: i32) -> i32 {
    println!("I got the value {}", a);
    10
}
pub fn add_two(a: i32) -> i32 {
    a + 2
}

pub fn add_two_2(a: i32) -> i32 {
    internal_adder(a, 2)
}

pub fn internal_adder(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests_x {
    use super::*;

    #[test]
    fn internal() {
        assert_eq!(4, internal_adder(2, 2))
    }

    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4)
    }

    #[test]
    #[ignore = "i dont know"]
    fn expensive_test() {
        assert_eq!(2 + 2, 4)
    }

    #[test]
    fn add_two_and_two() {
        assert_eq!(4, add_two(2))
    }

    #[test]
    fn add_three_and_two() {
        assert_eq!(5, add_two(3))
    }

    #[test]
    fn one_hundred() {
        assert_eq!(102, add_two(100))
    }

    #[test]
    fn this_test_will_pass() {
        let value = prints_and_return_10(4);
        assert_eq!(10, value);
    }
    #[test]
    fn this_test_will_fail() {
        let value = prints_and_return_10(8);
        assert_ne!(5, value);
    }
}
