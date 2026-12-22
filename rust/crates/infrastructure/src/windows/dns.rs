use std::net::Ipv4Addr;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

use dnsc_core::error::DnsError;
use dnsc_core::model::Adapter;
use dnsc_core::ports::DnsGateway;
use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_FILE_NOT_FOUND, NO_ERROR, WIN32_ERROR,
};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    DNS_INTERFACE_SETTINGS, DNS_INTERFACE_SETTINGS_VERSION1, DNS_SETTING_NAMESERVER,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows_sys::core::GUID;

use super::adapters::{list_adapters, wide_to_string};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Default)]
pub struct WindowsDnsGateway {
    /// Missing before Windows 10 build 19041, where netsh and the registry are used.
    api: Option<SettingsApi>,
}

impl WindowsDnsGateway {
    pub fn new() -> Self {
        Self {
            api: SettingsApi::load(),
        }
    }

    fn name_of(&self, id: &str) -> Result<String, DnsError> {
        list_adapters()?
            .into_iter()
            .find(|adapter| adapter.id == id)
            .map(|adapter| adapter.name)
            .ok_or(DnsError::AdapterNotFound)
    }
}

impl DnsGateway for WindowsDnsGateway {
    fn adapters(&self) -> Result<Vec<Adapter>, DnsError> {
        list_adapters()
    }

    fn static_dns(&self, id: &str) -> Result<Vec<Ipv4Addr>, DnsError> {
        match &self.api {
            Some(api) => api.read(guid_from_id(id)?),
            None => read_from_registry(id),
        }
    }

    fn set_dns(&self, id: &str, servers: &[Ipv4Addr]) -> Result<(), DnsError> {
        if servers.is_empty() {
            return Err(DnsError::NoAddress);
        }

        if let Some(api) = &self.api {
            return api.write(guid_from_id(id)?, &name_server_string(servers));
        }

        for arguments in netsh_set_commands(&self.name_of(id)?, servers) {
            run_system("netsh.exe", &arguments)?;
        }

        Ok(())
    }

    fn reset_dns(&self, id: &str) -> Result<(), DnsError> {
        match &self.api {
            Some(api) => api.write(guid_from_id(id)?, ""),
            None => run_system("netsh.exe", &netsh_reset_command(&self.name_of(id)?)),
        }
    }

    fn flush(&self) -> Result<(), DnsError> {
        run_system("ipconfig.exe", &["/flushdns"])
    }
}

type GetSettings = unsafe extern "system" fn(GUID, *mut DNS_INTERFACE_SETTINGS) -> WIN32_ERROR;
type SetSettings = unsafe extern "system" fn(GUID, *const DNS_INTERFACE_SETTINGS) -> WIN32_ERROR;
type FreeSettings = unsafe extern "system" fn(*mut DNS_INTERFACE_SETTINGS);

struct SettingsApi {
    get: GetSettings,
    set: SetSettings,
    free: FreeSettings,
}

impl SettingsApi {
    fn load() -> Option<Self> {
        // SAFETY: iphlpapi is already loaded, and each symbol matches its documented signature.
        unsafe {
            let module = GetModuleHandleW(wide("iphlpapi.dll").as_ptr());

            if module.is_null() {
                return None;
            }

            let get = GetProcAddress(module, c"GetInterfaceDnsSettings".as_ptr().cast())?;
            let set = GetProcAddress(module, c"SetInterfaceDnsSettings".as_ptr().cast())?;
            let free = GetProcAddress(module, c"FreeInterfaceDnsSettings".as_ptr().cast())?;

            Some(Self {
                get: std::mem::transmute::<unsafe extern "system" fn() -> isize, GetSettings>(get),
                set: std::mem::transmute::<unsafe extern "system" fn() -> isize, SetSettings>(set),
                free: std::mem::transmute::<unsafe extern "system" fn() -> isize, FreeSettings>(
                    free,
                ),
            })
        }
    }

    fn read(&self, interface: GUID) -> Result<Vec<Ipv4Addr>, DnsError> {
        let mut settings = DNS_INTERFACE_SETTINGS {
            Version: DNS_INTERFACE_SETTINGS_VERSION1,
            ..Default::default()
        };

        // SAFETY: `settings` carries its version and is freed by the matching function.
        unsafe {
            let code = (self.get)(interface, &mut settings);

            if code != NO_ERROR {
                return Err(error_from_code(code));
            }

            let servers = parse_name_servers(&wide_to_string(settings.NameServer));
            (self.free)(&mut settings);

            Ok(servers)
        }
    }

    fn write(&self, interface: GUID, name_servers: &str) -> Result<(), DnsError> {
        let mut text = wide(name_servers);

        let settings = DNS_INTERFACE_SETTINGS {
            Version: DNS_INTERFACE_SETTINGS_VERSION1,
            Flags: u64::from(DNS_SETTING_NAMESERVER),
            NameServer: text.as_mut_ptr(),
            ..Default::default()
        };

        // SAFETY: `settings` and the string it points to outlive the call.
        let code = unsafe { (self.set)(interface, &settings) };

        if code == NO_ERROR {
            Ok(())
        } else {
            Err(error_from_code(code))
        }
    }
}

fn read_from_registry(id: &str) -> Result<Vec<Ipv4Addr>, DnsError> {
    let key = wide(&format!(
        r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{id}"
    ));
    let value = wide("NameServer");
    let mut buffer = [0u16; 512];
    let mut size = size_of_val(&buffer) as u32;

    // SAFETY: the buffer is writable for `size` bytes.
    let code = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut size,
        )
    };

    match code {
        NO_ERROR => {
            let text = String::from_utf16_lossy(&buffer[..size as usize / 2]);

            Ok(parse_name_servers(text.trim_end_matches('\0')))
        }
        ERROR_FILE_NOT_FOUND => Ok(Vec::new()),
        other => Err(error_from_code(other)),
    }
}

/// Runs a tool from System32 by full path, so a changed `PATH` cannot break or replace it.
fn run_system(tool: &str, arguments: &[impl AsRef<str>]) -> Result<(), DnsError> {
    let root = std::env::var_os("SystemRoot").map_or_else(|| r"C:\Windows".into(), PathBuf::from);

    let status = Command::new(root.join("System32").join(tool))
        .args(arguments.iter().map(AsRef::as_ref))
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| DnsError::Os(error.raw_os_error().unwrap_or_default() as u32))?
        .status;

    if status.success() {
        Ok(())
    } else {
        Err(DnsError::Os(status.code().unwrap_or_default() as u32))
    }
}

fn netsh_set_commands(name: &str, servers: &[Ipv4Addr]) -> Vec<Vec<String>> {
    servers
        .iter()
        .enumerate()
        .map(|(index, server)| {
            let mut command = netsh_dns(if index == 0 { "set" } else { "add" }, name);

            if index == 0 {
                command.push("source=static".into());
            }

            command.push(format!("address={server}"));

            if index > 0 {
                command.push(format!("index={}", index + 1));
            }

            command.push("validate=no".into());

            command
        })
        .collect()
}

fn netsh_reset_command(name: &str) -> Vec<String> {
    let mut command = netsh_dns("set", name);
    command.push("source=dhcp".into());

    command
}

fn netsh_dns(verb: &str, name: &str) -> Vec<String> {
    let name = format!("name={name}");

    ["interface", "ipv4", verb, "dnsservers", &name]
        .map(String::from)
        .to_vec()
}

fn name_server_string(servers: &[Ipv4Addr]) -> String {
    let list: Vec<String> = servers.iter().map(Ipv4Addr::to_string).collect();

    list.join(",")
}

fn parse_name_servers(text: &str) -> Vec<Ipv4Addr> {
    text.split([',', ' '])
        .filter_map(|part| part.parse().ok())
        .collect()
}

fn error_from_code(code: u32) -> DnsError {
    match code {
        ERROR_ACCESS_DENIED => DnsError::AccessDenied,
        other => DnsError::Os(other),
    }
}

fn guid_from_id(id: &str) -> Result<GUID, DnsError> {
    let hex: String = id.chars().filter(char::is_ascii_hexdigit).collect();

    match u128::from_str_radix(&hex, 16) {
        Ok(value) if hex.len() == 32 => Ok(GUID::from_u128(value)),
        _ => Err(DnsError::AdapterNotFound),
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use dnsc_core::error::DnsError;

    use super::*;

    #[test]
    fn name_servers_round_trip() {
        let list = [Ipv4Addr::new(1, 1, 1, 1), Ipv4Addr::new(1, 0, 0, 1)];

        assert_eq!(name_server_string(&list), "1.1.1.1,1.0.0.1");
        assert_eq!(parse_name_servers("1.1.1.1 1.0.0.1"), list);
        assert_eq!(parse_name_servers("1.1.1.1,1.0.0.1"), list);
        assert_eq!(parse_name_servers(""), Vec::<Ipv4Addr>::new());
    }

    #[test]
    fn access_denied_is_named() {
        assert_eq!(error_from_code(5), DnsError::AccessDenied);
        assert_eq!(error_from_code(87), DnsError::Os(87));
    }

    #[test]
    fn adapter_ids_become_guids() {
        let guid = guid_from_id("{4D36E972-E325-11CE-BFC1-08002BE10318}").unwrap();

        assert_eq!(guid.data1, 0x4D36_E972);
        assert_eq!(guid.data4, [0xBF, 0xC1, 0x08, 0x00, 0x2B, 0xE1, 0x03, 0x18]);
        assert!(guid_from_id("eth0").is_err());
    }

    #[test]
    fn netsh_fallback_commands() {
        let list = [Ipv4Addr::new(1, 1, 1, 1), Ipv4Addr::new(1, 0, 0, 1)];

        assert_eq!(
            netsh_set_commands("Wi-Fi", &list),
            [
                vec![
                    "interface",
                    "ipv4",
                    "set",
                    "dnsservers",
                    "name=Wi-Fi",
                    "source=static",
                    "address=1.1.1.1",
                    "validate=no"
                ],
                vec![
                    "interface",
                    "ipv4",
                    "add",
                    "dnsservers",
                    "name=Wi-Fi",
                    "address=1.0.0.1",
                    "index=2",
                    "validate=no"
                ],
            ]
        );
        assert_eq!(
            netsh_reset_command("Wi-Fi"),
            [
                "interface",
                "ipv4",
                "set",
                "dnsservers",
                "name=Wi-Fi",
                "source=dhcp"
            ]
        );
    }
}
