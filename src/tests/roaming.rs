// SPDX-License-Identifier: MIT

// Round-trip tests for the roaming-related attributes
// (`NL80211_ATTR_PREV_BSSID`, `NL80211_ATTR_PMKID`, `NL80211_ATTR_PMK`,
// `NL80211_ATTR_PMK_LIFETIME`, `NL80211_ATTR_PMK_REAUTH_THRESHOLD`). The raw
// blobs are hand-built netlink attributes (length, type, value) padded to the
// 4-byte netlink alignment, mirroring the kernel's `nla_put` wire format.

use netlink_packet_core::{Nla, NlaBuffer, Parseable};

use crate::Nl80211Attr;

fn assert_roundtrip(expected: Nl80211Attr, raw: Vec<u8>) {
    assert_eq!(
        expected,
        Nl80211Attr::parse(&NlaBuffer::new(&raw).unwrap()).unwrap()
    );
    let mut buf = Vec::new();
    expected.emit(&mut buf).unwrap();
    assert_eq!(buf, raw);
}

// NL80211_ATTR_PREV_BSSID (79): the BSSID of the current AP, turning
// NL80211_CMD_ASSOCIATE into a reassociation.
#[test]
fn test_prev_bssid_roundtrip() {
    let raw = vec![
        0x0a, 0x00, 0x4f, 0x00, 0x02, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
    ];
    assert_roundtrip(
        Nl80211Attr::PrevBssid([0x02, 0x00, 0x00, 0x00, 0x01, 0x00]),
        raw,
    );
}

// NL80211_ATTR_PREV_BSSID with an invalid length must be rejected.
#[test]
fn test_prev_bssid_invalid_len() {
    let raw = vec![0x08, 0x00, 0x4f, 0x00, 0x02, 0x00, 0x00, 0x00];
    assert!(Nl80211Attr::parse(&NlaBuffer::new(&raw).unwrap()).is_err());
}

// NL80211_ATTR_PMKID (85): a 16-octet PMKID.
#[test]
fn test_pmkid_roundtrip() {
    let mut raw = vec![0x14, 0x00, 0x55, 0x00];
    raw.extend_from_slice(&[0x42; 16]);
    assert_roundtrip(Nl80211Attr::Pmkid(vec![0x42; 16]), raw);
}

// A PMKID of any length other than WLAN_PMKID_LEN (16) must be rejected.
#[test]
fn test_pmkid_invalid_len() {
    let mut raw = vec![0x0c, 0x00, 0x55, 0x00];
    raw.extend_from_slice(&[0x42; 8]);
    assert!(Nl80211Attr::parse(&NlaBuffer::new(&raw).unwrap()).is_err());
}

// NL80211_ATTR_PMK (254): the PMK material (32 octets for the PSK/SAE
// AKMs).
#[test]
fn test_pmk_roundtrip() {
    let mut raw = vec![0x24, 0x00, 0xfe, 0x00];
    raw.extend_from_slice(&[0x77; 32]);
    assert_roundtrip(Nl80211Attr::Pmk(vec![0x77; 32]), raw);
}

// NL80211_ATTR_PMK_LIFETIME (287): u32 seconds.
#[test]
fn test_pmk_lifetime_roundtrip() {
    let raw = vec![0x08, 0x00, 0x1f, 0x01, 0x80, 0xa8, 0x00, 0x00];
    assert_roundtrip(Nl80211Attr::PmkLifetime(43136), raw);
}

// NL80211_ATTR_PMK_REAUTH_THRESHOLD (288): u8 percent, padded to the
// 4-byte alignment.
#[test]
fn test_pmk_reauth_threshold_roundtrip() {
    let raw = vec![0x05, 0x00, 0x20, 0x01, 0x46, 0x00, 0x00, 0x00];
    assert_roundtrip(Nl80211Attr::PmkReauthThreshold(70), raw);
}
