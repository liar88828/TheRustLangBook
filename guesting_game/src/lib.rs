// use std::fmt::Result;
//  use on this  in this

use std::fmt::*;
use std::io::{
    // self,
    Result as IoResult,
    // Write
};
mod another_one;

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
