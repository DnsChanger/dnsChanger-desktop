use std::net::Ipv4Addr;

use uuid::Uuid;

use crate::error::ValidationError;
use crate::model::{AppData, NewServer, Server};

pub fn add_server(data: &mut AppData, new: NewServer) -> Result<Server, ValidationError> {
    let primary = new.primary.trim();
    let secondary = new
        .secondary
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty());

    if primary.is_empty() {
        return Err(ValidationError::MissingPrimary);
    }

    let mut ipv4 = vec![
        primary
            .parse::<Ipv4Addr>()
            .map_err(|_| ValidationError::InvalidPrimary)?,
    ];

    if let Some(text) = secondary {
        let address = text
            .parse()
            .map_err(|_| ValidationError::InvalidSecondary)?;

        if ipv4.contains(&address) {
            return Err(ValidationError::DuplicateAddresses);
        }

        ipv4.push(address);
    }

    let key = new
        .key
        .filter(|key| data.servers.iter().all(|server| &server.key != key))
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    let server = Server {
        key,
        name: new.name,
        ipv4,
        ipv6: Vec::new(),
        doh: None,
        dot: None,
        avatar: new.avatar,
        rate: new.rate,
        tags: new.tags,
        pinned: false,
    };

    data.servers.push(server.clone());

    Ok(server)
}

pub fn delete_server(data: &mut AppData, key: &str) {
    data.servers.retain(|server| server.key != key);
}

pub fn toggle_pin(data: &mut AppData, key: &str) -> bool {
    let Some(server) = data.servers.iter_mut().find(|server| server.key == key) else {
        return false;
    };

    server.pinned = !server.pinned;

    true
}
