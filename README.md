# Netlink packet nl80211

The `netlink-packet-nl80211` crate parses and emits the nl80211 generic
netlink protocol into Rust data types. Its goal is to save users from reading
the kernel's nl80211 netlink header and parsing raw attributes themselves.

The crate contains packet-level message, attribute and IEEE 802.11 frame
definitions. To communicate with the kernel, use the
[`wl-nl80211`](https://crates.io/crates/wl-nl80211) crate.

License: MIT
