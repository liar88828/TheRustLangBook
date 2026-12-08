use std::{env, error::Error, fs, process};

pub fn main_cli() {
    let args: Vec<String> = env::args().collect();
    let config = Config::new(&args).unwrap_or_else(|err| {
        println!("problem parsing argument: {}", err);
        process::exit(1)
    });

    // let query = &args[1];
    // let filename = &args[2];
    // println!("{:?}", args);

    println!("Searching for {}", config.query);
    println!("In file {}", config.filename);

    if let Err(e) = run(config) {
        println!("Application Error :{}", e);
        process::exit(1)
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.filename)?;
    // .expect("Some was Wrong");
    println!("With text:\n{}", contents);
    Ok(())
}
struct Config {
    query: String,
    filename: String,
}

impl Config {
    fn new(args: &[String]) -> Result<Config, &str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let query = args[1].clone();
        let filename = args[2].clone();

        Ok(Config { query, filename })
    }
}
#[test]
fn feature_test() {
    main_cli();
}
