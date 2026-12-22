use std::ffi::CStr;
use std::net::Ipv4Addr;

use dnsc_core::error::DnsError;
use dnsc_core::model::{Adapter, AdapterKind};
use windows_sys::Win32::Foundation::{ERROR_BUFFER_OVERFLOW, ERROR_NO_DATA, NO_ERROR};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_INCLUDE_GATEWAYS, GetAdaptersAddresses, GetIfEntry2, IF_TYPE_ETHERNET_CSMACD,
    IF_TYPE_IEEE80211, IF_TYPE_SOFTWARE_LOOPBACK, IF_TYPE_TUNNEL, IP_ADAPTER_ADDRESSES_LH,
    IP_ADAPTER_UNICAST_ADDRESS_LH, MIB_IF_ROW2,
};
use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_UNSPEC, SOCKADDR_IN};

pub(crate) fn list_adapters() -> Result<Vec<Adapter>, DnsError> {
    let mut size: u32 = 16 * 1024;

    loop {
        // u64 elements keep the buffer aligned for the structures written into it.
        let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
        let first = buffer.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();

        // SAFETY: `first` points to at least `size` writable bytes.
        let code = unsafe {
            GetAdaptersAddresses(
                u32::from(AF_UNSPEC),
                GAA_FLAG_INCLUDE_GATEWAYS,
                std::ptr::null(),
                first,
                &mut size,
            )
        };

        match code {
            // SAFETY: on success the buffer holds a linked list that lives as long as `buffer`.
            NO_ERROR => return Ok(unsafe { read_list(first) }),
            ERROR_BUFFER_OVERFLOW => continue,
            ERROR_NO_DATA => return Ok(Vec::new()),
            other => return Err(DnsError::Os(other)),
        }
    }
}

/// # Safety
/// `next` must be null or point into a list filled by `GetAdaptersAddresses`.
unsafe fn read_list(mut next: *const IP_ADAPTER_ADDRESSES_LH) -> Vec<Adapter> {
    let mut adapters = Vec::new();

    // SAFETY: guaranteed by the caller.
    while let Some(entry) = unsafe { next.as_ref() } {
        next = entry.Next;

        if entry.IfType == IF_TYPE_SOFTWARE_LOOPBACK || entry.IfType == IF_TYPE_TUNNEL {
            continue;
        }

        // SAFETY: both strings are null terminated and owned by the list.
        let (id, name) = unsafe {
            (
                CStr::from_ptr(entry.AdapterName.cast())
                    .to_string_lossy()
                    .into_owned(),
                wide_to_string(entry.FriendlyName),
            )
        };

        let mut row = MIB_IF_ROW2 {
            InterfaceLuid: entry.Luid,
            ..Default::default()
        };

        // SAFETY: `row` is a valid row identified by its LUID.
        let found = unsafe { GetIfEntry2(&mut row) } == NO_ERROR;
        let hardware = found && row.InterfaceAndOperStatusFlags._bitfield & 1 != 0;

        adapters.push(Adapter {
            id,
            name,
            kind: kind_of(entry.IfType, hardware),
            up: entry.OperStatus == IfOperStatusUp,
            has_gateway: !entry.FirstGatewayAddress.is_null(),
            metric: entry.Ipv4Metric,
            // SAFETY: the address list belongs to the same buffer.
            ipv4: unsafe { first_ipv4(entry.FirstUnicastAddress) },
        });
    }

    adapters
}

/// # Safety
/// `text` must be a null-terminated UTF-16 string.
pub(super) unsafe fn wide_to_string(text: *const u16) -> String {
    if text.is_null() {
        return String::new();
    }

    // SAFETY: guaranteed by the caller.
    unsafe {
        let length = (0..).take_while(|&index| *text.add(index) != 0).count();

        String::from_utf16_lossy(std::slice::from_raw_parts(text, length))
    }
}

/// # Safety
/// `next` must be null or point into a list filled by `GetAdaptersAddresses`.
unsafe fn first_ipv4(mut next: *const IP_ADAPTER_UNICAST_ADDRESS_LH) -> Option<Ipv4Addr> {
    // SAFETY: guaranteed by the caller.
    while let Some(entry) = unsafe { next.as_ref() } {
        next = entry.Next;

        // SAFETY: the socket address is valid for as long as the list.
        let address = unsafe { entry.Address.lpSockaddr.cast::<SOCKADDR_IN>().as_ref() }?;

        if address.sin_family == AF_INET {
            // SAFETY: every member of the union covers the same four bytes.
            let bits = unsafe { address.sin_addr.S_un.S_addr };

            return Some(Ipv4Addr::from(bits.to_ne_bytes()));
        }
    }

    None
}

/// TAP VPNs and virtual switches report an Ethernet type, so only hardware counts as physical.
pub(super) fn kind_of(if_type: u32, hardware: bool) -> AdapterKind {
    match if_type {
        IF_TYPE_ETHERNET_CSMACD if hardware => AdapterKind::Wired,
        IF_TYPE_IEEE80211 if hardware => AdapterKind::Wireless,
        _ => AdapterKind::Other,
    }
}

#[cfg(test)]
mod tests {
    use dnsc_core::model::AdapterKind;

    use super::*;

    #[test]
    fn kind_comes_from_the_interface_type_not_the_name() {
        assert_eq!(kind_of(6, true), AdapterKind::Wired);
        assert_eq!(kind_of(71, true), AdapterKind::Wireless);
        assert_eq!(kind_of(53, true), AdapterKind::Other);
        assert_eq!(kind_of(6, false), AdapterKind::Other);
    }

    #[test]
    fn lists_this_machine_adapters() {
        let adapters = list_adapters().unwrap();

        assert!(adapters.iter().any(|adapter| adapter.up));
        assert!(adapters.iter().all(|adapter| adapter.id.starts_with('{')));
    }
}
