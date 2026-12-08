// use std::{env, error::Error, fs, process};
use guesting_game::{Config, run};
use std::{env, process};

pub fn main_cli() {
    let args: Vec<String> = env::args().collect();
    let config = Config::new(&args).unwrap_or_else(|err| {
        eprintln!("problem parsing argument: {}", err);
        process::exit(1)
    });

    // let query = &args[1];
    // let filename = &args[2];
    // println!("{:?}", args);

    println!("Searching for {}", config.query);
    println!("In file {}", config.filename);

    if let Err(e) = run(config) {
        eprintln!("Application Error :{}", e);
        process::exit(1)
    }
}

#[test]
fn feature_test() {
    main_cli();
}
