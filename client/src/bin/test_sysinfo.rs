use std::collections::HashMap;

#[repr(C)]
struct IP_ADAPTER_ADDRESSES {
    alignment: u64,
    next: *mut IP_ADAPTER_ADDRESSES,
    adapter_name: *mut i8,
    first_unicast_address: *mut IP_ADAPTER_UNICAST_ADDRESS,
    first_anycast_address: *mut std::ffi::c_void,
    first_multicast_address: *mut std::ffi::c_void,
    first_dns_server_address: *mut std::ffi::c_void,
    dns_suffix: *mut u16,
    description: *mut u16,
    friendly_name: *mut u16,
    physical_address: [u8; 8],
    physical_address_length: u32,
}

#[repr(C)]
struct IP_ADAPTER_UNICAST_ADDRESS {
    alignment: u64,
    next: *mut IP_ADAPTER_UNICAST_ADDRESS,
    address: SOCKET_ADDRESS,
}

#[repr(C)]
struct SOCKET_ADDRESS {
    lp_sockaddr: *mut sockaddr,
    i_sockaddr_length: i32,
}

#[repr(C)]
struct sockaddr {
    sa_family: u16,
    sa_data: [i8; 14],
}

#[repr(C)]
struct sockaddr_in {
    sin_family: u16,
    sin_port: u16,
    sin_addr: in_addr,
    sin_zero: [i8; 8],
}

#[repr(C)]
struct in_addr {
    s_addr: u32,
}

#[repr(C)]
struct sockaddr_in6 {
    sin6_family: u16,
    sin6_port: u16,
    sin6_flowinfo: u32,
    sin6_addr: in6_addr,
    sin6_scope_id: u32,
}

#[repr(C)]
struct in6_addr {
    s6_addr: [u8; 16],
}

unsafe fn sockaddr_to_ip(lp_sockaddr: *mut sockaddr) -> Option<String> {
    if lp_sockaddr.is_null() {
        return None;
    }
    let family = unsafe { (*lp_sockaddr).sa_family };
    if family == 2 { // AF_INET (IPv4)
        let addr_in = lp_sockaddr as *const sockaddr_in;
        let bytes = unsafe { (*addr_in).sin_addr.s_addr.to_ne_bytes() };
        Some(format!("{}.{}.{}.{}", bytes[0], bytes[1], bytes[2], bytes[3]))
    } else if family == 23 { // AF_INET6 (IPv6)
        let addr_in6 = lp_sockaddr as *const sockaddr_in6;
        let bytes = unsafe { (*addr_in6).sin6_addr.s6_addr };
        let mut parts = Vec::new();
        for chunk in bytes.chunks(2) {
            parts.push(format!("{:x}", ((chunk[0] as u16) << 8) | chunk[1] as u16));
        }
        Some(parts.join(":"))
    } else {
        None
    }
}

fn get_adapter_ips() -> HashMap<String, Vec<String>> {
    let mut map = HashMap::new();

    #[cfg(target_os = "windows")]
    {
        // On MSVC Windows, rustc might require the iphlpapi library to be linked explicitly.
        // We can use #[link(name = "iphlpapi")] directly on the extern block!
        #[link(name = "iphlpapi")]
        unsafe extern "system" {
            fn GetAdaptersAddresses(
                family: u32,
                flags: u32,
                reserved: *mut std::ffi::c_void,
                addresses: *mut std::ffi::c_void,
                size: *mut u32,
            ) -> u32;
        }

        let mut size = 15000u32;
        let mut buf = vec![0u8; size as usize];
        let mut ret = unsafe {
            GetAdaptersAddresses(
                0, // AF_UNSPEC (IPv4 and IPv6)
                0, // GAA_FLAG_DEFAULT
                std::ptr::null_mut(),
                buf.as_mut_ptr() as *mut std::ffi::c_void,
                &mut size,
            )
        };

        if ret == 111 { // ERROR_BUFFER_OVERFLOW
            buf.resize(size as usize, 0);
            ret = unsafe {
                GetAdaptersAddresses(
                    0,
                    0,
                    std::ptr::null_mut(),
                    buf.as_mut_ptr() as *mut std::ffi::c_void,
                    &mut size,
                )
            };
        }

        if ret == 0 { // NO_ERROR
            let mut curr = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES;
            while !curr.is_null() {
                unsafe {
                    let phys_len = (*curr).physical_address_length as usize;
                    if phys_len > 0 {
                        let phys_addr = (*curr).physical_address;
                        let mac_bytes = &phys_addr[..phys_len.min(8)];
                        let mac_str = mac_bytes
                            .iter()
                            .map(|b| format!("{:02x}", b))
                            .collect::<Vec<String>>()
                            .join(":");
                        
                        let mut ips = Vec::new();
                        let mut unicast = (*curr).first_unicast_address;
                        while !unicast.is_null() {
                            let sockaddr_ptr = (*unicast).address.lp_sockaddr;
                            if let Some(ip) = sockaddr_to_ip(sockaddr_ptr) {
                                ips.push(ip);
                            }
                            unicast = (*unicast).next;
                        }

                        if !ips.is_empty() {
                            map.insert(mac_str.to_lowercase(), ips);
                        }
                    }
                    curr = (*curr).next;
                }
            }
        }
    }

    map
}

fn main() {
    let map = get_adapter_ips();
    for (mac, ips) in map {
        println!("MAC: {} -> IPs: {:?}", mac, ips);
    }
}
