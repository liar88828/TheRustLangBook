use std::collections::HashMap;

use unicode_segmentation::UnicodeSegmentation;

#[test]
fn feature() {
    let a = [1, 2, 3, 4];
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    {
        let mut v1 = vec![1, 2, 3, 4, 5];
        v1.push(6);
        let third = &v[2];
        println!("the third element is {}", third);

        match v1.get(2) {
            Some(third) => println!("the third element is {}", third),
            None => println!("there is not third element"),
        }
    }

    {
        for i in &mut v {
            *i += 50;
        }

        for i in &v {
            println!("{}", i)
        }
    }

    {
        enum SpredSheetCell {
            Int(i32),
            Float(f64),
            Text(String),
        }

        let row = vec![
            SpredSheetCell::Int(3),
            SpredSheetCell::Text(String::from("blue")),
            SpredSheetCell::Float(10.12),
        ];
        match &row[1] {
            SpredSheetCell::Int(i) => println!("{}", i),
            _ => println!("Not a integer!"),
        }
    }

    {
        // String are stored as a collection of UTF-8 encode bytes
        let hello = String::from("Hello");
        let hello = String::from("12345");
    }

    {
        let s1 = String::from("hello, ");
        let s2 = String::from("world!");
        let s3: String = s1 + &s2;
        println!("{s3}");
        println!("{}", s3);
    }

    {
        let hello: String = String::from("Hello");
        // let c: char = hello[0];// error
        let c: char = hello.chars().nth(0).unwrap();

        // Bytes
        for b in hello.bytes() {
            println!("{b}");
        }

        // Scalar values
        for c in hello.chars() {
            println!("{c}")
        }

        // Grapheme cluster
        for g in hello.graphemes(true) {
            println!("{g}")
        }
    }

    {
        println!("-----------------------------");
        let blue = String::from("blue");
        let yellow = String::from("yellow");
        let mut scores = HashMap::new();
        scores.insert(blue, 10);
        scores.insert(yellow, 10);
        println!("{:?}", scores);
        // println!("{blue}"); was move ownership

        let team_name = String::from("blue");
        let score = scores.get(&team_name);
        println!("{:?}", score);

        for (key, value) in &scores {
            println!("{}: {}", key, value)
        }

        println!("-----------------------------");
    }

    {
        let mut scores = HashMap::new();
        scores.insert(String::from("blue"), 10);
        scores.insert(String::from("blue"), 20);

        scores.entry(String::from("Yellow")).or_insert(30);
        scores.entry(String::from("Yellow")).or_insert(40);

        println!("{:?}", scores);
    }
    {
        println!("==================");
        let text = "hello world wonderful world";
        let mut map = HashMap::new();

        //["hello", "world", "wonderful", "world"]
        for word in text.split_whitespace() {
            // when same will push and increment 1 every word when same
            let count = map.entry(word).or_insert(0);
            *count += 1;
        }
        println!("{:?}", map);
        println!("==================");
    }
}
