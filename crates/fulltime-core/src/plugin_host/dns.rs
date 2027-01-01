//! Keeps plugin fetches on the public internet.
//!
//! A declared hostname says nothing about where it points: DNS can answer
//! with loopback, a LAN address, or a cloud metadata endpoint.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;

use reqwest::dns::{Addrs, Name, Resolve, Resolving};

/// Whether `ip` is a globally routable unicast address.
///
/// `std`'s `is_global` is unstable, so the special-purpose ranges are listed
/// here. IPv6 is allow-listed to `2000::/3`; IPv4-mapped and NAT64 addresses
/// are judged by the IPv4 address they carry.
pub(super) fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_v4(v4),
        IpAddr::V6(v6) => is_public_v6(v6),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    !matches!(ip.octets(),
              [0 | 10 | 127 | 224.., ..]
              | [100, 64..=127, ..]
              | [169, 254, ..]
              | [172, 16..=31, ..]
              | [192, 0, 0 | 2, _]
              | [192, 88, 99, _]
              | [192, 168, ..]
              | [198, 18 | 19, ..]
              | [198, 51, 100, _]
              | [203, 0, 113, _])
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return is_public_v4(v4);
    }
    // DNS64 networks reach IPv4-only hosts through 64:ff9b::/96.
    if let [0x64, 0xFF9B, 0, 0, 0, 0, high, low] = ip.segments() {
        return is_public_v4(Ipv4Addr::from((u32::from(high) << 16) | u32::from(low)));
    }
    let [first, second, ..] = ip.segments();
    let global_unicast = first & 0xE000 == 0x2000;
    // IETF assignments (incl. Teredo), documentation, and 6to4.
    let special = matches!((first, second),
                           (0x2001, 0..=0x01FF | 0x0DB8) | (0x2002, _) | (0x3FFF, 0..=0x0FFF));
    global_unicast && !special
}

/// The operating system's resolver.
struct SystemResolver;

impl Resolve for SystemResolver {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move {
            let addresses = tokio::net::lookup_host((name.as_str(), 0)).await?;
            Ok(Box::new(addresses.collect::<Vec<_>>().into_iter()) as Addrs)
        })
    }
}

/// Fails a whole resolution if any answer is non-public, so a mixed answer
/// can't be used to reach the private one.
pub(super) struct PublicDnsResolver {
    inner: Arc<dyn Resolve>,
}

impl PublicDnsResolver {
    /// Filters the answers of `inner`.
    pub(super) fn new(inner: Arc<dyn Resolve>) -> Self {
        Self { inner }
    }

    /// Filters the operating system's answers.
    pub(super) fn system() -> Arc<dyn Resolve> {
        Arc::new(SystemResolver)
    }
}

impl Resolve for PublicDnsResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_owned();
        let resolving = self.inner.resolve(name);
        Box::pin(async move {
            let addresses: Vec<SocketAddr> = resolving.await?.collect();
            if let Some(blocked) = addresses.iter().find(|address| !is_public_ip(address.ip())) {
                let reason = format!("{host:?} resolves to non-public address {}", blocked.ip());
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, reason).into());
            }
            Ok(Box::new(addresses.into_iter()) as Addrs)
        })
    }
}
