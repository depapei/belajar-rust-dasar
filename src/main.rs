fn main() {
    println!("Hello, world!");   
}

#[test]
fn hello_test(){
    println!("Hello World!");
}

#[test]
fn test_variable(){
    let hello = "hello";
    let name = "Rangga Andika Wibisana";
    println!("{}!, {}", hello, name);
}

#[test]
fn test_mutable(){
    let hello = "hello";
    let mut name = "Rangga Andika Wibisana";
    name = "Rangga";
    println!("{}!, {}", hello, name);
}

#[test]
fn static_typing(){
    let name = "Rangga";

    println!("{}", name);
}

#[test]
fn shadowing(){
    let name = "rangga";
    let name = 10;
    println!("{}", name);
}
