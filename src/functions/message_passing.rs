use std::{sync::mpsc, thread, time::Duration};

#[test]
fn feature_message_passing() {
    let (tx, rx) = mpsc::channel();

    let tx2 = tx.clone();
    thread::spawn(move || {
        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("the"),
            String::from("thread"),
        ];
        for val in vals {
            tx.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
        // println!("msg is {}", msg)
    });

    // let received = rx.try_recv().unwrap();
    // let received = rx.recv().unwrap();
    // println!("Got: {}", received);

    thread::spawn(move || {
        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("the"),
            String::from("thread"),
        ];
        for val in vals {
            tx2.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
        // println!("msg is {}", msg)
    });
    for receiver in rx {
        println!("Got: {}", receiver);
    }
}
