use std::{
    rc::Rc,
    sync::{Arc, Mutex},
    thread,
};

#[test]
fn feature_sharing_state() {
    let m = Mutex::new(5);

    {
        // let mut num = m.lock().unwrap();
        // println!("m = {:?}", m);

        // *num = 6;
    }
    // println!("m = {:?}", m);

    {
        let counter = Arc::new(Mutex::new(0));
        let mut handlers = vec![];

        for _ in 0..10 {
            let counter = Arc::clone(&counter);
            let handle = thread::spawn(move || {
                let mut num = counter.lock().unwrap();
                *num += 1;
            });
            handlers.push(handle);
        }

        for handle in handlers {
            handle.join().unwrap();
        }

        println!("Result: {} ", *counter.lock().unwrap())
    }
}
