//! Hashes made by the original's BCrypt.

use rsc_server::prelude::*;

#[test]
fn hashes_are_the_originals() {
    let salt = "$2y$05$abcdefghijklmnopqrstuu";
    let long = "averyveryveryveryveryverylongpasswordthatgoesonpast72bytesofcourse_and_on_and_on";
    for (password, salt, hash) in [
        ("x", salt, "hKF09ZYWwH2zP/0fwE1X8e/Q1YNx/hO"),
        ("", salt, "0oImNDIy4flhldV9YqunRgBAePKmw7m"),
        ("abc def", salt, "AyhNCyU1vG.TprzkHn.LgGkwx/uMmsu"),
        ("Pa\u{a3}ss", salt, "Yt2TlQhplfCuaPuSL5F58zrPA/iAAv2"),
        (long, salt, "n9becSm7AXmUal2jMKRtUhgYhS1qUz."),
        ("x", "$2y$10$ABCDEFGHIJKLMNOPQRSTUu", "yq0KhM185IqJ6L0aNuIggwSu3rtPhGi"),
    ] {
        assert_eq!(BCrypt::hashpw(&Str::from(password), &Str::from(salt)).str(), format!("{salt}{hash}"));
    }
}
