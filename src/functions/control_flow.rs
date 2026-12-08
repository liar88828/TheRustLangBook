//! Contoh percabangan, loop, while, dan for.

pub fn control_flow() {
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

#[cfg(test)]
mod tests {
    use super::control_flow;

    #[test]
    fn menjalankan_contoh_kontrol_alur() {
        control_flow();
        println!("Percabangan dan perulangan selesai dijalankan.");
    }
}
