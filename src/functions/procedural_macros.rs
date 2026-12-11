#[test]
fn feature_procedural_macro() {}
/*
#[some_attribute]
    pub fn some_macro(input: TokenStream) -> TokenStream {
        // ...
    }
*/
pub trait HelloMacro {
    fn hello_macro();
}

// #[proc_macro_derive(HelloMacro)]
// pub fn hello_macro_derive(input:TokenStream)->TokenStream{
//     let ast =syn
// }

/*

    #[route(Get, "/")]
    fn index() {}

    #[proc_macro_attribute]
    pub fn route(attr: TokenStream,// GET ,"/"
     item: TokenStream// fn index
     ) -> TokenStream {}

*/

/*
let sql=sql!(Select * FROM post WHERE id=1);

#[proc_macro]
pub fn sql(input:TokenStream)->TokenStream{

}
*/
