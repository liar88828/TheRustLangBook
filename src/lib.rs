// use std::fmt::Result;
//  use on this  in this
use std::io::{
    // self,
    Result as IoResult,
    // Write
};
use std::{env, fmt::*};
use std::{error::Error, fs};
mod another_one;

// # My Crate
//
// `my_crate` is a collection of utility to make performing certain
// calculates more convenient

/// Add one to the number given
///
///# Example
///
///
/// ```
/// let arg = 5;
/// let answer =ny_create::add_one(arg);
///
/// assert_eq!(6, answer);
///
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}

pub use self::kinds::{PrimaryColor, SecondaryColor};
pub use self::utils::mix;

pub mod kinds {
    /// The primary color according to the RYB color model
    pub enum PrimaryColor {
        Red,
        Yellow,
        Blue,
    }
    /// The secondary colors according to the RYB color model
    pub enum SecondaryColor {
        Orange,
        Green,
        Purple,
    }
}

pub mod utils {
    use crate::kinds::{PrimaryColor, SecondaryColor};

    pub fn mix(c1: PrimaryColor, c2: SecondaryColor) -> SecondaryColor {
        //--snip--
        // ACCORDING_END :here
        SecondaryColor::Orange
        //ANCHOR:here
    }
}

pub fn run(config: Config) -> std::result::Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.filename)?;
    // .expect("Some was Wrong");
    // println!("With text:\n{}", contents);

    // for line in search(&config.query, &contents) {
    //     println!("{line}")
    // }
    let result = if config.case_sensitive {
        search(&config.query, &contents)
    } else {
        search_case_insensitive(&config.query, &contents)
    };

    for line in result {
        println!("{line}")
    }

    Ok(())
}

pub struct Config {
    pub query: String,
    pub filename: String,
    pub case_sensitive: bool,
}

impl Config {
    pub fn new(mut args: env::Args) -> std::result::Result<Config, &'static str> {
        args.next();

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file name"),
        };

        let filename = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file name"),
        };

        let case_sensitive = env::var("CASE_INSENSITIVE").is_err();

        Ok(Config {
            query,
            filename,
            case_sensitive,
        })
    }
}

// pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
//     let mut results = Vec::new();

//     for line in contents.lines() {
//         if line.contains(query) {
//             results.push(line);
//         }
//     }
//     results
// }

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    let mut result = Vec::new();
    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            result.push(line);
        }
    }
    result
}

#[cfg(test)]
mod tests_config {
    use crate::{search, search_case_insensitive};

    #[test]
    fn one_result() {
        let query = "duct";
        let contents = "Rust:\nSafe, fast, production.\nPick three.";

        assert_eq!(vec!["Safe, fast, production."], search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "Rust:\nSafe, fast, production.\nPick three.\nTrust me.";

        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive(query, contents)
        );
    }
}

// pub mod front_of_house;
pub fn function1() -> Result {
    another_one::another_one();
    Ok(())
}

pub fn add_two(value: i32) -> i32 {
    value + 2
}

fn fucntion2() -> IoResult<()> {
    Ok(())
}

// mod front_of_house {

//     pub mod hosting {
//         pub fn add_to_waitlist() {}
//         fn seat_at_table() {}
//     }

//     mod serving {
//         fn take_order() {}
//         fn serve_order() {}
//         fn take_payment() {}
//     }
// }

fn serve_order() {}

mod back_to_house {
    fn fix_incorrect_order() {
        cook_order();
        super::serve_order();
    }
    fn cook_order() {}

    pub struct Breakfast {
        pub toast: String,
        pub seasonal_fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from("peaches"),
            }
        }
    }
    pub enum Appetizer {
        Soup,  // not need pub
        Salad, // not need pub
    }
}

pub fn eat_at_restaurat() {
    // let order1 = back_to_house::Appetizer::Soup;
    // let order2 = back_to_house::Appetizer::Salad;
}

pub fn eat_at_restaurant_2() {
    let mut meal = back_to_house::Breakfast::summer("Test");
    // let mut meal2 = back_to_house::Breakfast {
    //     toast: String::from("Wheat"),
    //     seasonal_fruit: String::from("peaches"),
    // };
    meal.toast = String::from("Wheat");
}
