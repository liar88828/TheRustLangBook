#[test]
fn feature() {
    #[derive(Debug)]
    enum Language {
        English,
        Spanish,
        Russian,
        Japanese,
    }

    let language = Language::English;

    match language {
        Language::English => println!("Hello world"),
        Language::Spanish => println!("Hola Mundo"),
        Language::Russian => println!("asdasdasdas"),
        // Language::Japanese => println!("12312312"),
        lang => println!("Unsupported Language {:?}", lang),
    }
    println!("----------------------------------------------");
    let authorization_status: Option<&str> = None;
    let is_admin = false;
    let group_id: Result<u8, _> = "34".parse();

    if let Some(status) = authorization_status {
        println!("authorization status : {}", status);
    } else if is_admin {
        println!("Authorization status : admin")
    } else if let Ok(group_id) = group_id {
        if group_id > 30 {
            println!("Authorization status : privileged");
        } else {
            println!("Authorization status : basic");
        }
    } else {
        println!("Authorization status : guest");
    }
    println!("--------------------------------------------");

    let mut stack = Vec::new();

    stack.push(1);
    stack.push(2);
    stack.push(3);

    while let Some(top) = stack.pop() {
        println!("{}", top);
    }
    println!("--------------------------------------------");

    let v = vec!['a', 'b', 'c'];
    for (index, value) in v.iter().enumerate() {
        println!("{} is a index {}", value, index)
    }

    println!("--------------------------------------------");

    let x = 5;
    let (x, y, _) = (1, 2, 3);

    println!("--------------------------------------------");

    let point = (2, 3);
    print_coordinate(&point);

    println!("--------------------------------------------");
    {
        // Irrefutable
        let x = 5;
        // Refutable
        let x: Option<&str> = None;
        if let Some(x) = x {
            println!("{}", x)
        }
    }
    {
        let x: Option<&str> = None;
        // let Some(x) = x;// useless
        // if let x = 5 {
        //     println!("{}", x)
        // }
    }
}

fn print_coordinate(&(x, y): &(i32, i32)) {
    println!("Current location: ({}, {})", x, y);
}
