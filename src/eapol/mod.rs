// SPDX-License-Identifier: MIT

//! IEEE 802.1X EAPOL PDU parsing and building.

mod eap;
mod kde;
mod key;
mod main;

#[cfg(test)]
pub(crate) use self::key::OFF_MIC;
pub use self::{
    eap::Ieee80211EapolEapFrame,
    kde::{
        build_oci_kde, parse_gtk_kde, parse_key_data_kdes, parse_oci_kde,
        Ieee80211KeyDataKdes, Ieee80211MgmtKeyKde, Ieee80211Oci,
        Ieee80211OciBuffer, Ieee80211OciKeyDataElemBuffer,
    },
    key::Ieee80211EapolKeyFrame,
    main::Ieee80211EapolFrame,
};
