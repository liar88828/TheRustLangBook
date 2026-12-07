use std::{fmt::Display, result};

#[test]
fn feature_test() {
    {
        let r: &i32; // --------------------  'a
        {
            let x = 5; //----------   + 'b
            // r = &x;// dangeling         |
        } //----------------------------   + 
        // print!("r: {}", r);             |
    } //-----------------------------------+  

    {
        {
            let x = 5; //--------------   + 'b
            //                                 |
            let r = &x; // --------'a    |   
            //                          |      |
            print!("r: {}", r); //      |      |
        } //--------------------------- |      + 
    } //---------------------------------------+  

    {
        // &i32         // a reference
        // &'a i32      // a reference wih explicit lifetime
        // &'a mut i32  // a reference with an explicit lifetime
        fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
            if x.len() > y.len() { x } else { y }
        }

        fn longest_2<'a>(x: &'a str, y: &str) -> &'a str {
            x
        }

        let string1 = String::from("abcd");
        let string2 = String::from("xyz"); // when hidden 
        let result;
        {
            // let string2 = String::from("xyz");// is error

            result = longest(string1.as_str(), string2.as_str());
        }
        println!("The longest string is {}", result);
    }
    {
        struct ImportantExcerpt<'a> {
            part: &'a str,
        }

        impl <'a >ImportantExcerpt<'a>{
            fn return_part(&'a self , announcement:&str)->&'a str{
                println!("Attention please: {}",announcement);
                self.part
            }
        }

        fn main_test() {
            let novel = String::from("Call me Ishmael. Some years ago...");
            let first_sentence = novel.split('.').next().expect("Cannot found Data");

            let i = ImportantExcerpt {
                part: first_sentence,
            };
            print!("are : {}", i.part)
        }
        {

            // 1. Each parameter that is a reference gets its own lifetime parameter

            // 2. if there is exactly one input lifetime parameter, that lifetime is 
            //      assignment to all output lifetime parameter

            // 3. if there are multiple input lifetime parameter, but one of them is 
            //      &self or &mut self the lifetime of time is assigned to all output 
            //      lifetime parameter

            fn first_word
            // <'a>
            (s: 
                // &'a str
                 &str) -> 
            // &'a str
            &str {
                let bytes = s.as_bytes();
                for (i, &item) in bytes.iter().enumerate() {
                    if item == b' '
                     {
                        return &s[0..i];
                    }
                }
                &s[..]
            }
        }
        {
            let s:&'static str="I have a static lifetime";
        }
        {
            fn longest_with_an_announcement<'a,T>(
                x:&'a str,
                y:&'a str,
                ann:T,
            )->
            &'a str
            where T:Display
            {
            println!("Announcement! {}",ann);
            
            if x.len()>y.len(){
                x
            }else {
                y
            }
                            
            }

        }
    }
}
