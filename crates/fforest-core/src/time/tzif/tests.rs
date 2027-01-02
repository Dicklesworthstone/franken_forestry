use super::*;
use std::str::FromStr;

/// Chicago as tzdata 2026f's `zic` writes it by default: everything after 2007 is in the footer.
const SLIM: &[u8] =
    include_bytes!("../../../tests/fixtures/calendar/tzdata/2026f/America/Chicago.tzif");
/// The same zone from the same release with every change up to 2037 listed (`zic -b fat`).
const FAT: &[u8] = include_bytes!("../../../tests/fixtures/gate_time_01/America_Chicago.tzif");

fn at(text: &str) -> ForestTime {
    ForestTime::from_str(text).unwrap()
}
fn date(year: i32, month: u8, day: u8) -> CivilDate {
    CivilDate::new(year, month, day).unwrap()
}
fn clock(hour: u32, minute: u32) -> DayOffset {
    DayOffset::new(hour * 3600 + minute * 60).unwrap()
}
/// A zone that changes once, at UTC second `change`, from `before` to `after` seconds east.
fn zone(change: i64, before: i32, after: i32) -> TzifZone {
    let local = |utoff_secs| LocalTimeType {
        utoff_secs,
        is_dst: false,
        designation: "LMT".into(),
    };
    TzifZone {
        transitions: vec![change],
        transition_types: vec![1],
        types: vec![local(before), local(after)],
        footer: None,
    }
}

#[test]
fn posix_footer_after_last_transition() {
    let chicago = TzifZone::parse(SLIM).unwrap();
    for (text, offset) in [
        ("2100-03-14T07:59:59.000000Z", -21_600),
        ("2100-03-14T08:00:00.000000Z", -18_000),
        ("2100-11-07T06:59:59.000000Z", -18_000),
        ("2100-11-07T07:00:00.000000Z", -21_600),
        ("2150-07-15T12:00:00.000000Z", -18_000),
    ] {
        let t = at(text);
        assert!(t.as_micros() / 1_000_000 > *chicago.transitions.last().unwrap());
        assert_eq!(chicago.info_at(t).unwrap().utoff_secs, offset, "{text}");
    }
    for good in [
        "UTC0",
        "CST6CDT,M3.2.0,M11.1.0",
        "EST5EDT,M3.2.0/2,M11.1.0/2",
        "<+0330>-3:30",
    ] {
        assert!(PosixTz::parse(good).is_ok(), "{good}");
    }
    for bad in [
        "CST6CDT,M13.2.0,M11.1.0",
        "CST6CDT,M3.2.0",
        "CST6CDT",
        "<+0330-3:30",
        "",
    ] {
        assert_eq!(PosixTz::parse(bad), Err(TimeError::InvalidTzif), "{bad:?}");
    }
    // The newline that ends the footer is missing.
    assert_eq!(
        TzifZone::parse(&SLIM[..SLIM.len() - 1]),
        Err(TimeError::InvalidTzif)
    );
}

#[test]
fn listed_changes_and_the_footer_rule_agree() {
    let (slim, fat) = (
        TzifZone::parse(SLIM).unwrap(),
        TzifZone::parse(FAT).unwrap(),
    );
    assert!(fat.transitions.len() > slim.transitions.len() + 50);
    let same = |secs: i64| {
        assert_eq!(
            slim.info_at_utc_secs(secs).unwrap(),
            fat.info_at_utc_secs(secs).unwrap(),
            "{secs}"
        );
    };
    for &t in &fat.transitions {
        same(t - 1);
        same(t);
    }
    for day in date(1880, 1, 1).days_from_epoch()..date(2200, 1, 1).days_from_epoch() {
        same(day * 86_400 + 27_000);
    }
}

#[test]
fn dst_gap_and_fold() {
    for zone in [SLIM, FAT].map(|b| TzifZone::parse(b).unwrap()) {
        assert_eq!(
            zone.local_to_utc(date(2026, 3, 8), clock(2, 30)),
            Ok(LocalInstant::Gap {
                next: at("2026-03-08T08:00:00.000000Z")
            })
        );
        // The skipped hour is half-open: 03:00 exists.
        assert_eq!(
            zone.local_to_utc(date(2026, 3, 8), clock(3, 0)),
            Ok(LocalInstant::Single(at("2026-03-08T08:00:00.000000Z")))
        );
        let fold = zone.local_to_utc(date(2026, 11, 1), clock(1, 30)).unwrap();
        assert_eq!(
            fold,
            LocalInstant::Ambiguous {
                first: at("2026-11-01T06:30:00.000000Z"),
                last: at("2026-11-01T07:30:00.000000Z"),
            }
        );
        assert_eq!(fold.earliest(), at("2026-11-01T06:30:00.000000Z"));
        // 02:00 comes once, after the repeated hour.
        assert_eq!(
            zone.local_to_utc(date(2026, 11, 1), clock(2, 0)),
            Ok(LocalInstant::Single(at("2026-11-01T08:00:00.000000Z")))
        );
    }
}

#[test]
fn whole_days_can_be_skipped_or_repeated() {
    // Samoa crossed the date line westward at the end of 29 December 2011.
    let change = at("2011-12-30T10:00:00.000000Z");
    let secs = change.as_micros() / 1_000_000;
    let (west, east) = (-10 * 3600, 14 * 3600);
    let skipped = zone(secs, west, east);
    for time in [clock(0, 0), clock(12, 0), clock(23, 59)] {
        assert_eq!(
            skipped.local_to_utc(date(2011, 12, 30), time),
            Ok(LocalInstant::Gap { next: change })
        );
    }
    assert_eq!(
        skipped.local_to_utc(date(2011, 12, 31), clock(0, 0)),
        Ok(LocalInstant::Single(change))
    );
    let LocalInstant::Ambiguous { first, last } = zone(secs, east, west)
        .local_to_utc(date(2011, 12, 30), clock(12, 0))
        .unwrap()
    else {
        panic!("the day is repeated");
    };
    assert_eq!(last.micros_since(first), 86_400_000_000);
}

#[test]
fn local_to_utc_inverts_local_civil() {
    let chicago = TzifZone::parse(SLIM).unwrap();
    let (lo, hi) = (
        date(1880, 1, 1).days_from_epoch() * 86_400,
        date(2200, 1, 1).days_from_epoch() * 86_400,
    );
    let mut state = 0x5EED_0038u64;
    let (mut single, mut ambiguous) = (0, 0);
    for i in 0..10_000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        // Every fourth instant lies within two hours of a listed change.
        let secs = if i % 4 == 0 {
            let t = &chicago.transitions;
            t[state as usize % t.len()] + (state >> 32) as i64 % 14_400 - 7_200
        } else {
            lo + (state % (hi - lo) as u64) as i64
        };
        let t = ForestTime::from_micros(secs * 1_000_000);
        let (day, micros, _) = chicago.local_civil(t).unwrap();
        let time = DayOffset::new((micros / 1_000_000) as u32).unwrap();
        let shows = |u: ForestTime| chicago.local_civil(u).map(|(d, m, _)| (d, m));
        match chicago.local_to_utc(day, time).unwrap() {
            LocalInstant::Single(only) => {
                single += 1;
                assert_eq!(only, t);
            }
            LocalInstant::Ambiguous { first, last } => {
                ambiguous += 1;
                assert!(first < last && (t == first || t == last));
                assert_eq!(shows(first), shows(last));
            }
            LocalInstant::Gap { .. } => panic!("{t} shows a local time"),
        }
    }
    assert!(single > 5_000 && ambiguous > 100, "{single} {ambiguous}");
}

#[test]
fn hostile_offsets_and_counts_are_refused() {
    assert_eq!(
        zone(0, 0, 300_000).local_to_utc(date(1970, 1, 20), clock(0, 0)),
        Err(TimeError::InvalidTzif)
    );
    // The second header promises 2^32 - 1 changes that the file does not hold.
    let second = 44 + {
        let header = parse_header(SLIM, 0).unwrap();
        data_len(&header, 4).unwrap()
    };
    let mut bytes = SLIM.to_vec();
    bytes[second + 32..second + 36].fill(0xff);
    assert_eq!(TzifZone::parse(&bytes), Err(TimeError::InvalidTzif));
    for len in 0..SLIM.len() {
        assert!(TzifZone::parse(&SLIM[..len]).is_err(), "{len}");
    }
}
