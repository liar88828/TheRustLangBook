use std::ops::Deref;

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        // -> &Self::Target
        &self.0
    }
}

#[test]
fn feature_deref() {
    let x = 5;
    // let y = Box::new(x);
    let y = MyBox::new(x);

    assert_eq!(5, x);
    // assert_eq!(5, y);
    // assert_eq!(5, *y);
    assert_eq!(5, *(y.deref()));

    // ----------------
    let m = MyBox::new(String::from("Rust"));
    hello(&m);
    // &MyBox<String> -> &String -> &str
    hello(&(*m)[..]);
    //  DeferMut
}
fn hello(name: &str) {
    println!("Hello, {}!", name)
}
