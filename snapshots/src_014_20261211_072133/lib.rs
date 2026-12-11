// lib.rs
// Date: Fri Dec 11 2026
// Educational and Practice Rust Programming Language Code

// Dependency: No Dependency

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

use std::fmt::Display;

#[derive(Debug, Default)]
pub struct Message<'a> {
    string_one: &'a str,
    string_two: &'a str,
}

impl Display for Message<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "[ string_one: {}, string_two:{} ]",
            self.string_one, self.string_two
        )
    }
}

// Default trait can be derived
// impl Default for Message<'_> {
//     fn default() -> Self {
//         Self {
//             string_one: Default::default(),
//             string_two: Default::default(),
//         }
//     }
// }

impl<'a> Message<'a> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            string_one: "",
            string_two: "",
        }
    }

    #[must_use]
    pub const fn new_from(string_one: &'a str, string_two: &'a str) -> Self {
        Self {
            string_one,
            string_two,
        }
    }

    pub const fn set_string_one(&mut self, string_one: &'a str) {
        self.string_one = string_one;
    }

    pub const fn set_string_two(&mut self, string_two: &'a str) {
        self.string_two = string_two;
    }

    #[must_use]
    pub const fn string_one(&self) -> &'a str {
        self.string_one
    }

    #[must_use]
    pub const fn string_two(&self) -> &'a str {
        self.string_two
    }
}
