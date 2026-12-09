use guesting_game::mix;
use guesting_game::{PrimaryColor, SecondaryColor};

#[test]
fn feature_hello() {
    // println!("hello world")

    let red = PrimaryColor::Red;
    let orange = SecondaryColor::Orange;
    mix(red, orange);
}
