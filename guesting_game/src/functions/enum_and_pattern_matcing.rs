enum IpAddkind {
    V4(u8, u8, u8, u8),
    V6(String),
}
struct IpAddr {
    kind: IpAddkind,
    address: String,
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn some_function() {
        println!("Let get Rusty")
    }
}
fn route(i_kind: IpAddkind) {}

#[test]
fn feature() {
    let four = IpAddkind::V4(172, 0, 0, 1);
    let six = IpAddkind::V6;
    let local = IpAddr {
        address: String::from("172.0.0.1"),
        kind: four,
    };

    // enum Option<T> {
    //     Some(T),
    //     None,
    // }

    let some_number = Some(5);
    let some_string = Some("a String");
    // let absent_number: Option<i32> = None;

    let x: i8 = 5;
    // let y: Option<i8> = Some(5);
    let y: Option<i8> = None;
    let sum = x + y.unwrap_or(0);
    value_to_coins(Coin::Quarter(UsState::Alabama));

    println!("-----------------");

    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);

    println!("----------------");

    let some_value = Some(5);
    match some_value {
        Some(5) => println!("three"),
        _ => (),
    }

    if let Some(3) = some_number {
        println!("three");
    }




    
}

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        Some(i) => Some(i + 1),
        // None => None,
        _ => None,
    }
}

#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
    Arizona,
    Arkansas,
    California,
    //...
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_to_coins(coin: Coin) -> u8 {
    fn us_state(us_state: UsState) {
        match us_state {
            UsState::Alabama => println!("Alabama"),
            UsState::Alaska => println!("Alaska"),
            UsState::Arizona => println!("Arizona"),
            UsState::Arkansas => println!("Arkansas"),
            UsState::California => println!("California"),
        }
    }

    match coin {
        Coin::Penny => {
            println!("luckey");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        // Coin::Quarter => 25,
        Coin::Quarter(state) => {
            // us_state(state);
            println!("State quarter from {:?} ", state);
            25
        }
    }
}
