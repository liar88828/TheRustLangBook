use std::fmt::{Debug, Display, format};

pub struct NewsArticle {
    pub author: String,
    pub headline: String,
    pub content: String,
}

pub struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

pub struct EmptyData {
    pub name: String,
}

pub trait Summary {
    fn summarizer_author(&self) -> String;

    fn summarize(&self) -> String {
        String::from("(Read more...)")
    }
}

impl Summary for NewsArticle {
    fn summarizer_author(&self) -> String {
        format!("@{}", self.author)
    }

    fn summarize(&self) -> String {
        format!("{} {}", self.headline, self.content)
    }
}

impl Summary for Tweet {
    fn summarizer_author(&self) -> String {
        format!("@{}", self.username)
    }

    fn summarize(&self) -> String {
        format!("{} {}", self.username, self.content)
    }
}

impl Summary for EmptyData {
    fn summarizer_author(&self) -> String {
        format!("@{}", self.name)
    }
}

// pub fn notify(item: &impl Summary+Display) {
//     println!("Breaking news! {}", item.summarize())
// }

pub fn notify<T: Summary + Display>(item1: &T, item2: &T) {
    println!("Breaking news! {}", item1.summarize())
}

// Trait Bounds
fn some_function<T: Display + Clone, U: Clone + Debug>(t: &T, u: &U) -> i32 {
    1
}

// Where Clause
fn some_function2<T, U>(t: &T, u: &U) -> i32
where
    T: Display + Clone,
    U: Clone + Debug,
{
    1
}

fn returns_summarizable() -> impl Summary {
    Tweet {
        username: String::from("horse_ebook"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    }
}

fn returns_sumarizables2(switch: bool)
// -> impl Summary
{
    if switch {
        NewsArticle {
            author: String::from("Jhon Doe"),
            headline: String::from("The sky is Falling!"),
            content: String::from("The Sky is not actually falling"),
        };
    } else {
        Tweet {
            username: String::from("@jonedoe"),
            content: String::from("Hello World"),
            reply: false,
            retweet: false,
        };
    }
}

struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {} ", self.x);
        } else {
            println!("The largest member is y = {} ", self.y)
        }
    }
}

// impl<T: Display> ToString for T {

// }

#[test]
fn feature_test() {
    returns_summarizable().summarize();
    let tweet: Tweet = Tweet {
        username: String::from("@jonedoe"),
        content: String::from("Hello World"),
        reply: false,
        retweet: false,
    };
    let article = NewsArticle {
        author: String::from("Jhon Doe"),
        headline: String::from("The sky is Falling!"),
        content: String::from("The Sky is not actually falling"),
    };
    let emptyData = EmptyData {
        name: String::from("Jane Doe"),
    };

    println!("Tweet summary: {}", tweet.summarize());
    println!("Article summary: {}", article.summarize());
    println!("message are : {}", emptyData.summarize());
    println!("default are : {}", emptyData.summarizer_author());
}
