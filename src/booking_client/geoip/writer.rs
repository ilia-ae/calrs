//! Tests only: a minimal MaxMind DB writer and the two fixture databases it
//! makes, `tests/fixtures/geoip/city-test.mmdb` and `asn-test.mmdb` (a few
//! KB each, committed). They carry the record layout of DB-IP's "IP to City
//! Lite" and "IP to ASN Lite" (read from the 2026-12 files): `city.names`,
//! `country.iso_code` and `country.names` (`pt-BR`, not `pt`),
//! `subdivisions[0].names`, `location`; `autonomous_system_number` and
//! `autonomous_system_organization`. The values are the real files' answers
//! for the addresses below, so the fixture is DB-IP data under CC BY 4.0.
//!
//! The format (MaxMind DB 2.0): a binary search tree over the address bits
//! (IPv6 tree, IPv4 at `::a.b.c.d`), 24-bit records, sixteen zero bytes,
//! the data section, then `\xAB\xCD\xEFMaxMind.com` and the metadata map.
//! `fixtures_are_what_the_writer_makes` checks the committed files byte for
//! byte; to remake them after a change here, run
//! `CALRS_WRITE_GEOIP_FIXTURES=1 cargo test --locked fixtures_are_what_the_writer_makes`.

use std::net::IpAddr;
use std::path::PathBuf;

use super::Paths;

/// A data section value.
pub(crate) enum V {
    Map(Vec<(&'static str, V)>),
    Str(&'static str),
    U16(u16),
    U32(u32),
    U64(u64),
    Bool(bool),
    F64(f64),
    Arr(Vec<V>),
}

fn control(out: &mut Vec<u8>, kind: u8, size: usize) {
    let (top, extended) = if kind <= 7 {
        (kind, None)
    } else {
        (0, Some(kind - 7))
    };
    let (bits, extra): (u8, Vec<u8>) = if size < 29 {
        (size as u8, vec![])
    } else if size < 29 + 256 {
        (29, vec![(size - 29) as u8])
    } else {
        (30, ((size - 285) as u16).to_be_bytes().to_vec())
    };
    out.push((top << 5) | bits);
    out.extend(extended);
    out.extend(extra);
}

fn unsigned(out: &mut Vec<u8>, kind: u8, value: u64) {
    let bytes = value.to_be_bytes();
    let skip = bytes.iter().take_while(|b| **b == 0).count();
    control(out, kind, 8 - skip);
    out.extend(&bytes[skip..]);
}

fn encode(out: &mut Vec<u8>, v: &V) {
    match v {
        V::Map(pairs) => {
            control(out, 7, pairs.len());
            for (k, v) in pairs {
                encode(out, &V::Str(k));
                encode(out, v);
            }
        }
        V::Str(s) => {
            control(out, 2, s.len());
            out.extend(s.as_bytes());
        }
        V::U16(n) => unsigned(out, 5, u64::from(*n)),
        V::U32(n) => unsigned(out, 6, u64::from(*n)),
        V::U64(n) => unsigned(out, 9, *n),
        V::Bool(b) => control(out, 14, usize::from(*b)),
        V::F64(f) => {
            control(out, 3, 8);
            out.extend(f.to_be_bytes());
        }
        V::Arr(items) => {
            control(out, 11, items.len());
            for item in items {
                encode(out, item);
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Rec {
    Empty,
    Node(usize),
    Data(usize),
}

/// A database: `(network, prefix length, record)`, IPv6 tree.
pub(crate) fn database(kind: &'static str, networks: Vec<(&str, u8, V)>) -> Vec<u8> {
    let mut nodes: Vec<[Rec; 2]> = vec![[Rec::Empty; 2]];
    let mut data = Vec::new();
    for (net, prefix, record) in networks {
        let (bits, prefix) = match net.parse::<IpAddr>().unwrap() {
            IpAddr::V4(v4) => (u128::from(u32::from(v4)), prefix + 96),
            IpAddr::V6(v6) => (u128::from(v6), prefix),
        };
        let offset = data.len();
        encode(&mut data, &record);
        let mut node = 0;
        for i in 0..prefix {
            let bit = ((bits >> (127 - i)) & 1) as usize;
            if i == prefix - 1 {
                nodes[node][bit] = Rec::Data(offset);
            } else {
                node = match nodes[node][bit] {
                    Rec::Node(next) => next,
                    Rec::Empty => {
                        nodes.push([Rec::Empty; 2]);
                        let next = nodes.len() - 1;
                        nodes[node][bit] = Rec::Node(next);
                        next
                    }
                    Rec::Data(_) => panic!("{net}/{prefix} is inside another network"),
                };
            }
        }
    }
    let count = nodes.len();
    let mut out = Vec::new();
    for pair in &nodes {
        for rec in pair {
            let value = match *rec {
                Rec::Empty => count,
                Rec::Node(n) => n,
                Rec::Data(offset) => count + 16 + offset,
            };
            out.extend(&(value as u32).to_be_bytes()[1..]);
        }
    }
    out.extend([0u8; 16]);
    out.extend(data);
    out.extend(b"\xAB\xCD\xEFMaxMind.com");
    encode(
        &mut out,
        &V::Map(vec![
            ("binary_format_major_version", V::U16(2)),
            ("binary_format_minor_version", V::U16(0)),
            ("build_epoch", V::U64(1_796_092_966)),
            ("database_type", V::Str(kind)),
            (
                "description",
                V::Map(vec![(
                    "en",
                    V::Str("calrs test fixture (DB-IP data, CC BY 4.0)"),
                )]),
            ),
            ("ip_version", V::U16(6)),
            (
                "languages",
                V::Arr(vec![
                    V::Str("en"),
                    V::Str("de"),
                    V::Str("pt-BR"),
                    V::Str("ru"),
                ]),
            ),
            ("node_count", V::U32(count as u32)),
            ("record_size", V::U16(24)),
        ]),
    );
    out
}

fn names(en: &'static str) -> V {
    V::Map(vec![("names", V::Map(vec![("en", V::Str(en))]))])
}

#[allow(clippy::too_many_arguments)]
fn city(
    city: &'static str,
    region: &'static str,
    code: &'static str,
    country: [(&'static str, &'static str); 4],
    eu: bool,
    lat: f64,
    lon: f64,
) -> V {
    V::Map(vec![
        ("city", names(city)),
        (
            "country",
            V::Map(vec![
                ("is_in_european_union", V::Bool(eu)),
                ("iso_code", V::Str(code)),
                (
                    "names",
                    V::Map(country.into_iter().map(|(l, n)| (l, V::Str(n))).collect()),
                ),
            ]),
        ),
        (
            "location",
            V::Map(vec![("latitude", V::F64(lat)), ("longitude", V::F64(lon))]),
        ),
        ("subdivisions", V::Arr(vec![names(region)])),
    ])
}

/// The city fixture: Dubai, Moscow, Frankfurt (IPv6).
pub(crate) fn city_db() -> Vec<u8> {
    database(
        "DBIP-City-Lite",
        vec![
            (
                "94.200.1.0",
                24,
                city(
                    "Dubai (Al Sufouh)",
                    "Dubai",
                    "AE",
                    [
                        ("de", "Vereinigte Arabische Emirate"),
                        ("en", "United Arab Emirates"),
                        ("pt-BR", "Emirados Árabes Unidos"),
                        ("ru", "Объединенные Арабские Эмираты"),
                    ],
                    false,
                    25.0898,
                    55.1528,
                ),
            ),
            (
                "5.45.207.0",
                24,
                city(
                    "Moscow (Tsentralnyy administrativnyy okrug)",
                    "Moscow",
                    "RU",
                    [
                        ("de", "Russische Föderation"),
                        ("en", "Russia"),
                        ("pt-BR", "Rússia"),
                        ("ru", "Россия"),
                    ],
                    false,
                    55.7342,
                    37.5859,
                ),
            ),
            (
                "2a00:1450:4001::",
                48,
                city(
                    "Frankfurt am Main",
                    "Hesse",
                    "DE",
                    [
                        ("de", "Deutschland"),
                        ("en", "Germany"),
                        ("pt-BR", "Alemanha"),
                        ("ru", "Германия"),
                    ],
                    true,
                    50.1109,
                    8.68213,
                ),
            ),
        ],
    )
}

fn asn(number: u32, org: &'static str) -> V {
    V::Map(vec![
        ("autonomous_system_number", V::U32(number)),
        ("autonomous_system_organization", V::Str(org)),
    ])
}

/// The ASN fixture: Emirates Integrated Telecommunications (du), Yandex,
/// Google (IPv6).
pub(crate) fn asn_db() -> Vec<u8> {
    database(
        "DBIP-ASN-Lite (compat=GeoLite2-ASN)",
        vec![
            (
                "94.200.0.0",
                14,
                asn(15802, "Emirates Integrated Telecommunications Company PJSC"),
            ),
            ("77.88.8.0", 22, asn(13238, "YANDEX LLC")),
            ("2a00:1450::", 32, asn(15169, "Google LLC")),
        ],
    )
}

fn fixture_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/geoip")
}

/// The committed fixture files.
pub(crate) fn fixture_paths() -> Paths {
    Paths {
        city: Some(fixture_dir().join("city-test.mmdb")),
        asn: Some(fixture_dir().join("asn-test.mmdb")),
    }
}

#[test]
fn fixtures_are_what_the_writer_makes() {
    let dir = fixture_dir();
    let files = [("city-test.mmdb", city_db()), ("asn-test.mmdb", asn_db())];
    if std::env::var_os("CALRS_WRITE_GEOIP_FIXTURES").is_some() {
        std::fs::create_dir_all(&dir).unwrap();
        for (name, bytes) in &files {
            std::fs::write(dir.join(name), bytes).unwrap();
        }
    }
    for (name, bytes) in &files {
        let committed = std::fs::read(dir.join(name)).unwrap();
        assert!(committed.len() < 10_000, "{name}: keep the fixture small");
        assert!(
            &committed == bytes,
            "{name} differs from the writer's output; see the module comment"
        );
        let reader = maxminddb::Reader::from_source(committed).unwrap();
        reader.verify().unwrap();
    }
}
