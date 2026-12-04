//! Source-address grouping for per-source budgets.
//!
//! One IPv4 address is one source. IPv6 sources are grouped by their /56 prefix, the block a single
//! customer site usually receives, so one host cannot multiply its budget by rotating through the
//! addresses of its own prefix. IPv4-mapped IPv6 addresses count as the IPv4 address.

use std::net::IpAddr;

/// A source group: the unit that per-source budgets are kept for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SourceGroup {
    /// Source unknown (in-process use, simulator, tests). All such requests share one group.
    Unknown,
    /// One IPv4 address.
    V4([u8; 4]),
    /// One IPv6 /56 prefix.
    V6([u8; 7]),
}

impl SourceGroup {
    /// The group of `ip`.
    pub fn of(ip: IpAddr) -> Self {
        match ip {
            IpAddr::V4(v4) => SourceGroup::V4(v4.octets()),
            IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
                Some(v4) => SourceGroup::V4(v4.octets()),
                None => {
                    let mut p = [0u8; 7];
                    p.copy_from_slice(&v6.octets()[..7]);
                    SourceGroup::V6(p)
                }
            },
        }
    }

    /// The group of an optional source.
    pub fn of_opt(ip: Option<IpAddr>) -> Self {
        ip.map_or(SourceGroup::Unknown, SourceGroup::of)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouping() {
        let a: IpAddr = "2001:db8:1:2a00::1".parse().unwrap();
        let b: IpAddr = "2001:db8:1:2aff:ffff::9".parse().unwrap();
        let c: IpAddr = "2001:db8:1:2b00::1".parse().unwrap();
        assert_eq!(SourceGroup::of(a), SourceGroup::of(b), "same /56");
        assert_ne!(SourceGroup::of(a), SourceGroup::of(c), "different /56");
        let v4: IpAddr = "192.0.2.7".parse().unwrap();
        let mapped: IpAddr = "::ffff:192.0.2.7".parse().unwrap();
        assert_eq!(SourceGroup::of(v4), SourceGroup::of(mapped));
        assert_ne!(SourceGroup::of(v4), SourceGroup::of("192.0.2.8".parse().unwrap()));
        assert_eq!(SourceGroup::of_opt(None), SourceGroup::Unknown);
    }
}
