use std::io;
use std::net::Ipv4Addr;
use std::ptr;

use windows_sys::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GetIpAddrTable, MIB_IPADDRTABLE, MIB_IPADDRROW_XP, MIB_IPADDR_DELETED,
    MIB_IPADDR_DISCONNECTED,
};

pub(crate) fn transfer_addresses() -> io::Result<Vec<Ipv4Addr>> {
    let mut bytes = 0;
    let mut status = unsafe { GetIpAddrTable(ptr::null_mut(), &mut bytes, 0) };
    for _ in 0..3 {
        if status != ERROR_INSUFFICIENT_BUFFER {
            break;
        }
        // The native table starts with a DWORD and all entries align to DWORD.
        let mut storage = vec![0u32; (bytes as usize).div_ceil(size_of::<u32>())];
        let table = storage.as_mut_ptr().cast::<MIB_IPADDRTABLE>();
        status = unsafe { GetIpAddrTable(table, &mut bytes, 0) };
        if status != 0 {
            continue;
        }
        let count = storage[0] as usize;
        let offset = std::mem::offset_of!(MIB_IPADDRTABLE, table);
        let available = (bytes as usize).min(storage.len() * size_of::<u32>());
        if count > available.saturating_sub(offset) / size_of::<MIB_IPADDRROW_XP>() {
            return Err(io::Error::other("Invalid MAC address list"));
        }
        let rows = unsafe {
            std::slice::from_raw_parts(storage.as_ptr().cast::<u8>().add(offset).cast::<MIB_IPADDRROW_XP>(), count)
        };
        let mut addresses: Vec<_> = rows
            .iter()
            .filter(|row| u32::from(row.wType) & (MIB_IPADDR_DISCONNECTED | MIB_IPADDR_DELETED) == 0)
            .map(|row| Ipv4Addr::from(row.dwAddr.to_ne_bytes()))
            .filter(Ipv4Addr::is_private)
            .collect();
        // Put the usual Windows Mobile Hotspot address first when it is present.
        addresses.sort_by_key(|ip| (*ip != Ipv4Addr::new(192, 168, 137, 1), *ip));
        addresses.dedup();
        return Ok(addresses);
    }
    Err(io::Error::from_raw_os_error(status as i32))
}
