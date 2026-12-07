use std::{
    error::Error,
    f32::consts::E,
    fs::{self, File},
    io::{self, ErrorKind, Read},
    net::IpAddr,
};

#[test]
fn feature() {
    // panic!("crash and burm");
    // a();
    // enum Result<T, E> {
    //     Ok(T),
    //     Err(E),
    // }

    {
        let data = match File::open("hello.txt") {
            Ok(file) => file,
            // Err(error) => panic!("Problem opening the file: {:?}", error),
            Err(error) => match error.kind() {
                ErrorKind::NotFound => match File::create("hello.txt") {
                    Ok(fc) => fc,
                    Err(e) => panic!("problem create the file {:?}", e),
                },
                other_error => {
                    panic!("Problem opening file {:?}", other_error)
                }
            },
        };
    }

    {
        let data = File::open("hello.txt").unwrap_or_else(|error| {
            if error.kind() == ErrorKind::NotFound {
                File::create("hello.txt").unwrap_or_else(|error| {
                    panic!("problem create the file {:?}", error);
                })
            } else {
                panic!("Problem opening the file : {:?}", error)
            }
        });
    }

    let f = File::open("hello.txt").expect("Failed to open hello.txt");

    let home: IpAddr = "127.0.0.1".parse().unwrap();
}

fn main1() -> Result<(), Box<dyn Error>> {
    let f = File::open("hello.txt")?;
    Ok(())
}

fn read_username_from_file() -> Result<String, io::Error> {
    // let f = File::open("hello.txt");
    // let mut f = match f {
    //     Ok(file) => file,
    //     Err(e) => return Err(e), // must be use return when enum
    // };

    // let mut s = String::new();
    // let datax = match f.read_to_string(&mut s) {
    //     Ok(_) => Ok(s),
    //     Err(e) => Err(e),
    // };
    // datax

    // let mut f = File::open("hello.txt")?; // short version
    // let mut s = String::new();
    // f.read_to_string(&mut s)?;
    // Ok(s)

    fs::read_to_string("hello.txt")
}
fn a() {
    b()
}
fn b() {
    c(22);
}

fn c(num: i32) {
    if num == 22 {
        panic!("Dont pass in 22");
    }
}
