use fforest_core::ids::{Digest32, RealizationIdx, RealizationSpaceId};
use fforest_core::rand::{
    DrawIdentity, DrawIdentityError, DrawLink, PhiloxKey, draw, draw_u64, seed_root,
};

fn identity() -> DrawIdentity {
    DrawIdentity {
        space: RealizationSpaceId(Digest32([0x11; 32])),
        r: RealizationIdx(0x0403_0201),
        family: "hazard".into(),
        member: "fire-v1".into(),
        entity: "stand-42".into(),
        link: DrawLink::Event(Digest32([0x22; 32])),
    }
}

#[test]
fn identity_tuple_has_fixed_bytes_and_link_domains() {
    let mut expected = vec![0x11; 32];
    expected.extend_from_slice(&[1, 2, 3, 4]);
    expected.extend_from_slice(b"\x06\0hazard\x07\0fire-v1\x08\0stand-42\x01");
    expected.extend_from_slice(&[0x22; 32]);
    assert_eq!(identity().canonical_bytes().unwrap(), expected);

    let mut id = identity();
    id.link = DrawLink::Occurrence(Digest32([0x22; 32]));
    let tag_index = expected.len() - 33;
    expected[tag_index] = 2;
    assert_eq!(id.canonical_bytes().unwrap(), expected);
    id.link = DrawLink::None;
    expected.truncate(expected.len() - 32);
    *expected.last_mut().unwrap() = 0;
    assert_eq!(id.canonical_bytes().unwrap(), expected);
}

#[test]
fn string_boundaries_cannot_alias_and_lengths_are_utf8_bytes() {
    let mut left = identity();
    left.family = "ab".into();
    left.member = "c".into();
    let mut right = left.clone();
    right.family = "a".into();
    right.member = "bc".into();
    assert_ne!(left.canonical_bytes(), right.canonical_bytes());
    assert_ne!(PhiloxKey::derive(&left, 7), PhiloxKey::derive(&right, 7));

    left.family = "é".into();
    assert_eq!(&left.canonical_bytes().unwrap()[36..40], b"\x02\0\xc3\xa9");
    left.entity.clear();
    assert!(left.canonical_bytes().is_ok());
}

#[test]
fn oversized_strings_refuse_before_length_truncation() {
    for field in ["family", "member", "entity"] {
        let mut id = identity();
        let selected = match field {
            "family" => &mut id.family,
            "member" => &mut id.member,
            _ => &mut id.entity,
        };
        *selected = "x".repeat(usize::from(u16::MAX));
        assert!(id.canonical_bytes().is_ok());
        let selected = match field {
            "family" => &mut id.family,
            "member" => &mut id.member,
            _ => &mut id.entity,
        };
        selected.push('x');
        assert_eq!(
            id.canonical_bytes(),
            Err(DrawIdentityError::TooLong { field })
        );
        assert_eq!(
            PhiloxKey::derive(&id, 7),
            Err(DrawIdentityError::TooLong { field })
        );
    }
    let mut id = identity();
    id.family = "é".repeat(32_768);
    assert_eq!(
        id.canonical_bytes(),
        Err(DrawIdentityError::TooLong { field: "family" })
    );
}

#[test]
fn key_material_uses_explicit_little_endian_fields() {
    let key = PhiloxKey {
        seed: 0x0807_0605_0403_0201,
        kernel: 0x0c0b_0a09,
        tile: 0x100f_0e0d,
    };
    assert_eq!(key.key12(), [1, 2, 3, 4, 5, 6, 7, 8, 13, 14, 15, 16]);
    assert_eq!(
        key.canonical_bytes(),
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]
    );
}

#[test]
fn indexed_draw_layout_matches_random123_known_answers() {
    // Independent Random123 Philox4x32-10 vectors, also pinned by L-03.
    let zero = PhiloxKey {
        seed: 0,
        kernel: 0,
        tile: 0,
    };
    assert_eq!(
        draw(&zero, 0),
        [0x6627_e8d5, 0xe169_c58d, 0xbc57_ac4c, 0x9b00_dbd8]
    );
    assert_eq!(draw_u64(&zero, 0), 0xe169_c58d_6627_e8d5);
    let all_ones = PhiloxKey {
        seed: u64::MAX,
        kernel: u32::MAX,
        tile: u32::MAX,
    };
    assert_eq!(
        draw(&all_ones, u64::MAX),
        [0x408f_276d, 0x41c8_3b0e, 0xa20b_c7c6, 0x6d54_51fd]
    );
    let pi = PhiloxKey {
        seed: 0x299f_31d0_a409_3822,
        kernel: 0x0370_7344,
        tile: 0x1319_8a2e,
    };
    assert_eq!(
        draw(&pi, 0x85a3_08d3_243f_6a88),
        [0xd16c_fe09, 0x94fd_cceb, 0x5001_e420, 0x2412_6ea1]
    );
}

#[test]
fn identity_key_and_draws_match_fixed_golden() {
    // These constants were independently evaluated from the explicit tuple
    // above with BLAKE3 derive-key mode and the Philox4x32-10 round recipe.
    // They pin the forestry encoding and domain in addition to L-03's rounds.
    let key = PhiloxKey::derive(&identity(), 7).unwrap();
    assert_eq!(
        key,
        PhiloxKey {
            seed: 0x59c2_bd1a_c1d0_0ecc,
            kernel: 7,
            tile: 0xb81e_cb83,
        }
    );
    assert_eq!(
        draw(&key, 0),
        [0x44fe_3a76, 0x5469_4fb3, 0xfed6_5bf5, 0x459a_f667]
    );
    assert_eq!(
        draw(&key, 0x0123_4567_89ab_cdef),
        [0xcfde_2e57, 0xf04f_a60e, 0x84c3_4e59, 0x2f98_7333]
    );
}

#[test]
fn gate_seed_root_matches_fixed_golden() {
    let (digest, key) = seed_root("GATE-GROW-RECOVER-01/v1", 11);
    assert_eq!(
        digest.to_hex(),
        "40a2e02e1a855d2ff01d6b58e28bddca4afc7ebe56645d0e9fd375641d42aec8"
    );
    assert_eq!(
        key,
        PhiloxKey {
            seed: 0x2f5d_851a_2ee0_a240,
            kernel: 11,
            tile: 0x586b_1df0,
        }
    );
    assert_eq!(key.key12(), digest.0[..12]);
}

#[test]
fn every_identity_axis_and_link_tag_changes_the_stream() {
    let id = identity();
    let original = PhiloxKey::derive(&id, 7).unwrap();
    for axis in 0..8 {
        let mut changed = id.clone();
        let mut kernel = 7;
        match axis {
            0 => changed.space.0.0[0] ^= 1,
            1 => changed.r.0 += 1,
            2 => changed.family.push('x'),
            3 => changed.member.push('x'),
            4 => changed.entity.push('x'),
            5 => changed.link = DrawLink::Occurrence(Digest32([0x22; 32])),
            6 => changed.link = DrawLink::Event(Digest32([0x23; 32])),
            _ => kernel = 8,
        }
        let key = PhiloxKey::derive(&changed, kernel).unwrap();
        assert_ne!(key, original, "axis {axis}");
        assert_ne!(draw(&key, 0), draw(&original, 0), "axis {axis}");
    }
}

#[test]
fn extra_requests_and_reordering_leave_other_stands_unchanged() {
    let mut first = identity();
    first.entity = "stand-a".into();
    let mut second = first.clone();
    second.entity = "stand-b".into();
    let first = PhiloxKey::derive(&first, 7).unwrap();
    let second = PhiloxKey::derive(&second, 7).unwrap();
    let before: Vec<_> = (0..32).map(|i| draw(&second, i)).collect();
    // A candidate may query, skip or repeat draws for another entity. This must
    // not steer the draws later used by the same stand in a paired baseline.
    for i in (0..4096).rev() {
        let _ = draw(&first, i);
    }
    let mut after: Vec<_> = (0..32).rev().map(|i| draw(&second, i)).collect();
    after.reverse();
    assert_eq!(before, after);
    assert_ne!(draw(&second, 0), draw(&second, 1 << 32));
}

#[test]
fn gate_domains_and_kernel_words_stay_separate() {
    let (digest, key) = seed_root("GATE-GROW-RECOVER-01/v1", 11);
    let (other_digest, other_key) = seed_root("GATE-GROW-RECOVER-01/v1/fs04-zero", 11);
    assert_ne!(digest, other_digest);
    assert_ne!(key, other_key);
    let (same_digest, other_kernel) = seed_root("GATE-GROW-RECOVER-01/v1", 12);
    assert_eq!(digest, same_digest);
    assert_eq!(key.key12(), other_kernel.key12());
    assert_ne!(draw(&key, 0), draw(&other_kernel, 0));
}
