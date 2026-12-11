// main.rs
// Date: Fri Dec 11 2026
// Educational and Practice Rust Programming Language Code

// Project: Learning Lifetimes in Rust Programming Language
// Goal: Test returning local reference from a function
// Dependency: ...

// Kernel Version: 7.3.7-300.fc45.x86_64

// rustc 1.102.0-nightly (6c709eb42 2026-11-25)
// binary: rustc
// commit-hash: 6c709eb428d472a3c3d93681c1ba37d44a1c27cf
// commit-date: 2026-11-25
// host: x86_64-unknown-linux-gnu
// release: 1.102.0-nightly
// LLVM version: 23.1.6

// cargo 1.102.0-nightly (ae8f06eb4 2026-11-21)
// release: 1.102.0-nightly
// commit-hash: ae8f06eb41b8c4a534d0f280f1b9d287f45ead73
// commit-date: 2026-11-21
// host: x86_64-unknown-linux-gnu
// libgit2: 1.9.6 (sys:0.21.0 vendored)
// libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
// ssl: OpenSSL 3.6.3 9 Jun 2026
// os: Fedora 45.0.0 [64-bit]

fn main() {
    println!("\n");

    let message_one = "I am Rust Developer ...";
    let message_two = "I am Zig Developer ...";

    let result_one = longest(message_one, message_two);

    println!("\nThe End ...\n");
}

// encounter with compile time error. because longest() function
// can not return local reference value. it goes out of scope
// at the end if the function.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    println!("The length of the x is: {}", x.len());
    println!("The length of the y is: {}", y.len());
    let concatenate = x.to_owned() + y;
    concatenate.as_str()
}
