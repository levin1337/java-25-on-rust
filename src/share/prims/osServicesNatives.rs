//! OS service natives: `sun.net.dns.ResolverConfigurationImpl`,
//! `sun.net.spi.DefaultProxySelector`, `jdk.internal.vm.vector.VectorSupport`
//! and `sun.nio.fs.RegistryFileTypeDetector`.
//!
//! Ports the Windows implementations from JDK `src/java.base/windows/native/
//! libnet` (`ResolverConfigurationImpl.c`, `DefaultProxySelector.c`) and
//! `libnio` (`RegistryFileTypeDetector.c`) onto real Win32 APIs, plus the
//! POSIX fallbacks (`/etc/resolv.conf`, proxy environment variables).

use crate::share::{
    classfile::classLoader::ClassLoader,
    interpreter::bytecodeInterpreter::Value,
    oops::objArrayOop::ObjArrayOop,
    runtime::javaCalls::{JavaCallArguments, JavaCalls},
};
use std::io;

fn invalid(message: &'static str) -> io::Error {
    io::Error::other(message)
}

fn host_string<'a>(loader: &ClassLoader<'a>, text: &str) -> Value<'a> {
    Value::HostString(loader.storage.alloc_str(text))
}

fn int_arg(arguments: &[Value], i: usize) -> i32 {
    match arguments.get(i).copied().unwrap_or(Value::Null) {
        Value::Int(v) => v,
        Value::Long(v) => v as i32,
        _ => 0,
    }
}

fn long_arg(arguments: &[Value], i: usize) -> i64 {
    match arguments.get(i).copied().unwrap_or(Value::Null) {
        Value::Long(v) => v,
        Value::Int(v) => i64::from(v),
        _ => 0,
    }
}

fn string_arg<'a>(
    loader: &ClassLoader<'a>,
    value: Value<'a>,
) -> io::Result<Option<String>> {
    Ok(super::stringNatives::string(loader, value)?.map(|cow| cow.into_owned()))
}

/// String[] → consecutive (name, value) pairs (ExecutableRebrander props).
fn string_pairs_arg<'a>(
    loader: &ClassLoader<'a>,
    value: Value<'a>,
) -> io::Result<Vec<(String, String)>> {
    let mut strings: Vec<String> = Vec::new();
    if let Value::ObjectArray(h) = value {
        let arrays = loader.obj_arrays.borrow();
        if let Some(a) = arrays.get(h) {
            for e in &a.elements {
                if let Some(s) = string_arg(loader, *e)? {
                    strings.push(s);
                }
            }
        }
    }
    let mut out = Vec::new();
    let mut it = strings.into_iter();
    while let (Some(k), Some(v)) = (it.next(), it.next()) {
        out.push((k, v));
    }
    Ok(out)
}

fn set_static_string<'a>(
    loader: &ClassLoader<'a>,
    class: &[u8],
    field: &[u8],
    text: &str,
) -> io::Result<()> {
    if let Ok(klass) = loader.load(class)
        && let Ok(cell) = klass.staticField(field, b"Ljava/lang/String;")
    {
        cell.set(host_string(loader, text));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// sun.net.dns.ResolverConfigurationImpl
// ---------------------------------------------------------------------------

#[cfg(windows)]
mod dns_windows {
    use super::append_token;
    use std::ffi::c_void;
    use std::ptr;

    #[link(name = "iphlpapi")]
    unsafe extern "system" {
        fn GetAdaptersAddresses(
            family: u32,
            flags: u32,
            reserved: *mut c_void,
            adapters: *mut u8,
            size: *mut u32,
        ) -> u32;
        fn NotifyAddrChange(handle: *mut *mut c_void, overlapped: *mut Overlapped) -> u32;
        fn GetOverlappedResult(
            handle: *mut c_void,
            overlapped: *mut Overlapped,
            transferred: *mut u32,
            wait: i32,
        ) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateEventW(
            attributes: *const c_void,
            manual_reset: i32,
            initial_state: i32,
            name: *const u16,
        ) -> *mut c_void;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    #[link(name = "ws2_32")]
    unsafe extern "system" {
        fn WSAAddressToStringA(
            sockaddr: *const c_void,
            length: i32,
            format: *const c_void,
            buffer: *mut u8,
            buffer_length: *mut u32,
        ) -> i32;
    }
    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegOpenKeyExW(
            key: *mut c_void,
            sub_key: *const u16,
            options: u32,
            access: u32,
            result: *mut *mut c_void,
        ) -> u32;
        fn RegQueryValueExW(
            key: *mut c_void,
            name: *const u16,
            reserved: *mut c_void,
            kind: *mut u32,
            data: *mut u8,
            size: *mut u32,
        ) -> u32;
        fn RegCloseKey(key: *mut c_void) -> i32;
    }

    #[repr(C)]
    pub struct Overlapped {
        internal: usize,
        internal_high: usize,
        offset: u32,
        offset_high: u32,
        event: *mut c_void,
    }

    const ERROR_SUCCESS: u32 = 0;
    const ERROR_BUFFER_OVERFLOW: u32 = 111;
    const ERROR_IO_PENDING: u32 = 997;
    const ERROR_NO_DATA: u32 = 232;
    const AF_UNSPEC: u32 = 0;
    const GAA_FLAG_SKIP_UNICAST: u32 = 0x0001;
    const GAA_FLAG_SKIP_ANYCAST: u32 = 0x0002;
    const GAA_FLAG_SKIP_MULTICAST: u32 = 0x0004;
    const GAA_FLAG_SKIP_FRIENDLY_NAME: u32 = 0x0020;
    const IF_OPER_STATUS_UP: u32 = 1;
    const HKEY_LOCAL_MACHINE: isize = 0x8000_0002u64 as isize;
    const KEY_READ: u32 = 0x20019;

    /// Offsets into `IP_ADAPTER_ADDRESSES` / `IP_ADAPTER_DNS_SERVER_ADDRESS`
    /// (x64 layout, stable across Windows versions).
    const ADAPTER_NEXT: usize = 8;
    const ADAPTER_DNS_SERVER: usize = 48;
    const ADAPTER_DNS_SUFFIX: usize = 56;
    const ADAPTER_OPER_STATUS: usize = 104;
    const DNS_NEXT: usize = 8;
    const DNS_SOCKADDR: usize = 16;
    const DNS_SOCKADDR_LEN: usize = 24;
    const SOCKADDR_IN6_SCOPE_ID: usize = 24;

    fn read_ptr(base: *const u8, offset: usize) -> *const u8 {
        unsafe { *(base.add(offset) as *const *const u8) }
    }

    fn read_u32(base: *const u8, offset: usize) -> u32 {
        unsafe { *(base.add(offset) as *const u32) }
    }

    /// Collects (search_suffixes, nameserver_addresses) from the global
    /// Tcpip registry SearchList and from every up adapter's DNS servers,
    /// mirroring `loadConfig` in `ResolverConfigurationImpl.c`.
    pub fn load_config() -> (String, String) {
        let mut search = String::new();
        let mut servers = String::new();
        let key_path: Vec<u16> = "SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let value_name: Vec<u16> = "SearchList".encode_utf16().chain(std::iter::once(0)).collect();
        let mut key: *mut c_void = ptr::null_mut();
        let opened = unsafe {
            RegOpenKeyExW(
                HKEY_LOCAL_MACHINE as *mut c_void,
                key_path.as_ptr(),
                0,
                KEY_READ,
                &mut key,
            )
        };
        if opened == ERROR_SUCCESS && !key.is_null() {
            let mut buf = [0u16; 512];
            let mut size = (buf.len() * 2) as u32;
            let mut kind = 0u32;
            let queried = unsafe {
                RegQueryValueExW(
                    key,
                    value_name.as_ptr(),
                    ptr::null_mut(),
                    &mut kind,
                    buf.as_mut_ptr() as *mut u8,
                    &mut size,
                )
            };
            unsafe {
                RegCloseKey(key);
            }
            if queried == ERROR_SUCCESS {
                let chars = size as usize / 2;
                let text: String = buf[..chars.min(buf.len())]
                    .iter()
                    .map(|&c| char::from_u32(u32::from(c)).unwrap_or('\u{fffd}'))
                    .collect();
                let text = text.trim_end_matches('\0');
                if !text.is_empty() {
                    append_token(&mut search, text);
                }
            }
        }

        let flags = GAA_FLAG_SKIP_UNICAST
            | GAA_FLAG_SKIP_ANYCAST
            | GAA_FLAG_SKIP_MULTICAST
            | GAA_FLAG_SKIP_FRIENDLY_NAME;
        let mut size = 15360u32;
        let mut buffer = vec![0u8; size as usize];
        let mut ret = unsafe {
            GetAdaptersAddresses(AF_UNSPEC, flags, ptr::null_mut(), buffer.as_mut_ptr(), &mut size)
        };
        let mut tries = 0;
        while ret == ERROR_BUFFER_OVERFLOW && tries < 3 {
            buffer.resize(size as usize, 0);
            ret = unsafe {
                GetAdaptersAddresses(
                    AF_UNSPEC,
                    flags,
                    ptr::null_mut(),
                    buffer.as_mut_ptr(),
                    &mut size,
                )
            };
            tries += 1;
        }
        if ret != ERROR_SUCCESS && ret != ERROR_NO_DATA {
            return (search, servers);
        }

        let mut adapter = buffer.as_ptr();
        while !adapter.is_null() {
            let oper_status = unsafe { *(adapter.add(ADAPTER_OPER_STATUS) as *const u32) };
            if oper_status == IF_OPER_STATUS_UP {
                let mut dns = read_ptr(adapter, ADAPTER_DNS_SERVER);
                while !dns.is_null() {
                    let sockaddr = read_ptr(dns, DNS_SOCKADDR);
                    let sockaddr_len = read_u32(dns, DNS_SOCKADDR_LEN) as i32;
                    if !sockaddr.is_null() && sockaddr_len > 0 {
                        let family = unsafe { *(sockaddr as *const u16) };
                        // sockaddr_in6: skip link/site-local (scope id != 0).
                        let scoped_v6 = family == 23
                            && unsafe { *(sockaddr.add(SOCKADDR_IN6_SCOPE_ID) as *const u32) } != 0;
                        if !scoped_v6 {
                            let mut text = [0u8; 64];
                            let mut len = text.len() as u32;
                            let ok = unsafe {
                                WSAAddressToStringA(
                                    sockaddr as *const c_void,
                                    sockaddr_len,
                                    ptr::null(),
                                    text.as_mut_ptr(),
                                    &mut len,
                                )
                            };
                            if ok == 0 {
                                let end = text
                                    .iter()
                                    .position(|&b| b == 0)
                                    .unwrap_or(text.len());
                                if let Ok(addr) = std::str::from_utf8(&text[..end]) {
                                    append_token(&mut servers, addr);
                                }
                            }
                        }
                    }
                    dns = read_ptr(dns, DNS_NEXT);
                }
                let suffix = read_ptr(adapter, ADAPTER_DNS_SUFFIX);
                if !suffix.is_null() {
                    let wide: Vec<u16> = unsafe {
                        let mut out = Vec::new();
                        let mut p = suffix as *const u16;
                        while *p != 0 && out.len() < 256 {
                            out.push(*p);
                            p = p.add(1);
                        }
                        out
                    };
                    let text: String = wide.iter().map(|&c| char::from_u32(u32::from(c)).unwrap_or('\u{fffd}')).collect();
                    if !text.is_empty() {
                        append_token(&mut search, &text);
                    }
                }
            }
            adapter = read_ptr(adapter, ADAPTER_NEXT);
        }
        (search, servers)
    }

    /// `NotifyAddrChange` + blocking `GetOverlappedResult`, mirroring
    /// `notifyAddrChange0` in `ResolverConfigurationImpl.c`.
    pub fn notify_addr_change() -> i32 {
        let event = unsafe {
            CreateEventW(ptr::null(), 1, 0, ptr::null())
        };
        if event.is_null() {
            return -1;
        }
        let mut overlapped = Overlapped {
            internal: 0,
            internal_high: 0,
            offset: 0,
            offset_high: 0,
            event,
        };
        let mut handle: *mut c_void = ptr::null_mut();
        let rc = unsafe { NotifyAddrChange(&mut handle, &mut overlapped) };
        let result = if rc == ERROR_IO_PENDING {
            let mut transferred = 0u32;
            let ok = unsafe {
                GetOverlappedResult(handle, &mut overlapped, &mut transferred, 1)
            };
            i32::from(ok == 0) * -1
        } else if rc == ERROR_SUCCESS {
            // Already signaled: treat as a pending change notification.
            0
        } else {
            -1
        };
        unsafe {
            CloseHandle(event);
        }
        result
    }
}

#[cfg(not(windows))]
mod dns_unix {
    use super::append_token;
    /// Minimal `/etc/resolv.conf` parser for `nameserver` and `search` lines.
    pub fn load_config() -> (String, String) {
        let mut search = String::new();
        let mut servers = String::new();
        let Ok(text) = std::fs::read_to_string("/etc/resolv.conf") else {
            return (search, servers);
        };
        for line in text.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("nameserver") {
                let value = rest.trim();
                if !value.is_empty() {
                    append_token(&mut servers, value);
                }
            } else if let Some(rest) = line.strip_prefix("search") {
                for token in rest.split_whitespace() {
                    append_token(&mut search, token);
                }
            } else if let Some(rest) = line.strip_prefix("domain") {
                let value = rest.trim();
                if !value.is_empty() {
                    append_token(&mut search, value);
                }
            }
        }
        (search, servers)
    }

    /// No address-change notification mechanism; report an error so the
    /// listener thread exits instead of spinning.
    pub fn notify_addr_change() -> i32 {
        -1
    }
}

#[cfg(windows)]
use dns_windows as platform_dns;
#[cfg(not(windows))]
use dns_unix as platform_dns;

fn append_token(buffer: &mut String, token: &str) {
    if token.is_empty() {
        return;
    }
    if !buffer.is_empty() {
        buffer.push(',');
    }
    if buffer.len() + token.len() + 1 > 1024 {
        return;
    }
    buffer.push_str(token);
}

// ---------------------------------------------------------------------------
// sun.net.spi.DefaultProxySelector
// ---------------------------------------------------------------------------

#[cfg(windows)]
mod proxy_windows {
    use std::ffi::c_void;
    use std::ptr;

    #[link(name = "winhttp")]
    unsafe extern "system" {
        fn WinHttpOpen(
            agent: *const u16,
            access_type: u32,
            proxy: *const u16,
            proxy_bypass: *const u16,
            flags: u32,
        ) -> *mut c_void;
        fn WinHttpCloseHandle(handle: *mut c_void) -> i32;
        fn WinHttpGetIEProxyConfigForCurrentUser(config: *mut IeProxyConfig) -> i32;
        fn WinHttpGetProxyForUrl(
            session: *mut c_void,
            url: *const u16,
            options: *const AutoProxyOptions,
            info: *mut ProxyInfo,
        ) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalFree(memory: *mut c_void) -> *mut c_void;
    }

    const WINHTTP_ACCESS_TYPE_NO_PROXY: u32 = 1;
    const WINHTTP_AUTOPROXY_AUTO_DETECT: u32 = 0x0000_0001;
    const WINHTTP_AUTOPROXY_CONFIG_URL: u32 = 0x0000_0002;
    const WINHTTP_AUTO_DETECT_TYPE_DHCP: u32 = 0x0000_0001;
    const WINHTTP_AUTO_DETECT_TYPE_DNS_A: u32 = 0x0000_0002;

    #[repr(C)]
    pub struct IeProxyConfig {
        pub flags: u32,
        pub auto_detect: i32,
        pub auto_config_url: *mut u16,
        pub proxy: *mut u16,
        pub proxy_bypass: *mut u16,
    }

    #[repr(C)]
    pub struct AutoProxyOptions {
        pub flags: u32,
        pub auto_detect_flags: u32,
        pub auto_config_url: *const u16,
        pub reserved: *mut c_void,
        pub reserved2: u32,
    }

    #[repr(C)]
    pub struct ProxyInfo {
        pub access_type: u32,
        pub proxy: *mut u16,
        pub proxy_bypass: *mut u16,
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe fn read_wide(ptr: *const u16) -> Option<String> {
        unsafe {
            if ptr.is_null() {
                return None;
            }
            let mut out = Vec::new();
            let mut p = ptr;
            while *p != 0 && out.len() < 4096 {
                out.push(*p);
                p = p.add(1);
            }
            Some(
                out.iter()
                    .map(|&c| char::from_u32(u32::from(c)).unwrap_or('\u{fffd}'))
                    .collect(),
            )
        }
    }

    unsafe fn free_wide(ptr: *mut u16) {
        unsafe {
            if !ptr.is_null() {
                GlobalFree(ptr as *mut c_void);
            }
        }
    }

    /// Mirrors `Java_sun_net_spi_DefaultProxySelector_getSystemProxies`
    /// from `DefaultProxySelector.c`: IE proxy config (manual or WPAD/PAC
    /// via `WinHttpGetProxyForUrl`), bypass-list matching, then the
    /// scheme-filtered proxy list.
    ///
    /// Returns `(proxy_list, bypass_list)`; either may be empty.
    pub fn system_proxies(proto: &str, host: &str) -> Option<(String, String)> {
        let agent = wide("Java/25.0");
        let session = unsafe {
            WinHttpOpen(
                agent.as_ptr(),
                WINHTTP_ACCESS_TYPE_NO_PROXY,
                WINHTTP_NO_PROXY_NAME,
                WINHTTP_NO_PROXY_BYPASS,
                0,
            )
        };
        if session.is_null() {
            return None;
        }
        let mut config = IeProxyConfig {
            flags: 0,
            auto_detect: 0,
            auto_config_url: ptr::null_mut(),
            proxy: ptr::null_mut(),
            proxy_bypass: ptr::null_mut(),
        };
        let result = unsafe { WinHttpGetIEProxyConfigForCurrentUser(&mut config) };
        if result == 0 {
            unsafe {
                WinHttpCloseHandle(session);
            }
            return None;
        }
        let mut options = AutoProxyOptions {
            flags: 0,
            auto_detect_flags: 0,
            auto_config_url: ptr::null(),
            reserved: ptr::null_mut(),
            reserved2: 0,
        };
        let mut use_auto = false;
        if config.auto_detect != 0 {
            options.auto_detect_flags = WINHTTP_AUTO_DETECT_TYPE_DHCP
                | WINHTTP_AUTO_DETECT_TYPE_DNS_A;
            options.flags |= WINHTTP_AUTOPROXY_AUTO_DETECT;
            use_auto = true;
        }
        if !config.auto_config_url.is_null() {
            options.auto_config_url = config.auto_config_url;
            options.flags |= WINHTTP_AUTOPROXY_CONFIG_URL;
            use_auto = true;
        }
        let mut win_proxy: *mut u16 = ptr::null_mut();
        let mut win_bypass: *mut u16 = ptr::null_mut();
        let mut info = ProxyInfo {
            access_type: 0,
            proxy: ptr::null_mut(),
            proxy_bypass: ptr::null_mut(),
        };
        if use_auto {
            let url = wide(&format!("{proto}://{host}"));
            let resolved = unsafe {
                WinHttpGetProxyForUrl(session, url.as_ptr(), &options, &mut info)
            };
            if resolved != 0 {
                win_proxy = info.proxy;
                win_bypass = info.proxy_bypass;
            }
        }
        if win_proxy.is_null() && !config.proxy.is_null() {
            win_bypass = config.proxy_bypass;
            win_proxy = config.proxy;
        }
        let proxy_list = unsafe { read_wide(win_proxy) }.unwrap_or_default();
        let bypass_list = unsafe { read_wide(win_bypass) }.unwrap_or_default();
        unsafe {
            if !info.proxy.is_null() {
                GlobalFree(info.proxy as *mut c_void);
            }
            if !info.proxy_bypass.is_null() {
                GlobalFree(info.proxy_bypass as *mut c_void);
            }
            free_wide(config.auto_config_url);
            free_wide(config.proxy);
            free_wide(config.proxy_bypass);
            WinHttpCloseHandle(session);
        }
        Some((proxy_list, bypass_list))
    }

    const WINHTTP_NO_PROXY_NAME: *const u16 = 1usize as *const u16;
    const WINHTTP_NO_PROXY_BYPASS: *const u16 = 2usize as *const u16;
}

#[cfg(not(windows))]
mod proxy_unix {
    /// POSIX proxy configuration from the standard environment variables.
    pub fn system_proxies(proto: &str, _host: &str) -> Option<(String, String)> {
        let upper = proto.to_uppercase();
        let key = format!("{}_proxy", upper);
        let value = std::env::var(&key)
            .ok()
            .or_else(|| std::env::var("all_proxy").ok())
            .or_else(|| std::env::var("ALL_PROXY").ok())?;
        let bypass = std::env::var(format!("{}_no_proxy", upper))
            .ok()
            .or_else(|| std::env::var("no_proxy").ok())
            .unwrap_or_default();
        Some((value, bypass))
    }
}

#[cfg(windows)]
use proxy_windows as platform_proxy;
#[cfg(not(windows))]
use proxy_unix as platform_proxy;

/// Tokenizes on the separator set used by `createProxyList`
/// (`\t\r\n ;` in the C source).
fn proxy_tokens(list: &str) -> Vec<String> {
    list.split(['\t', '\r', '\n', ' ', ';'])
        .filter(|token| !token.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Parses one proxy-list entry the way `createProxyList` does: optional
/// `scheme=` filter, optional `scheme://` prefix, optional `:port`.
/// Returns `(host, port)` with port 0 when absent/invalid.
fn parse_proxy_entry(entry: &str, proto: &str) -> Option<(String, i32)> {
    let mut current = entry.to_string();
    if let Some(eq) = current.find('=') {
        let (scheme, rest) = current.split_at(eq);
        if scheme != proto {
            return None;
        }
        current = rest[1..].to_string();
    }
    if let Some(pos) = current.find("://") {
        current = current[pos + 3..].to_string();
    }
    let (host, port) = match current.find(':') {
        Some(colon) => {
            let port_text = current[colon + 1..].trim_start();
            let digits: String = port_text
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '-' || *c == '+')
                .collect();
            let port = digits.parse::<i32>().unwrap_or(0);
            (current[..colon].to_string(), port)
        }
        None => (current, 0),
    };
    Some((host, port))
}

/// Bypass check from `DefaultProxySelector.c`: each `;`/space-separated
/// token is a host prefix; `<local>` (or any prefix of it, matching the
/// C `wcsncmp` semantics) bypasses hosts without a dot.
fn bypassed(host: &str, bypass: &str) -> bool {
    for token in bypass.split([';', ' ']).filter(|t| !t.is_empty()) {
        if host.starts_with(token) {
            return true;
        }
        if token.len() <= "<local>".len() && "<local>".starts_with(token) && !host.contains('.') {
            return true;
        }
    }
    false
}

fn default_port(proto: &str) -> i32 {
    match proto {
        "http" | "ftp" => 80,
        "https" => 443,
        "socks" => 1080,
        _ => 0,
    }
}

/// Builds one `java.net.Proxy` wrapping `InetSocketAddress.createUnresolved`.
fn proxy_object<'a>(
    loader: &ClassLoader<'a>,
    proto: &str,
    host: &str,
    port: i32,
    output: &mut dyn std::io::Write,
) -> io::Result<Value<'a>> {
    let port = if port == 0 { default_port(proto) } else { port };
    let is_socks = proto == "socks";
    let address = loader.load(b"java/net/InetSocketAddress")?;
    let host_value = host_string(loader, host);
    let mut isa_args = JavaCallArguments::new();
    isa_args.push_oop(host_value);
    isa_args.push_int(port);
    let socket_address = JavaCalls::call_static(
        loader,
        &address,
        b"createUnresolved",
        b"(Ljava/lang/String;I)Ljava/net/InetSocketAddress;",
        &isa_args,
        output,
    )?
    .unwrap_or(Value::Null);
    let proxy_type = loader.load(b"java/net/Proxy$Type")?;
    let type_name: &[u8] = if is_socks { b"SOCKS" } else { b"HTTP" };
    let type_value = proxy_type
        .staticField(type_name, b"Ljava/net/Proxy$Type;")?
        .get();
    let proxy = loader.load(b"java/net/Proxy")?;
    let object = crate::share::oops::instanceOop::InstanceOop::new(proxy.clone())?;
    let handle = loader.alloc_object(object);
    let mut ctor_args = JavaCallArguments::new();
    ctor_args.push_oop(Value::Object(handle));
    ctor_args.push_oop(type_value);
    ctor_args.push_oop(socket_address);
    JavaCalls::call_special(
        loader,
        &proxy,
        b"<init>",
        b"(Ljava/net/Proxy$Type;Ljava/net/SocketAddress;)V",
        &ctor_args,
        output,
    )?;
    Ok(Value::Object(handle))
}

fn get_system_proxies<'a>(
    loader: &ClassLoader<'a>,
    proto: &str,
    host: &str,
    output: &mut dyn std::io::Write,
) -> io::Result<Value<'a>> {
    let Some((proxy_list, bypass_list)) = platform_proxy::system_proxies(proto, host) else {
        return Ok(Value::Null);
    };
    if bypassed(host, &bypass_list) {
        return Ok(Value::Null);
    }
    let mut proxies = Vec::new();
    for token in proxy_tokens(&proxy_list) {
        let Some((proxy_host, port)) = parse_proxy_entry(&token, proto) else {
            continue;
        };
        proxies.push(proxy_object(loader, proto, &proxy_host, port, output)?);
    }
    if proxies.is_empty() {
        return Ok(Value::Null);
    }
    let mut array = ObjArrayOop::withComponent(proxies.len() as i32, b"java/net/Proxy")?;
    for (slot, proxy) in array.elements.iter_mut().zip(proxies) {
        *slot = proxy;
    }
    Ok(Value::ObjectArray(loader.alloc_obj_array(array)))
}

// ---------------------------------------------------------------------------
// sun.nio.fs.RegistryFileTypeDetector
// ---------------------------------------------------------------------------

#[cfg(windows)]
fn query_registry_string(sub_key: &str, name: &str) -> Option<String> {
    use std::ffi::c_void;
    use std::ptr;
    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegOpenKeyExW(
            key: *mut c_void,
            sub_key: *const u16,
            options: u32,
            access: u32,
            result: *mut *mut c_void,
        ) -> u32;
        fn RegQueryValueExW(
            key: *mut c_void,
            name: *const u16,
            reserved: *mut c_void,
            kind: *mut u32,
            data: *mut u8,
            size: *mut u32,
        ) -> u32;
        fn RegCloseKey(key: *mut c_void) -> i32;
    }
    const HKEY_CLASSES_ROOT: isize = 0x8000_0000u64 as isize;
    const KEY_READ: u32 = 0x20019;
    let wide = |text: &str| -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    };
    let sub = wide(sub_key);
    let val = wide(name);
    let mut key: *mut c_void = ptr::null_mut();
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_CLASSES_ROOT as *mut c_void,
            sub.as_ptr(),
            0,
            KEY_READ,
            &mut key,
        )
    };
    if opened != 0 || key.is_null() {
        return None;
    }
    let mut buf = [0u16; 256];
    let mut size = (buf.len() * 2) as u32;
    let mut kind = 0u32;
    let queried = unsafe {
        RegQueryValueExW(
            key,
            val.as_ptr(),
            ptr::null_mut(),
            &mut kind,
            buf.as_mut_ptr() as *mut u8,
            &mut size,
        )
    };
    unsafe {
        RegCloseKey(key);
    }
    if queried != 0 {
        return None;
    }
    let chars = (size as usize / 2).min(buf.len());
    let text: String = buf[..chars]
        .iter()
        .map(|&c| char::from_u32(u32::from(c)).unwrap_or('\u{fffd}'))
        .collect();
    let text = text.trim_end_matches('\0').to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// Reads a NUL-terminated UTF-16LE string from off-heap memory.
fn read_wide_string(address: i64) -> Option<String> {
    let base = u64::try_from(address).ok()?;
    let memory = super::offHeapMemory::OffHeapMemory::global();
    let mut units = Vec::new();
    for index in 0..512u64 {
        let lo = memory.get_byte(base + index * 2).ok()? as u8;
        let hi = memory.get_byte(base + index * 2 + 1).ok()? as u8;
        let unit = u16::from_le_bytes([lo, hi]);
        if unit == 0 {
            break;
        }
        units.push(unit);
    }
    Some(
        units
            .iter()
            .map(|&c| char::from_u32(u32::from(c)).unwrap_or('\u{fffd}'))
            .collect(),
    )
}

// ---------------------------------------------------------------------------
// Dispatch
// ---------------------------------------------------------------------------

pub(crate) fn is_owner(owner: &[u8]) -> bool {
    owner == b"sun/net/dns/ResolverConfigurationImpl"
        || owner == b"sun/net/spi/DefaultProxySelector"
        || owner == b"jdk/internal/vm/vector/VectorSupport"
        || owner == b"sun/nio/fs/RegistryFileTypeDetector"
        || owner == b"com/sun/security/auth/module/NTSystem"
        || owner == b"com/sun/security/auth/module/UnixSystem"
        || owner == b"jdk/jpackage/internal/WindowsRegistry"
        || owner == b"jdk/jpackage/internal/ShortPathUtils"
        || owner == b"jdk/jpackage/internal/ExecutableRebrander"
        || owner == b"jdk/jpackage/internal/WinExeBundler"
}

/// Instance natives: `sun.net.spi.DefaultProxySelector.getSystemProxies`.
pub(crate) fn invoke<'a>(
    loader: &ClassLoader<'a>,
    name: &[u8],
    descriptor: &[u8],
    arguments: &[Value<'a>],
    output: &mut dyn std::io::Write,
) -> io::Result<Option<Option<Value<'a>>>> {
    if name == b"getCurrent" {
        // NTSystem.getCurrent — fills userName/domain/domainSID/userSID/
        // groupIDs/primaryGroupID via advapi32.
        let this = match arguments.first().copied().unwrap_or(Value::Null) {
            Value::Object(h) => Some(h),
            _ => None,
        };
        if let Some(h) = this {
            nt_get_current(loader, h);
        }
        return Ok(Some(Some(Value::Null)));
    }
    if name == b"getImpersonationToken0" {
        return Ok(Some(Some(Value::Long(nt_impersonation_token()))));
    }
    if name == b"getUnixInfo" {
        // UnixSystem — not applicable on Windows; leave fields null.
        return Ok(Some(Some(Value::Null)));
    }
    if !(name == b"getSystemProxies"
        && descriptor == b"(Ljava/lang/String;Ljava/lang/String;)[Ljava/net/Proxy;")
    {
        return Ok(None);
    }
    let proto = match arguments.first() {
        Some(value) => string_arg(loader, *value)?.unwrap_or_default(),
        None => String::new(),
    };
    let host = match arguments.get(1) {
        Some(value) => string_arg(loader, *value)?.unwrap_or_default(),
        None => String::new(),
    };
    get_system_proxies(loader, &proto, &host, output).map(|v| Some(Some(v)))
}

pub(crate) fn invoke_static<'a>(
    loader: &ClassLoader<'a>,
    owner: &[u8],
    name: &[u8],
    descriptor: &[u8],
    arguments: &[Value<'a>],
    output: &mut dyn std::io::Write,
) -> io::Result<Option<Option<Value<'a>>>> {
    let _ = descriptor;
    let result = match (owner, name) {
        (b"sun/net/dns/ResolverConfigurationImpl", b"init0") => None,
        (b"sun/net/dns/ResolverConfigurationImpl", b"loadDNSconfig0") => {
            let (search, servers) = platform_dns::load_config();
            set_static_string(
                loader,
                b"sun/net/dns/ResolverConfigurationImpl",
                b"os_searchlist",
                &search,
            )?;
            set_static_string(
                loader,
                b"sun/net/dns/ResolverConfigurationImpl",
                b"os_nameservers",
                &servers,
            )?;
            None
        }
        (b"sun/net/dns/ResolverConfigurationImpl", b"notifyAddrChange0") => {
            return Ok(Some(Some(Value::Int(platform_dns::notify_addr_change()))));
        }
        (b"sun/net/spi/DefaultProxySelector", b"init") => {
            return Ok(Some(Some(Value::Int(1))));
        }
        (b"sun/net/spi/DefaultProxySelector", b"getSystemProxies") => {
            let proto = match arguments.first() {
                Some(value) => string_arg(loader, *value)?.unwrap_or_default(),
                None => String::new(),
            };
            let host = match arguments.get(1) {
                Some(value) => string_arg(loader, *value)?.unwrap_or_default(),
                None => String::new(),
            };
            return get_system_proxies(loader, &proto, &host, output).map(|v| Some(Some(v)));
        }
        (b"jdk/internal/vm/vector/VectorSupport", b"getCPUFeatures") => {
            // No vectorizing backend exists in this interpreter VM, so the
            // honest feature set is empty (Vector API then uses scalar
            // fallback shapes, same as HotSpot without C2).
            return Ok(Some(Some(host_string(loader, ""))));
        }
        (b"jdk/internal/vm/vector/VectorSupport", b"getMaxLaneCount") => {
            // HotSpot returns -1 without C2; VectorShape then defaults to
            // the 64-bit shape.
            return Ok(Some(Some(Value::Int(-1))));
        }
        (b"sun/nio/fs/RegistryFileTypeDetector", b"queryStringValue") => {
            let (sub_key, name) = match (
                arguments.first().copied().unwrap_or(Value::Null),
                arguments.get(1).copied().unwrap_or(Value::Null),
            ) {
                (Value::Long(sub), Value::Long(name)) => (sub, name),
                (Value::Int(sub), Value::Int(name)) => (i64::from(sub), i64::from(name)),
                _ => return Err(invalid("Invalid registry query arguments")),
            };
            let sub_key = read_wide_string(sub_key).unwrap_or_default();
            let name = read_wide_string(name).unwrap_or_default();
            #[cfg(windows)]
            {
                return Ok(Some(Some(match query_registry_string(&sub_key, &name) {
                    Some(text) => host_string(loader, &text),
                    None => Value::Null,
                })));
            }
            #[cfg(not(windows))]
            {
                let _ = (sub_key, name);
                return Ok(Some(Some(Value::Null)));
            }
        }
        (b"jdk/jpackage/internal/WindowsRegistry", b"openRegistryKey") => {
            #[cfg(windows)]
            {
                let key = int_arg(arguments, 0) as i64;
                let sub = string_arg(loader, arguments.get(1).copied().unwrap_or(Value::Null))?
                    .unwrap_or_default();
                return Ok(Some(Some(Value::Long(jpkg::reg_open(key, &sub)))));
            }
            #[cfg(not(windows))]
            return Ok(Some(Some(Value::Long(0))));
        }
        (b"jdk/jpackage/internal/WindowsRegistry", b"enumRegistryValue") => {
            #[cfg(windows)]
            {
                let key = long_arg(arguments, 0);
                let idx = int_arg(arguments, 1);
                let v = jpkg::reg_enum_value(key, idx)
                    .map(|s| host_string(loader, &s))
                    .unwrap_or(Value::Null);
                return Ok(Some(Some(v)));
            }
            #[cfg(not(windows))]
            return Ok(Some(Some(Value::Null)));
        }
        (b"jdk/jpackage/internal/WindowsRegistry", b"closeRegistryKey") => {
            #[cfg(windows)]
            {
                jpkg::reg_close(long_arg(arguments, 0));
            }
            return Ok(Some(Some(Value::Null)));
        }
        (b"jdk/jpackage/internal/WindowsRegistry", b"readDwordValue") => {
            #[cfg(windows)]
            {
                let key = int_arg(arguments, 0) as i64;
                let sub = string_arg(loader, arguments.get(1).copied().unwrap_or(Value::Null))?
                    .unwrap_or_default();
                let val = string_arg(loader, arguments.get(2).copied().unwrap_or(Value::Null))?
                    .unwrap_or_default();
                let def = int_arg(arguments, 3);
                return Ok(Some(Some(Value::Int(jpkg::reg_read_dword(key, &sub, &val, def)))));
            }
            #[cfg(not(windows))]
            return Ok(Some(Some(Value::Int(int_arg(arguments, 3)))));
        }
        (b"jdk/jpackage/internal/WindowsRegistry", b"comparePaths") => {
            #[cfg(windows)]
            {
                let a = string_arg(loader, arguments.get(0).copied().unwrap_or(Value::Null))?
                    .unwrap_or_default();
                let b = string_arg(loader, arguments.get(1).copied().unwrap_or(Value::Null))?
                    .unwrap_or_default();
                return Ok(Some(Some(Value::Int(jpkg::compare_paths(&a, &b) as i32))));
            }
            #[cfg(not(windows))]
            return Ok(Some(Some(Value::Int(0))));
        }
        (b"jdk/jpackage/internal/ShortPathUtils", b"getShortPath") => {
            #[cfg(windows)]
            {
                let p = string_arg(loader, arguments.first().copied().unwrap_or(Value::Null))?
                    .unwrap_or_default();
                return Ok(Some(Some(host_string(loader, &jpkg::short_path(&p)))));
            }
            #[cfg(not(windows))]
            return Ok(Some(Some(arguments.first().copied().unwrap_or(Value::Null))));
        }
        (b"jdk/jpackage/internal/ExecutableRebrander", b"lockResource") => {
            #[cfg(windows)]
            {
                let exe = string_arg(loader, arguments.first().copied().unwrap_or(Value::Null))?
                    .unwrap_or_default();
                return Ok(Some(Some(Value::Long(jpkg::begin_update_resource(&exe)))));
            }
            #[cfg(not(windows))]
            return Ok(Some(Some(Value::Long(0))));
        }
        (b"jdk/jpackage/internal/ExecutableRebrander", b"unlockResource") => {
            #[cfg(windows)]
            {
                let ok = jpkg::end_update_resource(long_arg(arguments, 0)) != 0;
                return Ok(Some(Some(Value::Int(ok as i32))));
            }
            #[cfg(not(windows))]
            return Ok(Some(Some(Value::Int(0))));
        }
        (b"jdk/jpackage/internal/ExecutableRebrander", b"iconSwap") => {
            #[cfg(windows)]
            {
                let lock = long_arg(arguments, 0);
                let icon = string_arg(loader, arguments.get(1).copied().unwrap_or(Value::Null))?
                    .unwrap_or_default();
                return Ok(Some(Some(Value::Int(jpkg::icon_swap(lock, &icon)))));
            }
            #[cfg(not(windows))]
            return Ok(Some(Some(Value::Int(1))));
        }
        (b"jdk/jpackage/internal/ExecutableRebrander", b"versionSwap") => {
            #[cfg(windows)]
            {
                let lock = long_arg(arguments, 0);
                let props = string_pairs_arg(loader, arguments.get(1).copied().unwrap_or(Value::Null))?;
                return Ok(Some(Some(Value::Int(jpkg::version_swap(lock, &props)))));
            }
            #[cfg(not(windows))]
            return Ok(Some(Some(Value::Int(1))));
        }
        (b"jdk/jpackage/internal/WinExeBundler", b"embedMSI") => {
            #[cfg(windows)]
            {
                let lock = long_arg(arguments, 0);
                let msi = string_arg(loader, arguments.get(1).copied().unwrap_or(Value::Null))?
                    .unwrap_or_default();
                let rc = jpkg::embed_msi(lock, &msi);
                return Ok(Some(Some(Value::Int(rc))));
            }
            #[cfg(not(windows))]
            return Ok(Some(Some(Value::Int(1))));
        }
        _ => return Ok(None),
    };
    Ok(Some(result))
}

// ---------------------------------------------------------------------------
// com.sun.security.auth.module.NTSystem — advapi32 identity/token queries
// ---------------------------------------------------------------------------

#[cfg(windows)]
mod ntsec {
    use std::ffi::c_void;

    unsafe extern "system" {
        fn GetUserNameExW(name_format: i32, name_buf: *mut u16, size: *mut u32) -> i32;
        fn LookupAccountNameW(
            system_name: *const u16, account_name: *const u16,
            sid: *mut u8, cb_sid: *mut u32,
            referenced_domain_name: *mut u16, referenced_domain_len: *mut u32,
            use_type: *mut u32,
        ) -> i32;
        fn ConvertSidToStringSidW(sid: *const u8, string_sid: *mut *mut u16) -> i32;
        fn GetTokenInformation(
            token: *mut c_void, info_class: i32,
            info: *mut c_void, len: u32, ret_len: *mut u32,
        ) -> i32;
        fn OpenProcessToken(process: *mut c_void, access: u32, token: *mut *mut c_void) -> i32;
        fn OpenThreadToken(thread: *mut c_void, access: u32, open_as_self: i32, token: *mut *mut c_void) -> i32;
        fn GetCurrentProcess() -> *mut c_void;
        fn GetCurrentThread() -> *mut c_void;
        fn LocalFree(mem: *mut c_void) -> *mut c_void;
    }

    const NAME_SAM_COMPATIBLE: i32 = 2;
    const TOKEN_QUERY: u32 = 0x0008;
    const TOKEN_ALL_ACCESS: u32 = 0xF01FF;
    const TOKEN_GROUPS: i32 = 2;
    const TOKEN_PRIMARY_GROUP: i32 = 8;

    pub struct SidStrings {
        pub user: Option<String>,
        pub domain: Option<String>,
        pub user_sid: Option<String>,
        pub domain_sid: Option<String>,
        pub group_sids: Vec<String>,
        pub primary_group_sid: Option<String>,
    }

    fn wide_from_ptr(p: *const u16) -> String {
        if p.is_null() { return String::new(); }
        unsafe {
            let mut n = 0usize;
            while *p.add(n) != 0 { n += 1; }
            String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
        }
    }

    fn sid_to_string(sid: &[u8]) -> Option<String> {
        unsafe {
            let mut s: *mut u16 = std::ptr::null_mut();
            if ConvertSidToStringSidW(sid.as_ptr(), &mut s) == 0 || s.is_null() {
                return None;
            }
            let out = wide_from_ptr(s);
            LocalFree(s as *mut c_void);
            Some(out)
        }
    }

    /// LookupAccountNameW → (sid bytes, referenced domain).
    fn lookup(account: &str) -> Option<(Vec<u8>, String)> {
        unsafe {
            let w: Vec<u16> = account.encode_utf16().chain(std::iter::once(0)).collect();
            let mut cb = 0u32;
            let mut dom_len = 0u32;
            let mut use_type = 0u32;
            let ok = LookupAccountNameW(
                std::ptr::null(), w.as_ptr(), std::ptr::null_mut(),
                &mut cb, std::ptr::null_mut(), &mut dom_len, &mut use_type,
            );
            if ok == 0 {
                let err = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
                if err != 122 { return None; } // ERROR_INSUFFICIENT_BUFFER
            }
            let mut sid = vec![0u8; cb.max(68) as usize];
            let mut dom = vec![0u16; 256];
            dom_len = dom.len() as u32;
            let ok = LookupAccountNameW(
                std::ptr::null(), w.as_ptr(), sid.as_mut_ptr(),
                &mut cb, dom.as_mut_ptr(), &mut dom_len, &mut use_type,
            );
            if ok == 0 { return None; }
            sid.truncate(cb as usize);
            let dlen = dom.iter().position(|&c| c == 0).unwrap_or(dom.len());
            Some((sid, String::from_utf16_lossy(&dom[..dlen])))
        }
    }

    fn token_info(token: *mut c_void, class: i32) -> Option<Vec<u8>> {
        unsafe {
            let mut len = 0u32;
            GetTokenInformation(token, class, std::ptr::null_mut(), 0, &mut len);
            if len == 0 { return None; }
            let mut buf = vec![0u8; len as usize];
            if GetTokenInformation(token, class, buf.as_mut_ptr() as *mut c_void, len, &mut len) == 0 {
                return None;
            }
            Some(buf)
        }
    }

    fn open_token() -> Option<*mut c_void> {
        unsafe {
            let mut t: *mut c_void = std::ptr::null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut t) != 0 && !t.is_null() {
                return Some(t);
            }
            None
        }
    }

    /// TOKEN_GROUPS: DWORD count + pad; SID_AND_ATTRIBUTES[] { PSID; DWORD }
    /// — 16 bytes per entry on x64.
    fn group_sids(token: *mut c_void) -> Vec<String> {
        let Some(buf) = token_info(token, TOKEN_GROUPS) else { return Vec::new() };
        unsafe {
            let count = *(buf.as_ptr() as *const u32) as usize;
            let base = buf.as_ptr().add(8) as *const u64;
            let mut out = Vec::new();
            for i in 0..count.min(256) {
                let sid_ptr = *base.add(i * 2) as *const u8;
                if sid_ptr.is_null() { continue; }
                let nsub = *sid_ptr.add(1) as usize;
                if let Some(s) = sid_to_string(std::slice::from_raw_parts(sid_ptr, 8 + nsub * 4)) {
                    out.push(s);
                }
            }
            out
        }
    }

    fn primary_group_sid(token: *mut c_void) -> Option<String> {
        let buf = token_info(token, TOKEN_PRIMARY_GROUP)?;
        unsafe {
            let sid_ptr = *(buf.as_ptr() as *const *const u8);
            if sid_ptr.is_null() { return None; }
            let nsub = *sid_ptr.add(1) as usize;
            sid_to_string(std::slice::from_raw_parts(sid_ptr, 8 + nsub * 4))
        }
    }

    pub fn current() -> SidStrings {
        let mut out = SidStrings {
            user: None, domain: None, user_sid: None, domain_sid: None,
            group_sids: Vec::new(), primary_group_sid: None,
        };
        unsafe {
            let mut size = 0u32;
            GetUserNameExW(NAME_SAM_COMPATIBLE, std::ptr::null_mut(), &mut size);
            if size == 0 { return out; }
            let mut buf = vec![0u16; size as usize];
            if GetUserNameExW(NAME_SAM_COMPATIBLE, buf.as_mut_ptr(), &mut size) == 0 {
                return out;
            }
            let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let full = String::from_utf16_lossy(&buf[..n]);
            if let Some(pos) = full.rfind('\\') {
                out.domain = Some(full[..pos].to_string());
                out.user = Some(full[pos + 1..].to_string());
            } else {
                out.user = Some(full);
            }
        }
        let account = match (&out.domain, &out.user) {
            (Some(d), Some(u)) => format!("{d}\\{u}"),
            (_, Some(u)) => u.clone(),
            _ => String::new(),
        };
        if !account.is_empty()
            && let Some((sid, dom)) = lookup(&account)
        {
            out.user_sid = sid_to_string(&sid);
            if out.domain.is_none() && !dom.is_empty() {
                out.domain = Some(dom);
            }
        }
        if let Some(d) = &out.domain
            && !d.is_empty()
            && let Some((sid, _)) = lookup(d)
        {
            out.domain_sid = sid_to_string(&sid);
        }
        if let Some(tok) = open_token() {
            out.group_sids = group_sids(tok);
            out.primary_group_sid = primary_group_sid(tok);
        }
        out
    }

    /// Impersonation token: thread token if impersonating, else process token.
    pub fn impersonation_token() -> i64 {
        unsafe {
            let mut t: *mut c_void = std::ptr::null_mut();
            if OpenThreadToken(GetCurrentThread(), TOKEN_ALL_ACCESS, 1, &mut t) != 0
                && !t.is_null()
            {
                return t as i64;
            }
            if OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &mut t) != 0 {
                return t as i64;
            }
            0
        }
    }
}

#[cfg(windows)]
fn nt_get_current<'a>(loader: &ClassLoader<'a>, handle: usize) {
    let info = ntsec::current();
    macro_rules! set {
        ($name:expr, $desc:expr, $v:expr) => {
            let _ = super::nativeLookup::set_instance_field(
                loader, handle, $name, $desc, $v,
            );
        };
    }
    set!(b"userName", b"Ljava/lang/String;", host_string(loader, info.user.as_deref().unwrap_or("")));
    set!(b"domain", b"Ljava/lang/String;", host_string(loader, info.domain.as_deref().unwrap_or("")));
    set!(b"domainSID", b"Ljava/lang/String;", host_string(loader, info.domain_sid.as_deref().unwrap_or("")));
    set!(b"userSID", b"Ljava/lang/String;", host_string(loader, info.user_sid.as_deref().unwrap_or("")));
    set!(b"primaryGroupID", b"Ljava/lang/String;", host_string(loader, info.primary_group_sid.as_deref().unwrap_or("")));
    if !info.group_sids.is_empty()
        && let Ok(mut array) = crate::share::oops::objArrayOop::ObjArrayOop::withComponent(
            info.group_sids.len() as i32, b"java/lang/String",
        ) {
            for (i, s) in info.group_sids.iter().enumerate() {
                array.elements[i] = host_string(loader, s);
            }
            let arr = loader.alloc_obj_array(array);
            set!(b"groupIDs", b"[Ljava/lang/String;", Value::ObjectArray(arr));
        }
}

#[cfg(windows)]
fn nt_impersonation_token() -> i64 {
    ntsec::impersonation_token()
}

#[cfg(not(windows))]
fn nt_get_current(_loader: &ClassLoader, _handle: usize) {}
#[cfg(not(windows))]
fn nt_impersonation_token() -> i64 { 0 }

// ---------------------------------------------------------------------------
// jdk.jpackage WindowsRegistry / ShortPathUtils — advapi32 registry + paths
// ---------------------------------------------------------------------------

#[cfg(windows)]
mod jpkg {
    use std::ffi::c_void;

    unsafe extern "system" {
        fn RegOpenKeyExW(key: *mut c_void, sub: *const u16, opts: u32, access: u32, res: *mut *mut c_void) -> i32;
        fn RegCloseKey(key: *mut c_void) -> i32;
        fn RegEnumValueW(key: *mut c_void, index: u32, name: *mut u16, name_len: *mut u32,
                          reserved: *mut u32, class: *mut u32, data: *mut u8, data_len: *mut u32) -> i32;
        fn RegQueryValueExW(key: *mut c_void, name: *const u16, reserved: *mut u32,
                             class: *mut u32, data: *mut u8, len: *mut u32) -> i32;
        fn GetShortPathNameW(long: *const u16, short: *mut u16, size: u32) -> u32;
        fn GetFullPathNameW(name: *const u16, size: u32, buf: *mut u16, file: *mut *mut u16) -> u32;
        fn GetLongPathNameW(short: *const u16, long: *mut u16, size: u32) -> u32;
        fn BeginUpdateResourceW(file: *const u16, delete_existing: i32) -> *mut c_void;
        fn EndUpdateResourceW(update: *mut c_void, discard: i32) -> i32;
        fn UpdateResourceW(
            update: *mut c_void, type_: *const u16, name: *const u16,
            language: u32, data: *const c_void, size: u32,
        ) -> i32;
    }

    #[link(name = "msi")]
    unsafe extern "system" {
        fn MsiOpenDatabaseW(path: *const u16, persist: *const u16, db: *mut *mut c_void) -> u32;
        fn MsiDatabaseOpenViewW(db: *mut c_void, query: *const u16, view: *mut *mut c_void) -> u32;
        fn MsiViewExecute(view: *mut c_void, params: *mut c_void) -> u32;
        fn MsiViewFetch(view: *mut c_void, rec: *mut *mut c_void) -> u32;
        fn MsiRecordGetStringW(rec: *mut c_void, field: u32, buf: *mut u16, len: *mut u32) -> u32;
        fn MsiCloseHandle(handle: *mut c_void) -> u32;
    }

    const KEY_READ: u32 = 0x20019; // KEY_QUERY_VALUE | KEY_ENUMERATE_SUB_KEYS | KEY_NOTIFY
    const REG_DWORD: u32 = 4;
    const ERROR_MORE_DATA: i32 = 234;
    const ERROR_NO_MORE_ITEMS: i32 = 259;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn wide_to_string(buf: &[u16]) -> String {
        let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..n])
    }

    pub fn reg_open(hkey: i64, sub: &str) -> i64 {
        unsafe {
            let sub_w = wide(sub);
            let mut out: *mut c_void = std::ptr::null_mut();
            let rc = RegOpenKeyExW(hkey as *mut c_void, sub_w.as_ptr(), 0, KEY_READ, &mut out);
            if rc == 0 && !out.is_null() { out as i64 } else { 0 }
        }
    }

    pub fn reg_close(hkey: i64) {
        unsafe { RegCloseKey(hkey as *mut c_void); }
    }

    pub fn reg_enum_value(hkey: i64, index: i32) -> Option<String> {
        unsafe {
            let mut name = vec![0u16; 16384];
            let mut name_len = name.len() as u32;
            let mut data_len = 0u32;
            let rc = RegEnumValueW(
                hkey as *mut c_void, index as u32,
                name.as_mut_ptr(), &mut name_len,
                std::ptr::null_mut(), std::ptr::null_mut(),
                std::ptr::null_mut(), &mut data_len,
            );
            if rc == ERROR_NO_MORE_ITEMS || rc != 0 { return None; }
            if rc == ERROR_MORE_DATA {
                // name too long — retry with bigger buffer
                name = vec![0u16; 65536];
                name_len = name.len() as u32;
                let rc = RegEnumValueW(
                    hkey as *mut c_void, index as u32,
                    name.as_mut_ptr(), &mut name_len,
                    std::ptr::null_mut(), std::ptr::null_mut(),
                    std::ptr::null_mut(), &mut data_len,
                );
                if rc != 0 { return None; }
            }
            Some(wide_to_string(&name[..name_len as usize]))
        }
    }

    /// readDwordValue — returns default on any failure.
    pub fn reg_read_dword(hkey: i64, sub: &str, value: &str, default: i32) -> i32 {
        unsafe {
            let sub_w = wide(sub);
            let mut key: *mut c_void = std::ptr::null_mut();
            if RegOpenKeyExW(hkey as *mut c_void, sub_w.as_ptr(), 0, KEY_READ, &mut key) != 0
                || key.is_null()
            {
                return default;
            }
            let val_w = wide(value);
            let mut data: u32 = 0;
            let mut len = 4u32;
            let mut class = 0u32;
            let rc = RegQueryValueExW(
                key, val_w.as_ptr(), std::ptr::null_mut(), &mut class,
                &mut data as *mut u32 as *mut u8, &mut len,
            );
            RegCloseKey(key);
            if rc == 0 && class == REG_DWORD && len >= 4 { data as i32 } else { default }
        }
    }

    fn full_path(p: &str) -> String {
        unsafe {
            let w = wide(p);
            let mut buf = vec![0u16; 32768];
            let n = GetFullPathNameW(w.as_ptr(), buf.len() as u32, buf.as_mut_ptr(), std::ptr::null_mut());
            if n > 0 && (n as usize) < buf.len() {
                wide_to_string(&buf[..n as usize])
            } else {
                p.to_string()
            }
        }
    }

    fn long_path(p: &str) -> String {
        unsafe {
            let w = wide(p);
            let mut buf = vec![0u16; 32768];
            let n = GetLongPathNameW(w.as_ptr(), buf.as_mut_ptr(), buf.len() as u32);
            if n > 0 && (n as usize) <= buf.len() {
                wide_to_string(&buf[..n as usize])
            } else {
                p.to_string()
            }
        }
    }

    /// ExecutableRebrander.lockResource → BeginUpdateResourceW.
    pub fn begin_update_resource(exe: &str) -> i64 {
        unsafe {
            let w = wide(exe);
            let h = BeginUpdateResourceW(w.as_ptr(), 0);
            h as i64
        }
    }

    /// ExecutableRebrander.unlockResource → EndUpdateResourceW(discard=FALSE).
    pub fn end_update_resource(update: i64) -> i32 {
        unsafe { EndUpdateResourceW(update as *mut c_void, 0) }
    }

    /// ResourceEditor.apply — UpdateResourceW with a named (string) resource.
    /// `type_`/`name` are passed as raw LPCWSTR: integer resources use
    /// MAKEINTRESOURCE encoding (low-word pointer), here only string names.
    fn update_resource(update: i64, type_ptr: *const u16, name: &str, data: &[u8]) -> bool {
        unsafe {
            let name_w = wide(name);
            UpdateResourceW(
                update as *mut c_void, type_ptr, name_w.as_ptr(), 0,
                data.as_ptr() as *const c_void, data.len() as u32,
            ) != 0
        }
    }

    /// WinExeBundler.embedMSI → ResourceEditor "msi" RT_RCDATA + ProductCode.
    /// Returns 0 on success, 1 on failure (JDK jint semantics).
    pub fn embed_msi(lock: i64, msi_path: &str) -> i32 {
        unsafe {
            // RT_RCDATA = MAKEINTRESOURCE(10)
            let rt_rcdata = 10usize as *const u16;
            let msi_bytes = match std::fs::read(msi_path) {
                Ok(b) => b,
                Err(_) => return 1,
            };
            if !update_resource(lock, rt_rcdata, "msi", &msi_bytes) { return 1; }
            let Some(code) = msi_product_code(msi_path) else { return 1 };
            if !update_resource(lock, rt_rcdata, "product_code", code.as_bytes()) { return 1; }
            0
        }
    }

    /// ExecutableRebrander.versionSwap → VS_VERSIONINFO resource (#1, RT_VERSION).
    /// `props` are (name, value) pairs; FIXEDFILEINFO_* are consumed into
    /// VS_FIXEDFILEINFO, the rest become String entries.
    /// Returns 0 on success, 1 on failure.
    pub fn version_swap(lock: i64, props: &[(String, String)]) -> i32 {
        use std::collections::BTreeMap;
        let map: BTreeMap<String, String> = props.iter().cloned().collect();
        let Some(fv) = map.get("FIXEDFILEINFO_FileVersion") else { return 1 };
        let file_ver = match parse_version(fv) { Some(v) => v, None => return 1 };

        // VS_FIXEDFILEINFO (52 bytes)
        let (fv_ms, fv_ls) = version_ms_ls(&file_ver);
        let (pv_ms, pv_ls) = match map.get("FIXEDFILEINFO_ProductVersion")
            .and_then(|s| parse_version(s))
        {
            Some(pv) => version_ms_ls(&pv),
            None => (fv_ms, fv_ls),
        };
        let mut fixed = Vec::with_capacity(52);
        fixed.extend_from_slice(&0xFEEF04BDu32.to_le_bytes()); // dwSignature
        fixed.extend_from_slice(&0x00010000u32.to_le_bytes()); // dwStrucVersion
        fixed.extend_from_slice(&fv_ms.to_le_bytes());
        fixed.extend_from_slice(&fv_ls.to_le_bytes());
        fixed.extend_from_slice(&pv_ms.to_le_bytes());
        fixed.extend_from_slice(&pv_ls.to_le_bytes());
        fixed.extend_from_slice(&0x0000003Fu32.to_le_bytes()); // dwFileFlagsMask
        fixed.extend_from_slice(&0u32.to_le_bytes());          // dwFileFlags
        fixed.extend_from_slice(&0x00040004u32.to_le_bytes()); // dwFileOS VOS_NT_WINDOWS32
        fixed.extend_from_slice(&1u32.to_le_bytes());          // dwFileType VFT_APP
        fixed.extend_from_slice(&0u32.to_le_bytes());          // dwFileSubtype
        fixed.extend_from_slice(&0u32.to_le_bytes());          // dwFileDateMS
        fixed.extend_from_slice(&0u32.to_le_bytes());          // dwFileDateLS

        let mut buf: Vec<u8> = Vec::new();
        // ---- VS_VERSIONINFO ----
        let vi_start = buf.len();
        buf.extend_from_slice(&[0u8; 2]);       // wLength (patched)
        buf.extend_from_slice(&52u16.to_le_bytes()); // wValueLength
        buf.extend_from_slice(&0u16.to_le_bytes());  // wType
        write_wstr(&mut buf, "VS_VERSION_INFO");
        pad4(&mut buf);
        buf.extend_from_slice(&fixed);
        pad4(&mut buf);

        // ---- StringFileInfo ----
        let sfi_start = buf.len();
        buf.extend_from_slice(&[0u8; 2]);
        buf.extend_from_slice(&0u16.to_le_bytes()); // wValueLength
        buf.extend_from_slice(&1u16.to_le_bytes()); // wType
        write_wstr(&mut buf, "StringFileInfo");
        pad4(&mut buf);

        // ---- StringTable (lang id 040904B0) ----
        let st_start = buf.len();
        buf.extend_from_slice(&[0u8; 2]);
        buf.extend_from_slice(&0u16.to_le_bytes());
        buf.extend_from_slice(&1u16.to_le_bytes());
        write_wstr(&mut buf, "040904B0");
        pad4(&mut buf);

        for (k, v) in &map {
            if k.starts_with("FIXEDFILEINFO_") { continue; }
            let s_start = buf.len();
            buf.extend_from_slice(&[0u8; 2]);                    // wLength
            buf.extend_from_slice(&(v.encode_utf16().count() as u16).to_le_bytes()); // wValueLength (chars)
            buf.extend_from_slice(&1u16.to_le_bytes());          // wType
            write_wstr(&mut buf, k);
            pad4(&mut buf);
            write_wstr(&mut buf, v);
            pad4(&mut buf);
            patch_len(&mut buf, s_start);
        }
        patch_len(&mut buf, st_start);
        patch_len(&mut buf, sfi_start);

        // ---- VarFileInfo / Var / Translation ----
        let vfi_start = buf.len();
        buf.extend_from_slice(&[0u8; 2]);
        buf.extend_from_slice(&0u16.to_le_bytes());
        buf.extend_from_slice(&1u16.to_le_bytes());
        write_wstr(&mut buf, "VarFileInfo");
        pad4(&mut buf);

        let var_start = buf.len();
        buf.extend_from_slice(&[0u8; 2]);
        buf.extend_from_slice(&4u16.to_le_bytes()); // wValueLength = sizeof(DWORD)
        buf.extend_from_slice(&0u16.to_le_bytes()); // wType
        write_wstr(&mut buf, "Translation");
        pad4(&mut buf);
        buf.extend_from_slice(&0u32.to_le_bytes()); // MAKELANGID(LANG_NEUTRAL,SUBLANG_NEUTRAL)=0
        patch_len(&mut buf, var_start);
        patch_len(&mut buf, vfi_start);
        patch_len(&mut buf, vi_start);

        unsafe {
            // id = MAKEINTRESOURCE(VS_VERSION_INFO=1), type = RT_VERSION=16
            let ok = UpdateResourceW(
                lock as *mut c_void, 16usize as *const u16, 1usize as *const u16,
                0, buf.as_ptr() as *const c_void, buf.len() as u32,
            ) != 0;
            if ok { 0 } else { 1 }
        }
    }

    /// ExecutableRebrander.iconSwap → IconSwap.cpp ChangeIcon.
    /// Parses the .ico directory, writes each image as RT_ICON resource
    /// (#1..#n) and the group as RT_GROUP_ICON (#1), language 0x0009.
    /// Returns 0 on success, 1 on failure.
    pub fn icon_swap(lock: i64, icon_path: &str) -> i32 {
        let data = match std::fs::read(icon_path) { Ok(d) => d, Err(_) => return 1 };
        if data.len() < 6 { return 1; }
        let rd16 = |o: usize| -> u16 { u16::from_le_bytes([data[o], data[o + 1]]) };
        let rd32 = |o: usize| -> u32 {
            u32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]])
        };
        let reserved = rd16(0);
        let typ = rd16(2);
        let count = rd16(4) as usize;
        if reserved != 0 || typ != 1 || count == 0 { return 1; }
        let dir_end = 6 + count * 16;
        if dir_end > data.len() { return 1; }

        // Build GRPICONDIR (14-byte entries: 12-byte ICONDIRENTRY minus
        // dwImageOffset, plus nID u16).
        let mut grp: Vec<u8> = Vec::with_capacity(6 + count * 14);
        grp.extend_from_slice(&reserved.to_le_bytes());
        grp.extend_from_slice(&typ.to_le_bytes());
        grp.extend_from_slice(&(count as u16).to_le_bytes());

        let mut images: Vec<(u32, u32)> = Vec::with_capacity(count); // (nID, file offset of image data)
        for i in 0..count {
            let e = 6 + i * 16;
            let bwidth = data[e];
            let bheight = data[e + 1];
            let bcolor = data[e + 2];
            let bres = data[e + 3];
            let planes = rd16(e + 4);
            let bitcount = rd16(e + 6);
            let bytes_in_res = rd32(e + 8);
            let image_off = rd32(e + 12);
            let nid = (i + 1) as u16;
            grp.push(bwidth); grp.push(bheight); grp.push(bcolor); grp.push(bres);
            grp.extend_from_slice(&planes.to_le_bytes());
            grp.extend_from_slice(&bitcount.to_le_bytes());
            grp.extend_from_slice(&bytes_in_res.to_le_bytes());
            grp.extend_from_slice(&nid.to_le_bytes());
            images.push((nid as u32, image_off));
            let _ = bytes_in_res;
        }

        // language = MAKELANGID(LANG_ENGLISH=9, SUBLANG_DEFAULT=0) = 9
        unsafe {
            for (i, &(nid, off)) in images.iter().enumerate() {
                let e = 6 + i * 16;
                let size = rd32(e + 8) as usize;
                if off as usize + size > data.len() { return 1; }
                let img = &data[off as usize..off as usize + size];
                // type RT_ICON = MAKEINTRESOURCE(3), name = MAKEINTRESOURCE(nID)
                if UpdateResourceW(
                    lock as *mut c_void, 3usize as *const u16, nid as usize as *const u16,
                    9, img.as_ptr() as *const c_void, img.len() as u32,
                ) == 0 { return 1; }
            }
            // type RT_GROUP_ICON = MAKEINTRESOURCE(14), name = MAKEINTRESOURCE(1)
            if UpdateResourceW(
                lock as *mut c_void, 14usize as *const u16, 1usize as *const u16,
                9, grp.as_ptr() as *const c_void, grp.len() as u32,
            ) == 0 { return 1; }
        }
        0
    }

    /// msi::Database(path).getProperty("ProductCode") → "{GUID}" uppercase.
    fn msi_product_code(path: &str) -> Option<String> {
        unsafe {
            let path_w = wide(path);
            let mut db: *mut c_void = std::ptr::null_mut();
            if MsiOpenDatabaseW(path_w.as_ptr(), std::ptr::null(), &mut db) != 0 || db.is_null() {
                return None;
            }
            let query = wide("SELECT `Value` FROM `Property` WHERE `Property`='ProductCode'");
            let mut view: *mut c_void = std::ptr::null_mut();
            let mut rec: *mut c_void = std::ptr::null_mut();
            let mut result = None;
            if MsiDatabaseOpenViewW(db, query.as_ptr(), &mut view) == 0 && !view.is_null()
                && MsiViewExecute(view, std::ptr::null_mut()) == 0
                && MsiViewFetch(view, &mut rec) == 0 && !rec.is_null()
            {
                let mut len = 0u32;
                // first call with NULL buf returns required length (chars incl NUL)
                if MsiRecordGetStringW(rec, 1, std::ptr::null_mut(), &mut len) == 0 && len > 0 {
                    let mut buf = vec![0u16; len as usize];
                    if MsiRecordGetStringW(rec, 1, buf.as_mut_ptr(), &mut len) == 0 {
                        let s = String::from_utf16_lossy(&buf[..len.saturating_sub(1) as usize]);
                        result = Some(normalize_guid(&s));
                    }
                }
                MsiCloseHandle(rec);
            }
            if !view.is_null() { MsiCloseHandle(view); }
            MsiCloseHandle(db);
            result
        }
    }

    /// Guid(s).toString() equivalent: "{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}" uppercase.
    fn normalize_guid(s: &str) -> String {
        let t = s.trim();
        let inner = t.trim_start_matches('{').trim_end_matches('}');
        format!("{{{}}}", inner.to_uppercase())
    }

    // ---- VS_VERSIONINFO buffer helpers (VersionInfo.cpp port) ----

    fn write_wstr(buf: &mut Vec<u8>, s: &str) {
        for c in s.encode_utf16() { buf.extend_from_slice(&c.to_le_bytes()); }
        buf.extend_from_slice(&0u16.to_le_bytes());
    }

    /// add32bitPadding — pad to 4-byte boundary (position counted in bytes).
    fn pad4(buf: &mut Vec<u8>) {
        while buf.len() % 4 != 0 { buf.extend_from_slice(&0u16.to_le_bytes()); }
    }

    fn patch_len(buf: &mut Vec<u8>, start: usize) {
        let len = (buf.len() - start) as u16;
        buf[start..start + 2].copy_from_slice(&len.to_le_bytes());
    }

    /// "%d.%d.%d.%d" → [u32;4], each ≤ USHRT_MAX.
    fn parse_version(s: &str) -> Option<[u32; 4]> {
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() != 4 { return None; }
        let mut out = [0u32; 4];
        for (i, p) in parts.iter().enumerate() {
            let v: u32 = p.trim().parse().ok()?;
            if v > 0xFFFF { return None; }
            out[i] = v;
        }
        Some(out)
    }

    /// MAKELONG(components[1], components[0]) etc.
    fn version_ms_ls(c: &[u32; 4]) -> (u32, u32) {
        let ms = (c[1] << 16) | c[0];
        let ls = (c[3] << 16) | c[2];
        (ms, ls)
    }

    /// comparePaths — case-insensitive, short/long-path insensitive.
    pub fn compare_paths(a: &str, b: &str) -> bool {
        let na = long_path(&full_path(a)).to_lowercase();
        let nb = long_path(&full_path(b)).to_lowercase();
        na == nb
    }

    pub fn short_path(p: &str) -> String {
        unsafe {
            let w = wide(p);
            let mut buf = vec![0u16; 32768];
            let n = GetShortPathNameW(w.as_ptr(), buf.as_mut_ptr(), buf.len() as u32);
            if n > 0 && (n as usize) < buf.len() {
                wide_to_string(&buf[..n as usize])
            } else {
                p.to_string()
            }
        }
    }
}

#[cfg(not(windows))]
mod jpkg {
    pub fn reg_open(_: i64, _: &str) -> i64 { 0 }
    pub fn reg_close(_: i64) {}
    pub fn reg_enum_value(_: i64, _: i32) -> Option<String> { None }
    pub fn reg_read_dword(_: i64, _: &str, _: &str, d: i32) -> i32 { d }
    pub fn compare_paths(_: &str, _: &str) -> bool { false }
    pub fn short_path(p: &str) -> String { p.to_string() }
    pub fn begin_update_resource(_: &str) -> i64 { 0 }
    pub fn end_update_resource(_: i64) -> i32 { 0 }
    pub fn embed_msi(_: i64, _: &str) -> i32 { 1 }
    pub fn version_swap(_: i64, _: &[(String, String)]) -> i32 { 1 }
    pub fn icon_swap(_: i64, _: &str) -> i32 { 1 }
}

#[cfg(test)]
mod tests {
    use super::{append_token, bypassed, default_port, parse_proxy_entry, proxy_tokens};

    #[test]
    fn proxy_list_tokenization_matches_c_separators() {
        let tokens = proxy_tokens("http=proxy1:80\thttps=proxy2:443\r\nsocks=s:1080 ;ftp=f:21");
        assert_eq!(
            tokens,
            vec![
                "http=proxy1:80",
                "https=proxy2:443",
                "socks=s:1080",
                "ftp=f:21"
            ]
        );
    }

    #[test]
    fn proxy_entry_scheme_filter_and_prefix() {
        assert_eq!(
            parse_proxy_entry("http=corp:8080", "http"),
            Some(("corp".to_string(), 8080))
        );
        assert_eq!(parse_proxy_entry("http=corp:8080", "https"), None);
        assert_eq!(
            parse_proxy_entry("https://secure:444", "https"),
            Some(("secure".to_string(), 444))
        );
        assert_eq!(
            parse_proxy_entry("plain:3128", "http"),
            Some(("plain".to_string(), 3128))
        );
        assert_eq!(
            parse_proxy_entry("noport", "http"),
            Some(("noport".to_string(), 0))
        );
    }

    #[test]
    fn bypass_prefix_and_local_rules() {
        assert!(bypassed("internal.example.com", "internal.example.com;*.local"));
        assert!(bypassed("intranet", "<local>"));
        assert!(!bypassed("example.com", "<local>"));
        assert!(!bypassed("other.com", "allowed.com"));
    }

    #[test]
    fn default_ports_match_hotspot_table() {
        assert_eq!(default_port("http"), 80);
        assert_eq!(default_port("https"), 443);
        assert_eq!(default_port("ftp"), 80);
        assert_eq!(default_port("socks"), 1080);
        assert_eq!(default_port("socket"), 0);
    }

    #[test]
    fn dns_tokens_are_comma_joined_and_capped() {
        let mut buffer = String::new();
        append_token(&mut buffer, "8.8.8.8");
        append_token(&mut buffer, "1.1.1.1");
        assert_eq!(buffer, "8.8.8.8,1.1.1.1");
        append_token(&mut buffer, "");
        assert_eq!(buffer, "8.8.8.8,1.1.1.1");
    }
}
