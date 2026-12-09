use std::{thread, time::Duration};

#[test]
fn feature_thread() {
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {} from the spawn thread!", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    handle.join().unwrap();

    for i in 1..5 {
        println!("hi number {} from the main thread!", i);
        thread::sleep(Duration::from_millis(1));
    }
    println!("-----------------");

    let v = vec![1, 2, 3, 4];

    let handle = thread::spawn(move || {
        println!("here's a vector: {:?}", v);
    });

    // drop(v);

    handle.join().unwrap();
}
