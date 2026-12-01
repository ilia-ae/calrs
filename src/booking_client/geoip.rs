//! ilia fork (`crate::booking_client`): where a guest's IP address is, from
//! local MaxMind DB files (DB-IP's "IP to City Lite" and "IP to ASN Lite",
//! CC BY 4.0: every place that shows a location credits "IP geolocation by
//! DB-IP"). No network call per request: the role downloads the files
//! monthly and replaces them by an atomic rename.
//!
//! `CALRS_GEOIP_CITY_DB` and `CALRS_GEOIP_ASN_DB` name the files, read once.
//! Each lookup opens the file again with `mmap` (cheap: the OS keeps the
//! pages), so a replaced file is used from the next booking on without a
//! restart; the old mapping stays valid because a rename never truncates the
//! file it replaces. Unset, missing or unreadable: no location, one warning
//! per file, never a refused booking. Private, loopback, link-local, CGNAT
//! and other non-public addresses are never looked up.

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::Deserialize;

/// The variable naming the city database.
pub(crate) const CITY_ENV: &str = "CALRS_GEOIP_CITY_DB";
/// The variable naming the ASN database.
pub(crate) const ASN_ENV: &str = "CALRS_GEOIP_ASN_DB";
/// The longest name kept from a database, in characters.
pub(crate) const NAME_MAX: usize = 100;

/// The languages a country name is kept in: the ones calrs ships that the
/// database may carry (`pt` is DB-IP's `pt-BR`).
const NAME_LANGS: [&str; 10] = ["de", "en", "es", "et", "fr", "it", "nl", "pl", "pt", "ru"];

/// Where an address is, as the databases said at booking time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Geo {
    /// ISO 3166-1 alpha-2, upper case.
    pub(crate) country_code: Option<String>,
    /// The country's English name.
    pub(crate) country: Option<String>,
    /// The country's name in the other shipped languages the database has.
    pub(crate) country_names: BTreeMap<String, String>,
    /// The first subdivision (state, emirate, region).
    pub(crate) region: Option<String>,
    pub(crate) city: Option<String>,
    pub(crate) asn: Option<u32>,
    /// The autonomous system's organization.
    pub(crate) network: Option<String>,
}

impl Geo {
    /// Whether the city database said anything.
    pub(crate) fn located(&self) -> bool {
        self.country_code.is_some() || self.country.is_some() || self.city.is_some()
    }

    pub(crate) fn is_empty(&self) -> bool {
        !self.located() && self.asn.is_none() && self.network.is_none()
    }

    /// The country's name in `lang` (its base language too), else English,
    /// else the code.
    pub(crate) fn country_in(&self, lang: &str) -> Option<String> {
        let base = lang.split('-').next().unwrap_or(lang);
        self.country_names
            .get(lang)
            .or_else(|| self.country_names.get(base))
            .cloned()
            .or_else(|| self.country.clone())
            .or_else(|| self.country_code.clone())
    }
}

/// The two database files, when configured.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Paths {
    pub(crate) city: Option<PathBuf>,
    pub(crate) asn: Option<PathBuf>,
}

impl Paths {
    fn any(&self) -> bool {
        self.city.is_some() || self.asn.is_some()
    }
}

fn from_env() -> &'static Paths {
    static PATHS: OnceLock<Paths> = OnceLock::new();
    PATHS.get_or_init(|| {
        let var = |name| {
            std::env::var_os(name)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        Paths {
            city: var(CITY_ENV),
            asn: var(ASN_ENV),
        }
    })
}

#[cfg(test)]
thread_local! {
    static TEST_PATHS: std::cell::RefCell<Option<Paths>> = const { std::cell::RefCell::new(None) };
}

/// Tests: use these files on this thread until the guard drops (a
/// `#[tokio::test]` runs on one thread; the lookup reads the paths before it
/// leaves for the blocking pool). Tests never read the environment.
#[cfg(test)]
pub(crate) fn test_paths(paths: Paths) -> TestPaths {
    TEST_PATHS.with(|p| *p.borrow_mut() = Some(paths));
    TestPaths
}

#[cfg(test)]
pub(crate) struct TestPaths;

#[cfg(test)]
impl Drop for TestPaths {
    fn drop(&mut self) {
        TEST_PATHS.with(|p| *p.borrow_mut() = None);
    }
}

/// The configured files (in tests: the guard's, else none).
pub(crate) fn configured() -> Paths {
    #[cfg(test)]
    {
        TEST_PATHS.with(|p| p.borrow().clone()).unwrap_or_default()
    }
    #[cfg(not(test))]
    {
        from_env().clone()
    }
}

/// `calrs serve`'s startup line: which databases are configured, and a
/// warning for a configured file that cannot be opened now.
pub(crate) fn describe() -> String {
    let paths = from_env();
    let one = |p: &Option<PathBuf>| match p {
        None => "off".to_string(),
        Some(p) if p.is_file() => p.display().to_string(),
        Some(p) => format!("{} (not readable)", p.display()),
    };
    format!("city {}, asn {}", one(&paths.city), one(&paths.asn))
}

/// Whether `ip` is worth looking up: a public unicast address.
pub(crate) fn is_public(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => public_v4(v4),
        IpAddr::V6(v6) => public_v6(v6),
    }
}

fn public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_unspecified()
        || ip.is_multicast()
        || a == 0
        // 100.64.0.0/10, carrier-grade NAT (RFC 6598).
        || (a == 100 && (64..128).contains(&b))
        // 198.18.0.0/15, benchmarking (RFC 2544).
        || (a == 198 && (b == 18 || b == 19))
        // 192.0.0.0/24, protocol assignments (RFC 6890).
        || (a == 192 && b == 0 && ip.octets()[2] == 0)
        // 240.0.0.0/4, reserved.
        || a >= 240)
}

fn public_v6(ip: Ipv6Addr) -> bool {
    let s = ip.segments();
    !(ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        // fc00::/7, unique local.
        || (s[0] & 0xfe00) == 0xfc00
        // fe80::/10, link-local.
        || (s[0] & 0xffc0) == 0xfe80
        // 2001:db8::/32, documentation.
        || (s[0] == 0x2001 && s[1] == 0x0db8)
        // 100::/64, discard only.
        || (s[0] == 0x0100 && s[1] == 0 && s[2] == 0 && s[3] == 0))
}

#[derive(Deserialize, Default)]
struct Names {
    #[serde(default)]
    names: BTreeMap<String, String>,
}

#[derive(Deserialize, Default)]
struct Country {
    #[serde(default)]
    iso_code: Option<String>,
    #[serde(default)]
    names: BTreeMap<String, String>,
}

#[derive(Deserialize, Default)]
struct CityRecord {
    #[serde(default)]
    city: Names,
    #[serde(default)]
    country: Country,
    #[serde(default)]
    subdivisions: Vec<Names>,
}

#[derive(Deserialize, Default)]
struct AsnRecord {
    #[serde(default)]
    autonomous_system_number: Option<u32>,
    #[serde(default)]
    autonomous_system_organization: Option<String>,
}

/// A name from a database, on one line and capped; `None` when empty.
fn name(value: Option<&String>) -> Option<String> {
    value
        .map(|v| crate::telegram::text::clean(v, NAME_MAX))
        .filter(|v| !v.is_empty())
}

/// Warn once per database kind that a configured file cannot be used.
fn warn_once(kind: &'static str, path: &Path, error: &dyn std::fmt::Display) {
    use std::sync::Once;
    static CITY: Once = Once::new();
    static ASN: Once = Once::new();
    let once = if kind == "city" { &CITY } else { &ASN };
    once.call_once(|| {
        tracing::warn!(
            database = kind,
            path = %path.display(),
            error = %error,
            "GeoIP database cannot be read; bookings are recorded without a location"
        );
    });
}

/// Open a database by mapping it. A `None` for a file that cannot be used,
/// with one warning.
fn open(kind: &'static str, path: &Path) -> Option<maxminddb::Reader<maxminddb::Mmap>> {
    // SAFETY: the mapping lives only for this lookup. The role replaces the
    // file by renaming a new one over it, which leaves the mapped inode
    // untouched; nothing writes or truncates a database in place.
    match unsafe { maxminddb::Reader::open_mmap(path) } {
        Ok(reader) => Some(reader),
        Err(e) => {
            warn_once(kind, path, &e);
            None
        }
    }
}

fn city_into(geo: &mut Geo, rec: CityRecord) {
    geo.country_code = rec
        .country
        .iso_code
        .filter(|c| c.len() == 2 && c.bytes().all(|b| b.is_ascii_alphabetic()))
        .map(|c| c.to_ascii_uppercase());
    geo.country = name(rec.country.names.get("en"));
    for lang in NAME_LANGS {
        let key = if lang == "pt" { "pt-BR" } else { lang };
        let found = rec
            .country
            .names
            .get(lang)
            .or_else(|| rec.country.names.get(key));
        if let Some(n) = name(found) {
            if lang != "en" && Some(&n) != geo.country.as_ref() {
                geo.country_names.insert(lang.to_string(), n);
            }
        }
    }
    geo.city = english(&rec.city);
    geo.region = rec.subdivisions.first().and_then(english);
}

/// A place's English name, else whichever the database has.
fn english(n: &Names) -> Option<String> {
    name(n.names.get("en")).or_else(|| name(n.names.values().next()))
}

/// Look `ip` up in the databases at `paths`. Blocking (file opens): call
/// it from `spawn_blocking`.
pub(crate) fn lookup(paths: &Paths, ip: IpAddr) -> Geo {
    let ip = ip.to_canonical();
    let mut geo = Geo::default();
    if !is_public(ip) {
        return geo;
    }
    if let Some(path) = &paths.city {
        if let Some(reader) = open("city", path) {
            match reader.lookup(ip).and_then(|r| r.decode::<CityRecord>()) {
                Ok(Some(rec)) => city_into(&mut geo, rec),
                Ok(None) => {}
                Err(e) => warn_once("city", path, &e),
            }
        }
    }
    if let Some(path) = &paths.asn {
        if let Some(reader) = open("asn", path) {
            match reader.lookup(ip).and_then(|r| r.decode::<AsnRecord>()) {
                Ok(Some(rec)) => {
                    geo.asn = rec.autonomous_system_number.filter(|n| *n > 0);
                    geo.network = name(rec.autonomous_system_organization.as_ref());
                }
                Ok(None) => {}
                Err(e) => warn_once("asn", path, &e),
            }
        }
    }
    geo
}

/// Where `ip` is, by the configured databases; nothing when none is
/// configured, the address is not public, or the lookup fails. The files
/// are read on the blocking pool; call this before a transaction starts.
pub(crate) async fn locate(ip: Option<&str>) -> Geo {
    let Some(ip) = ip.and_then(|ip| ip.parse::<IpAddr>().ok()) else {
        return Geo::default();
    };
    let paths = configured();
    if !paths.any() || !is_public(ip) {
        return Geo::default();
    }
    tokio::task::spawn_blocking(move || lookup(&paths, ip))
        .await
        .unwrap_or_default()
}

#[cfg(test)]
pub(crate) mod writer;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_addresses_only() {
        for ip in [
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "127.0.0.1",
            "169.254.1.1",
            "100.64.0.1",
            "100.127.255.254",
            "0.1.2.3",
            "255.255.255.255",
            "224.0.0.1",
            "192.0.2.1",
            "198.18.0.1",
            "240.0.0.1",
            "::1",
            "::",
            "fd00::1",
            "fe80::1",
            "2001:db8::1",
            "ff02::1",
            "::ffff:10.0.0.1",
            "::ffff:127.0.0.1",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip}");
        }
        for ip in [
            "94.200.1.2",
            "8.8.8.8",
            "100.128.0.1",
            "2a00:1450:4001::1",
            "::ffff:94.200.1.2",
        ] {
            assert!(is_public(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn the_fixtures_resolve() {
        let paths = writer::fixture_paths();
        let dubai = lookup(&paths, "94.200.1.2".parse().unwrap());
        assert_eq!(dubai.country_code.as_deref(), Some("AE"));
        assert_eq!(dubai.country.as_deref(), Some("United Arab Emirates"));
        assert_eq!(dubai.region.as_deref(), Some("Dubai"));
        assert_eq!(dubai.city.as_deref(), Some("Dubai (Al Sufouh)"));
        assert_eq!(dubai.asn, Some(15802));
        assert_eq!(
            dubai.network.as_deref(),
            Some("Emirates Integrated Telecommunications Company PJSC")
        );
        assert_eq!(
            dubai.country_in("ru").as_deref(),
            Some("Объединенные Арабские Эмираты")
        );
        assert_eq!(
            dubai.country_in("pt").as_deref(),
            Some("Emirados Árabes Unidos")
        );
        assert_eq!(
            dubai.country_in("de-formal").as_deref(),
            Some("Vereinigte Arabische Emirate")
        );
        // No Estonian name: English.
        assert_eq!(
            dubai.country_in("et").as_deref(),
            Some("United Arab Emirates")
        );
        // An IPv4-mapped IPv6 address is the IPv4 one.
        assert_eq!(lookup(&paths, "::ffff:94.200.1.2".parse().unwrap()), dubai);
        let frankfurt = lookup(&paths, "2a00:1450:4001::1".parse().unwrap());
        assert_eq!(frankfurt.country_code.as_deref(), Some("DE"));
        assert_eq!(frankfurt.city.as_deref(), Some("Frankfurt am Main"));
        assert_eq!(frankfurt.asn, Some(15169));
        // The ASN database knows a network the city one does not.
        let yandex = lookup(&paths, "77.88.8.8".parse().unwrap());
        assert!(!yandex.located());
        assert_eq!(yandex.network.as_deref(), Some("YANDEX LLC"));
        // Unknown and private addresses: nothing.
        assert!(lookup(&paths, "8.8.8.8".parse().unwrap()).is_empty());
        assert!(lookup(&paths, "10.0.0.1".parse().unwrap()).is_empty());
    }

    #[test]
    fn missing_or_broken_files_give_nothing() {
        let dir = std::env::temp_dir().join(format!("calrs-geoip-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let broken = dir.join("broken.mmdb");
        std::fs::write(&broken, b"not a database").unwrap();
        let paths = Paths {
            city: Some(dir.join("missing.mmdb")),
            asn: Some(broken),
        };
        assert!(lookup(&paths, "94.200.1.2".parse().unwrap()).is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn locate_uses_the_configured_files() {
        assert!(
            locate(Some("94.200.1.2")).await.is_empty(),
            "none configured"
        );
        let _g = test_paths(writer::fixture_paths());
        let geo = locate(Some("94.200.1.2")).await;
        assert_eq!(geo.city.as_deref(), Some("Dubai (Al Sufouh)"));
        assert!(locate(Some("127.0.0.1")).await.is_empty());
        assert!(locate(Some("unknown")).await.is_empty());
        assert!(locate(None).await.is_empty());
    }

    /// A file replaced by a rename (the role's monthly update) is read at
    /// the next lookup.
    #[tokio::test]
    async fn a_replaced_file_is_read_at_the_next_lookup() {
        let dir = std::env::temp_dir().join(format!("calrs-geoip-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let city = dir.join("city.mmdb");
        let asn = writer::fixture_paths().asn.unwrap();
        std::fs::copy(&asn, &city).unwrap();
        let _g = test_paths(Paths {
            city: Some(city.clone()),
            asn: None,
        });
        assert!(!locate(Some("94.200.1.2")).await.located());
        let next = dir.join("city.mmdb.new");
        std::fs::copy(writer::fixture_paths().city.unwrap(), &next).unwrap();
        std::fs::rename(&next, &city).unwrap();
        assert!(locate(Some("94.200.1.2")).await.located());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
