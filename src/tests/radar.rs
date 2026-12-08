// SPDX-License-Identifier: MIT

// On-wire `NL80211_ATTR_RADAR_EVENT` bytes captured on an nlmon interface
// while hostapd performed DFS CAC on mac80211_hwsim and the hwsim debugfs
// radar injection fired.

use netlink_packet_core::{Nla, NlaBuffer, Parseable};

use crate::{Nl80211Attr, Nl80211RadarEvent};

fn assert_roundtrip(expected: Nl80211Attr, raw: Vec<u8>) {
    assert_eq!(
        expected,
        Nl80211Attr::parse(&NlaBuffer::new(&raw).unwrap()).unwrap()
    );
    let mut buf = Vec::new();
    expected.emit(&mut buf).unwrap();
    assert_eq!(buf, raw);
}

#[test]
fn test_captured_radar_cac_finished() {
    let raw = vec![0x08, 0x00, 0xa8, 0x00, 0x01, 0x00, 0x00, 0x00];
    assert_roundtrip(
        Nl80211Attr::RadarEvent(Nl80211RadarEvent::CacFinished),
        raw,
    );
}

#[test]
fn test_captured_radar_detected() {
    let raw = vec![0x08, 0x00, 0xa8, 0x00, 0x00, 0x00, 0x00, 0x00];
    assert_roundtrip(Nl80211Attr::RadarEvent(Nl80211RadarEvent::Detected), raw);
}
