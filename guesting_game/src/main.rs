use colored::Colorize;
use rand::RngExt;
use std::{cmp::Ordering, io};

fn guesting_game() {
    println!("Guesting the number!");

    let secret_number = rand::rng().random_range(1..101);
    println!("The secret number is: {}", secret_number);
    loop {
        println!("Please input your guess.");
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please type a number!");
                continue;
            }
        };

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("{}", "Too small!".red()),
            Ordering::Greater => println!("{}", "Too large!".red()),
            Ordering::Equal => {
                println!("{}", "You win!".green());
                break;
            }
        }
        println!("You guessed {}", guess);
    }
}

fn variable() {
    // let mut x = 5;
    let x = 5;
    println!("The value of x is: {}", x);
    // x = 6;
    let x = "six";
    println!("The value of x is: {}", x);

    const SUBSCIBER_COUNT: u32 = 100_000;
}
fn data_type() {
    // integers
    let a = 98_222; // Decimal
    let b = 0xff; // Hex
    let c = 0o77; //Octal
    let d = 0b1111_0000; //Binary
    let e = b'A'; //Byte (u8 only)
    // integer overflow
    let f: u8 = 255;

    // Floating-point numbers

    let f = 2.0;
    let g: f32 = 3.0;

    // addition
    let sum = 5.10;
    // subtraction
    let difference = 95.5 - 4.3;
    // multiplication
    let product = 4 * 30;
    // division
    let quotient = 10.0 / 3.0;
    //remander
    let remainder = 43 % 5;

    // Booleans
    let t = true;
    let f: bool = false;
    // Characters
    let c = 'z';
    let z = 'ℤ';
    let heart_eyed_cat = '😻';
}

fn compound_type() {
    // Compound types
    let tup = ("Let's get Rusty", 100_000);
    let (channel, sub_count) = tup;
    let sub_count = tup.1;

    let error_code = [200, 404, 500];
    let not_found = error_code[1];
    // let x=error_code[3]; // This will cause a panic at runtime because the index is out of bounds

    let byte = [0; 8];
}

fn my_function(x: i32, y: i32) -> i32 {
    println!("Hello, world!");
    println!("The value of x is: {}", x);
    println!("The value of y is: {}", y);
    let sum = x + y;
    // return sum;// bisa
    sum
}
fn test_function() {
    let sum = my_function(11, 22);
    println!("The sum is: {}", sum);
}
fn control_flow() {
    // Control flow
    let number = 5;
    if number < 10 {
        println!("condition was true");
    } else if number < 20 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    let condition = true;
    if condition {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    let mut counter = 0;
    loop {
        counter += 1;
        if counter == 10 {
            println!("Counter is 10, breaking the loop.");
            // break counter;// will return the value counter and exit the loop
            break;
        }
        println!("Print Again");
    }

    let mut number = 3;
    while number != 0 {
        println!("{}!", number);
        number -= 1;
    }
    println!("LIFTOFF!!!");

    let a = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    for element in a.iter() {
        println!("The value is: {}", element);
    }
    println!("new value are: {:?}", a);

    for number in 1..5 {
        println!("The value is: {}", number);
    }

    // Line Comment

    /*
       Block Comment
    */
}

fn main() {
    println!("Hello, world!");
}
