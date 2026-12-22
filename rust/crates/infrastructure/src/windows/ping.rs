use std::net::Ipv4Addr;

use windows_sys::Win32::NetworkManagement::IpHelper::{
    ICMP_ECHO_REPLY, IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho,
};

/// Round-trip time in milliseconds, or `None` when there is no reply within five seconds.
pub fn ping(address: Ipv4Addr) -> Option<u32> {
    let data = [0u8; 32];
    // u64 elements keep the reply aligned.
    let mut reply = [0u64; 32];

    // SAFETY: the handle is closed below, and both buffers have the sizes passed.
    unsafe {
        let handle = IcmpCreateFile();

        if handle as isize == -1 {
            return None;
        }

        let replies = IcmpSendEcho(
            handle,
            u32::from_ne_bytes(address.octets()),
            data.as_ptr().cast(),
            data.len() as u16,
            std::ptr::null(),
            reply.as_mut_ptr().cast(),
            size_of_val(&reply) as u32,
            5_000,
        );
        IcmpCloseHandle(handle);

        let echo = &*reply.as_ptr().cast::<ICMP_ECHO_REPLY>();

        (replies > 0 && echo.Status == 0).then_some(echo.RoundTripTime)
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    #[test]
    fn the_loopback_answers() {
        assert!(ping(Ipv4Addr::LOCALHOST).is_some());
    }

    #[test]
    fn gives_up_after_five_seconds_like_the_old_app() {
        let started = std::time::Instant::now();

        // A documentation address: nothing answers it.
        assert_eq!(ping(Ipv4Addr::new(192, 0, 2, 1)), None);
        assert!(started.elapsed().as_secs() < 7);
    }
}
