//! Limits how much a single address can send. Kept apart from positions on purpose: nothing
//! here says which player an address belongs to.

use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};

const WINDOW: Duration = Duration::from_secs(60);
/// Enough for several players behind one address, each sending every 10 seconds.
const REQUESTS_PER_WINDOW: u32 = 60;
/// Every new player costs as much as this many updates.
const COST_OF_JOINING: u32 = 10;

struct Usage {
    since: Instant,
    spent: u32,
}

#[derive(Default)]
pub struct Limits(HashMap<IpAddr, Usage>);

impl Limits {
    pub fn allow(&mut self, address: IpAddr, is_joining: bool, now: Instant) -> bool {
        let usage = self.0.entry(network(address)).or_insert(Usage { since: now, spent: 0 });

        if now.duration_since(usage.since) >= WINDOW {
            *usage = Usage { since: now, spent: 0 };
        }

        usage.spent = usage.spent.saturating_add(if is_joining { COST_OF_JOINING } else { 1 });
        usage.spent <= REQUESTS_PER_WINDOW
    }

    pub fn forget_outdated(&mut self, now: Instant) {
        self.0.retain(|_, usage| now.duration_since(usage.since) < WINDOW);
    }
}

/// A single connection usually has a whole /64 network of IPv6 addresses, so they count as one.
fn network(address: IpAddr) -> IpAddr {
    match address.to_canonical() {
        IpAddr::V6(v6) => IpAddr::V6((u128::from(v6) >> 64 << 64).into()),
        v4 => v4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allowed(limits: &mut Limits, address: &str, is_joining: bool, now: Instant) -> usize {
        (0..200).filter(|_| limits.allow(address.parse().unwrap(), is_joining, now)).count()
    }

    #[test]
    fn limits_each_address_and_recovers() {
        let (mut limits, start) = (Limits::default(), Instant::now());

        assert_eq!(allowed(&mut limits, "192.0.2.1", false, start), 60);
        assert_eq!(allowed(&mut limits, "192.0.2.2", true, start), 6);
        assert_eq!(allowed(&mut limits, "192.0.2.1", false, start + WINDOW), 60);

        limits.forget_outdated(start + WINDOW * 3);
        assert!(limits.0.is_empty());
    }

    #[test]
    fn counts_an_ipv6_network_as_one_address() {
        let (mut limits, start) = (Limits::default(), Instant::now());

        assert_eq!(allowed(&mut limits, "2001:db8::1", false, start), 60);
        assert_eq!(allowed(&mut limits, "2001:db8::ffff", false, start), 0);
        assert_eq!(allowed(&mut limits, "2001:db8:0:1::1", false, start), 60);
    }
}
