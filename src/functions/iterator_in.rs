use std::{env, process};

use guesting_game::{Config, run};

#[test]
fn feature_iterator_in() {
    let config = Config::new(env::args()).unwrap_or_else(|err| {
        eprintln!("problem {}", err);
        process::exit(1);
    });

    if let Err(e) = run(config) {
        eprintln!("Application error: {}", e);
        process::exit(1);
    }
}
