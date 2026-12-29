use std::env;

fn main() {
    let args = env::args();
    println!("Passed args are: {:?}", args);
}
