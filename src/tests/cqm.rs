// SPDX-License-Identifier: MIT

use netlink_packet_core::{Nla, NlaBuffer, Parseable};

use crate::{Nl80211Attr, Nl80211CqmAttr, Nl80211CqmRssiThresholdEvent};

fn assert_roundtrip(expected: Nl80211Attr, raw: Vec<u8>) {
    assert_eq!(
        expected,
        Nl80211Attr::parse(&NlaBuffer::new(&raw).unwrap()).unwrap()
    );
    let mut buf = Vec::new();
    expected.emit(&mut buf).unwrap();
    assert_eq!(buf, raw);
}

// NL80211_ATTR_CQM (94), a nested attribute holding
// NL80211_ATTR_CQM_RSSI_THOLD (1, s32) and NL80211_ATTR_CQM_RSSI_HYST
// (2, u32).
#[test]
fn test_cqm_threshold_roundtrip() {
    // Outer attribute: 4-byte header + 16-byte payload (two 8-byte
    // sub-attributes: RSSI_THOLD=-70 (0xffffffba), RSSI_HYST=5).
    let raw = vec![
        0x14, 0x00, 0x5e, 0x80, 0x08, 0x00, 0x01, 0x00, 0xba, 0xff, 0xff, 0xff,
        0x08, 0x00, 0x02, 0x00, 0x05, 0x00, 0x00, 0x00,
    ];
    assert_roundtrip(
        Nl80211Attr::Cqm(vec![
            Nl80211CqmAttr::RssiThold(-70),
            Nl80211CqmAttr::RssiHyst(5),
        ]),
        raw,
    );
}

// NL80211_ATTR_CQM (94) as carried by a `NL80211_CMD_NOTIFY_CQM` event:
// NL80211_ATTR_CQM_RSSI_THRESHOLD_EVENT (3, u32) + NL80211_ATTR_CQM_RSSI_LEVEL
// (9, s32).
#[test]
fn test_cqm_event_roundtrip() {
    // Nested payload: THRESHOLD_EVENT=LOW (0), RSSI_LEVEL=-72 (0xffffffb8).
    let raw = vec![
        0x14, 0x00, 0x5e, 0x80, 0x08, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x08, 0x00, 0x09, 0x00, 0xb8, 0xff, 0xff, 0xff,
    ];
    assert_roundtrip(
        Nl80211Attr::Cqm(vec![
            Nl80211CqmAttr::RssiThresholdEvent(
                Nl80211CqmRssiThresholdEvent::Low,
            ),
            Nl80211CqmAttr::RssiLevel(-72),
        ]),
        raw,
    );
}
