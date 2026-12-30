// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Any text as a link: a web address read, written out and read again, and Punycode of any label.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    if let Some(link) = thoxmail_link::WebLink::parse(&text) {
        assert!(!link.host().is_empty());
        // Reading what was written changes nothing.
        let again = thoxmail_link::WebLink::parse(link.as_str());
        assert_eq!(again.as_ref().map(thoxmail_link::WebLink::as_str), Some(link.as_str()));
        // Taking tracking codes off keeps the host, and doing it twice is doing it once.
        if let Some(clean) = thoxmail_link::without_tracking_codes(&link) {
            assert_eq!(clean.host(), link.host());
            assert!(thoxmail_link::without_tracking_codes(&clean).is_none());
        }
    }
    let _ = thoxmail_link::encode_opaque(&text);
    let _ = thoxmail_link::encode_component(&text);
    let chars: Vec<char> = text.chars().take(200).collect();
    let _ = thoxmail_link::punycode::encode(&chars);
});
