struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

#[test]
fn feature() {
    let mut user1 = User {
        username: String::from("bogman"),
        email: String::from("bogman@gmail.com"),
        sign_in_count: 123,
        active: true,
    };
    let name = user1.username;
    user1.username = String::from("wallace123");

    let user2 = build_user(String::from("kyle@gamil.com"), String::from("kyle"));
    // let user3 = build_user(String::from("kyle@gamil.com"), String::from("kyle"), ..user);

    // print!("{:?}", user1)

    struct Color(i32, i32, i32);
    struct Point(i32, i32, i32);

    let width1 = 32;
    let height1 = 50;
    let rect1 = (width1, height1);
    let rect2 = Rectangle {
        width: width1,
        height: height1,
    };
    // println!("The are of the reactangle is {} square pixels", area(rect))
    let rect = (width1, height1);
    println!(
        "The are of the reactangle is {} square pixels",
        area1(rect1)
    );
    println!(
        "The are of the reactangle is {} square pixels",
        area2(&rect2)
    );
    println!(
        "The are of the reactangle is {} square pixels",
        rect2.area()
    );
    println!("rect : {:?}", rect2);

    let rect3 = Rectangle {
        width: 23,
        height: 134,
    };

    let rect4 = Rectangle::square(25);

    println!("rect can hold {}", rect2.can_hold(&rect3));
    println!("rect can hold {}", rect3.can_hold(&rect2));
    println!("square {:?}", rect4);
}

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
        // println!("{}",)
    }
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

impl Rectangle {
    fn square(
        // akan menjadi statis method apabila tanpa &self
        size: u32,
    ) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}
fn area2(dimension: &Rectangle) -> u32 {
    dimension.width * dimension.height
}
fn area1(dimension: (u32, u32)) -> u32 {
    dimension.0 * dimension.1
}

fn build_user(email: String, username: String) -> User {
    User {
        email: email,
        username,
        active: true,
        sign_in_count: 1,
    }
}
