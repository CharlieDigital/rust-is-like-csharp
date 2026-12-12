// Demonstrates: A local extension trait for str.
// Guide: docs/pages/intermediate/extension-methods.md#a-first-extension-trait
// Run:   cargo run -p guide-examples --example i03_extension_traits
trait StringExt {
    fn shout(&self) -> String;
}
impl StringExt for str {
    fn shout(&self) -> String {
        self.to_uppercase() + "!"
    }
}
fn main() {
    assert_eq!("Ada".shout(), "ADA!");
    println!("{}", "Ada".shout());
}
