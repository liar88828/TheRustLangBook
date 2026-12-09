struct CustomerSmartPointer {
    data: String,
}

impl Drop for CustomerSmartPointer {
    fn drop(&mut self) {
        println!("Dropping CustomerSmartPointer with data `{}`!", self.data)
    }
}

#[test]
fn feature_drop_trait() {
    let c = CustomerSmartPointer {
        data: String::from("my stuff"),
    };
    let d = CustomerSmartPointer {
        data: String::from("other stuff"),
    };
    // c.drop();// cannot execute
    drop(c);
    println!("CustomerSmartPointer created.");
}
