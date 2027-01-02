use super::*;

const REGISTRY: &str = include_str!("../../../../registries/ids.toml");

#[test]
fn full_hex_preserves_bytes_and_rejects_noncanonical_input() {
    for byte in 0..=255 {
        let id = Digest32([byte; 32]);
        assert_eq!(Digest32::from_hex_full(&id.to_hex()).unwrap(), id);
        assert_eq!(Sha256::from_hex_full(&id.to_hex()).unwrap().0, id.0);
    }
    for bad in [
        "",
        "abcd",
        &"a".repeat(63),
        &"a".repeat(65),
        &"A".repeat(64),
        &"g".repeat(64),
        &"é".repeat(32),
    ] {
        assert_eq!(
            Digest32::from_hex_full(bad).unwrap_err().code(),
            RefusalCode(110)
        );
    }
}

#[test]
fn derive_key_is_standard_blake3_and_domain_separated() {
    assert_eq!(
        Digest32::derive("BLAKE3 2019-12-27 16:29:52 test vectors context", b"").to_hex(),
        "2cc39783c223154fea8dfb7c1b1660f2ac2dcbd1c1de8277b0b0dd39b7e50d7d"
    );
    assert_ne!(
        Digest32::derive("ClaimId", b"abc"),
        Digest32::derive("ForecastId", b"abc")
    );
    assert_ne!(Digest32::derive("a", b"bc"), Digest32::derive("ab", b"c"));
}

#[test]
fn checked_registry_and_cli_dispatch() {
    let rows = load_id_rows(REGISTRY).unwrap();
    let prefixed: Vec<_> = rows.iter().filter(|r| r.prefix.is_some()).collect();
    assert_eq!(prefixed.len(), 22);
    for row in &prefixed {
        let body = match row.grammar {
            IdGrammar::Hex => "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            IdGrammar::Slug => "syn-tenant",
            IdGrammar::Key => "retained-key-1",
            IdGrammar::Uint => "42",
        };
        let parsed =
            parse_typed(&format!("{}-{body}", row.prefix.as_ref().unwrap()), &rows).unwrap();
        assert_eq!(parsed.body, body);
        assert_eq!(parsed.prefix, *row.prefix.as_ref().unwrap());
        expect_kind(&parsed, &row.type_name).unwrap();
        for other in &prefixed {
            if other.type_name != row.type_name {
                assert_eq!(
                    expect_kind(&parsed, &other.type_name).unwrap_err().code(),
                    RefusalCode(110)
                );
            }
        }
    }
    for name in ["CardId", "RuleId", "PortfolioId", "SaleId"] {
        assert!(
            rows.iter()
                .find(|r| r.type_name == name)
                .unwrap()
                .prefix
                .is_none()
        );
    }
    for name in ["TenantId", "KernelId", "MemberId"] {
        assert_eq!(
            rows.iter().find(|r| r.type_name == name).unwrap().grammar,
            IdGrammar::Slug
        );
    }
    assert!(!rows.iter().any(|r| r.prefix.as_deref() == Some("SLOT")));
    assert!(parse_typed("C-01234567890", &rows).is_err());
    assert!(parse_typed("C-0123456789ABCDEF", &rows).is_err());
    assert!(parse_typed("TEN-tenant--bad", &rows).is_err());
    assert!(parse_typed("JOB- bad ", &rows).is_err());
}

/// Every digest, string and u32 id type has one registry row of its own storage, and no row names anything else.
#[test]
fn registry_rows_match_the_wrapped_types() {
    let source = include_str!("../ids.rs");
    let named = |list: &str| -> BTreeSet<String> {
        let start = source.find(&format!("\n{list}!(\n")).expect("the list") + list.len() + 4;
        let end = start + source[start..].find(");").expect("the end of the list");
        let names = source[start..end].split(',').map(|n| n.trim().to_owned());
        names.filter(|n| !n.is_empty()).collect()
    };
    let rows = load_id_rows(REGISTRY).unwrap();
    let stored = |storage: IdStorage| -> BTreeSet<String> {
        let rows = rows.iter().filter(|r| r.storage == storage);
        rows.map(|r| r.type_name.clone()).collect()
    };
    assert_eq!(stored(IdStorage::Digest), named("digest_ids"));
    assert_eq!(stored(IdStorage::Utf8), named("string_ids"));
    // `UnitId` is an index inside one landbase artifact (§13.4), not a §12.4 id.
    assert_eq!(
        stored(IdStorage::U32),
        BTreeSet::from(["RealizationIdx".to_owned()])
    );
}

#[test]
fn malformed_id_registries_never_silently_override_rows() {
    let row = "[[id]]\ntype_name = \"ClaimId\"\nstorage = \"digest\"\ngrammar = \"hex\"\nprefix = \"C\"\n";
    let other = "[[id]]\ntype_name = \"OtherId\"\nstorage = \"digest\"\ngrammar = \"hex\"\nprefix = \"C\"\n";
    for bad in [
        String::new(),
        format!("{row}{row}"),
        format!("{row}{other}"),
        row.replace("prefix = \"C\"", "explain = \"claim why\""),
        row.replace("grammar = \"hex\"", "grammar = \"slug\""),
        row.replace("storage = \"digest\"", "storage = \"string\""),
        row.replace("grammar = \"hex\"", "grammar = \"any\""),
        format!("{row}extra = true\n"),
        row.replace("prefix = \"C\"", "prefix = \"C-D\""),
    ] {
        assert_eq!(
            load_id_rows(&bad).unwrap_err().code(),
            RefusalCode(218),
            "{bad}"
        );
    }
    assert!(load_id_rows(row).unwrap()[0].explain.is_none());
}

#[test]
fn prefix_resolution_is_unique_and_order_independent() {
    let a = Digest32([0x11; 32]);
    let mut b = a;
    b.0[31] = 0x22;
    assert_eq!(
        resolve_digest_prefix("11111111111", &[a]),
        Err(IdError::TooShort { digits: 11 })
    );
    assert_eq!(
        resolve_digest_prefix("111111111111", &[a, b]),
        Err(IdError::Ambiguous { matches: 2 })
    );
    assert_eq!(resolve_digest_prefix("111111111111", &[a, a]), Ok(a));
    assert_eq!(resolve_digest_prefix(&a.to_hex(), &[b, a]), Ok(a));
    assert_eq!(
        resolve_digest_prefix("222222222222", &[a, b]),
        Err(IdError::NotFound)
    );
    assert!(resolve_digest_prefix(&"1".repeat(65), &[a]).is_err());
}

#[test]
fn keys_slugs_and_uints() {
    for key in ["source-1", "é", "embedded space"] {
        assert!(valid_key(key));
    }
    for key in ["", " leading", "trailing ", "line\nbreak", "\0"] {
        assert!(!valid_key(key));
    }
    for slug in ["a", "a1-2b", "syn-example"] {
        assert!(valid_slug(slug));
    }
    for slug in ["", "-a", "a-", "a--b", "A", "a_b", "é"] {
        assert!(!valid_slug(slug));
    }
    assert_eq!(parse_uint("0").unwrap(), 0);
    assert_eq!(parse_uint("4294967295").unwrap(), u32::MAX);
    for x in ["", "00", "01", "+1", "-1", " 1", "1.0", "4294967296"] {
        assert!(parse_uint(x).is_err(), "{x}");
    }
}

#[test]
fn uri_validation_preserves_exact_input() {
    for s in [
        "https://example.org/a%20b?q=x#y",
        "urn:forest:stand:1",
        "file:/a",
        "s3://bucket/key",
    ] {
        assert_eq!(Url::parse(s).unwrap().as_str(), s);
    }
    for s in [
        "",
        "file:",
        "relative/path",
        "1http:a",
        ":a",
        "https://a b",
        "x:a\nb",
        "x:a%",
        "x:a%2",
        "x:a%zz",
    ] {
        assert!(Url::parse(s).is_err(), "{s}");
    }
}

#[test]
fn fips_and_ledger_cells_are_checked() {
    for s in ["48001", "22005", "01001"] {
        assert_eq!(Fips::new(s).unwrap().as_str(), s);
    }
    for s in ["4801", "480011", "48a01", " 48001", "１２３４５"] {
        assert!(Fips::new(s).is_err());
    }
    for (i, cell) in [
        CELL_EVID,
        CELL_CLAIM,
        CELL_FCST,
        CELL_PLAN,
        CELL_EFFECT,
        CELL_QUAR,
        CELL_GYM,
        CELL_OBL,
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(LedgerCell::new(i as u16 + 1).unwrap(), *cell);
    }
    for n in [0, 9, u16::MAX] {
        assert_eq!(LedgerCell::new(n).unwrap_err().code(), RefusalCode(110));
    }
    for s in ["0", "9", "01", "+1"] {
        assert!(s.parse::<LedgerCell>().is_err());
    }
}

#[test]
fn anchor_binary_layout_and_high_water_marks() {
    assert_eq!(Anchor::default().encode(), [0, 0, 0, 0]);
    let rows = vec![
        (CELL_EVID, 0x0807060504030201, Digest32([0xaa; 32])),
        (CELL_FCST, 7, Digest32([0xbb; 32])),
        (CELL_OBL, u64::MAX, Digest32([0xcc; 32])),
    ];
    let anchor = Anchor::new(rows.clone()).unwrap();
    let encoded = anchor.encode();
    assert_eq!(encoded.len(), 130);
    assert_eq!(&encoded[..14], &[3, 0, 0, 0, 1, 0, 1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(&encoded[14..46], &[0xaa; 32]);
    assert_eq!(Anchor::decode(&encoded).unwrap(), anchor);
    assert_eq!(anchor.seq_of(CELL_FCST), Some((7, Digest32([0xbb; 32]))));
    assert_eq!(anchor.seq_of(CELL_PLAN), None);
    assert_ne!(anchor.digest(), Anchor::default().digest());
    let mut reversed = rows.clone();
    reversed.reverse();
    assert!(matches!(
        Anchor::new(reversed),
        Err(AnchorError::OutOfOrder { .. })
    ));
    assert!(matches!(
        Anchor::new(vec![rows[0], rows[0]]),
        Err(AnchorError::Duplicate { .. })
    ));
}

/// Bytes written from the format's text and hashed with the `b3sum` CLI, not with this crate.
#[test]
fn anchor_goldens() {
    let bytes = |hex: &str| -> Vec<u8> {
        let hex = hex.trim_end();
        let pairs = (0..hex.len()).step_by(2);
        pairs
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    };
    macro_rules! golden {
        ($name:literal) => {
            include_str!(concat!("../../tests/golden/anchor/", $name))
        };
    }
    let (d1, d2, d3) = (
        Digest32([0xaa; 32]),
        Digest32([0xbb; 32]),
        Digest32([0xcc; 32]),
    );
    let (evid, fcst, obl) = (
        (CELL_EVID, 0x0807060504030201, d1),
        (CELL_FCST, 7, d2),
        (CELL_OBL, u64::MAX, d3),
    );
    let digests = golden!("digests.txt");
    for (name, rows, hex) in [
        ("empty", vec![], golden!("empty.hex")),
        (
            "sorted_three_rows",
            vec![evid, fcst, obl],
            golden!("sorted_three_rows.hex"),
        ),
    ] {
        let anchor = Anchor::new(rows).unwrap();
        assert_eq!(anchor.encode(), bytes(hex), "{name}");
        assert_eq!(Anchor::decode(&bytes(hex)).unwrap(), anchor, "{name}");
        let line = format!("{name} {}", anchor.digest().to_hex());
        assert!(digests.lines().any(|l| l == line), "{line}");
    }
    for (name, hex) in [
        ("noncanonical_order", golden!("noncanonical_order.hex")),
        ("duplicate_cell", golden!("duplicate_cell.hex")),
        ("short", golden!("short.hex")),
        ("trailing", golden!("trailing.hex")),
        ("cell_zero", golden!("cell_zero.hex")),
    ] {
        let error = Anchor::decode(&bytes(hex)).unwrap_err();
        assert_eq!(error.code(), RefusalCode(218), "{name}");
    }
    for rows in [vec![fcst, evid, obl], vec![evid, evid, obl]] {
        assert_eq!(Anchor::new(rows).unwrap_err().code(), RefusalCode(218));
    }
}

#[test]
fn anchor_rejects_bad_lengths_and_cells_before_allocation() {
    let good = Anchor::new(vec![(CELL_EVID, 3, Digest32([1; 32]))])
        .unwrap()
        .encode();
    for n in 0..good.len() {
        assert!(Anchor::decode(&good[..n]).is_err(), "{n}");
    }
    let mut extra = good.clone();
    extra.push(0);
    assert_eq!(
        Anchor::decode(&extra).unwrap_err(),
        AnchorError::Trailing { extra: 1 }
    );
    for cell in [0u16, 9, u16::MAX] {
        let mut bytes = good.clone();
        bytes[4..6].copy_from_slice(&cell.to_le_bytes());
        assert_eq!(Anchor::decode(&bytes).unwrap_err().code(), RefusalCode(218));
    }
    let mut huge = good;
    huge[..4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(Anchor::decode(&huge), Err(AnchorError::CountMismatch));
}

#[test]
fn anchor_roundtrip_and_mutation_properties() {
    let mut seed = 0x5eed_0030_u64;
    fn next(s: &mut u64) -> u64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s
    }
    for _ in 0..10_000 {
        let mut rows = Vec::new();
        for n in 1..=8 {
            if next(&mut seed) & 1 == 0 {
                rows.push((
                    LedgerCell::new(n).unwrap(),
                    next(&mut seed),
                    Digest32([next(&mut seed) as u8; 32]),
                ));
            }
        }
        let anchor = Anchor::new(rows).unwrap();
        let mut bytes = anchor.encode();
        assert_eq!(Anchor::decode(&bytes).unwrap(), anchor);
        let idx = (next(&mut seed) as usize) % bytes.len();
        bytes[idx] ^= next(&mut seed) as u8;
        if let Ok(decoded) = Anchor::decode(&bytes) {
            assert_eq!(decoded.encode(), bytes);
        }
    }
}

#[test]
fn spatial_ids_have_row_major_order() {
    assert!(TileId { y: -1, x: 100 } < TileId { y: 0, x: -100 });
    let tile = TileId { y: 0, x: 0 };
    assert!(
        CellId {
            tile,
            row: 1,
            col: 100
        } < CellId {
            tile,
            row: 2,
            col: 0
        }
    );
    for pair in Milestone::ALL.windows(2) {
        assert!(pair[0] < pair[1]);
    }
    for m in Milestone::ALL {
        assert_eq!(m.as_str().parse::<Milestone>().unwrap(), *m);
    }
    assert!("M5".parse::<Milestone>().is_err());
}

#[test]
fn footprints_and_oracles_differ_in_every_field() {
    let (a, b) = (Digest32([1; 32]), Digest32([2; 32]));
    let footprint = |landbase, atoms, granularity| FootprintRef {
        landbase: LandbaseId(landbase),
        atoms,
        granularity,
    };
    let exact = |faces| FootprintGranularity::ExactFaces { faces };
    let envelope = |faces, area_slack_cm2| FootprintGranularity::ConservativeEnvelope {
        faces,
        area_slack_cm2,
    };
    let all = [
        footprint(a, a, exact(a)),
        footprint(b, a, exact(a)),
        footprint(a, b, exact(a)),
        footprint(a, a, exact(b)),
        footprint(a, a, envelope(a, 0)),
        footprint(a, a, envelope(b, 0)),
        footprint(a, a, envelope(a, 1)),
    ];
    for (i, x) in all.iter().enumerate() {
        for (j, y) in all.iter().enumerate() {
            assert_eq!(x == y, i == j, "{i} {j}");
        }
    }
    let tool = OracleId::Tool {
        row: "FF-ORA-00".into(),
    };
    let published = OracleId::Published {
        source: SourceId::new("FF-ORA-00").unwrap(),
    };
    assert_ne!(tool, published);
}
