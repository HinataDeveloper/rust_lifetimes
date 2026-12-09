// lib.rs
// Date: Wed Dec 09 2026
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

#[must_use]
pub const fn which_one_is_longest<'a>(x: &'a str, y: &'a str, z: &'a str) -> &'a str {
    #[must_use]
    const fn max(a: usize, b: usize) -> usize {
        if a > b { a } else { b }
    }

    let len_x = x.len();
    let len_y = y.len();
    let len_z = z.len();
    let result = max(max(len_x, len_y), len_z);

    if result == len_x {
        x
    } else if result == len_y {
        y
    } else {
        z
    }
}
