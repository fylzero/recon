use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

use tauri::{AppHandle, State};

use crate::db::tls;
use crate::models::{
    sanitize_color, sanitize_font_family, sanitize_font_size, sanitize_list_font_family,
    sanitize_notifications, sanitize_temperature_unit, sanitize_theme, sanitize_toast_position,
    AppData, ConnectionEntry, ConnectionGroup, Driver, PasswordSource, PreferencesPatch,
    S3Location, SavedQuery, SshAuth, SshTunnel, DEFAULT_EDITOR_FONT_SIZE, DEFAULT_GRID_FONT_SIZE,
    DEFAULT_LIST_FONT_SIZE, DEFAULT_SSH_PORT, MAX_AUTO_COLUMN_WIDTH_MAX, MAX_AUTO_COLUMN_WIDTH_MIN,
    PAGE_SIZE_MAX, PAGE_SIZE_MIN, QUERY_ROW_LIMIT_MAX, QUERY_ROW_LIMIT_MIN, SIDEBAR_WIDTH_MAX,
    SIDEBAR_WIDTH_MIN,
};
use crate::s3::{self, S3Listing};
use crate::{persist, query_log, secrets};

const DEFAULT_GROUP_COLOR: &str = "#16323c";
const SSL_MODES: [&str; 5] = ["disable", "prefer", "require", "verify-ca", "verify-full"];
const CLEARTEXT_NEEDS_ENCRYPTION: &str =
    "Sending the password in clear text needs SSL set to Require or Verify, or an SSH tunnel.";
const IAM_NEEDS_ENCRYPTION: &str = "AWS IAM logins need SSL set to Require or Verify.";
const MONGO_URI_THROUGH_TUNNEL: &str =
    "A connection string can't go through an SSH tunnel, since MongoDB finds the other servers by name. Enter the host and port instead, and Recon talks to that one server directly.";
const HOST_CHECK_THROUGH_TUNNEL: &str =
    "The host name can't be checked through an SSH tunnel. Set SSL to Verify CA instead.";

pub struct AppState {
    pub data: Mutex<AppData>,
}

fn lock(state: &AppState) -> Result<std::sync::MutexGuard<'_, AppData>, String> {
    state.data.lock().map_err(|err| err.to_string())
}

fn find_group_mut<'a>(
    data: &'a mut AppData,
    group_id: &str,
) -> Result<&'a mut ConnectionGroup, String> {
    data.groups
        .iter_mut()
        .find(|group| group.id == group_id)
        .ok_or_else(|| "Group not found".to_string())
}

fn connection_list_mut<'a>(
    data: &'a mut AppData,
    group_id: Option<&str>,
) -> Result<&'a mut Vec<ConnectionEntry>, String> {
    match group_id {
        None => Ok(&mut data.connections),
        Some(id) => Ok(&mut find_group_mut(data, id)?.connections),
    }
}

fn take_connection(data: &mut AppData, connection_id: &str) -> Option<ConnectionEntry> {
    if let Some(index) = data
        .connections
        .iter()
        .position(|entry| entry.id == connection_id)
    {
        return Some(data.connections.remove(index));
    }
    for group in &mut data.groups {
        if let Some(index) = group
            .connections
            .iter()
            .position(|entry| entry.id == connection_id)
        {
            return Some(group.connections.remove(index));
        }
    }
    None
}

fn connection_location(data: &AppData, connection_id: &str) -> Option<(Option<String>, usize)> {
    if let Some(index) = data
        .connections
        .iter()
        .position(|entry| entry.id == connection_id)
    {
        return Some((None, index));
    }
    data.groups.iter().find_map(|group| {
        group
            .connections
            .iter()
            .position(|entry| entry.id == connection_id)
            .map(|index| (Some(group.id.clone()), index))
    })
}

fn sanitize_ssh(ssh: &mut SshTunnel) -> Result<(), String> {
    ssh.host = ssh.host.trim().to_string();
    ssh.user = ssh.user.trim().to_string();
    ssh.key_path = ssh.key_path.trim().to_string();
    if ssh.port == 0 {
        ssh.port = DEFAULT_SSH_PORT;
    }
    if ssh.auth == SshAuth::Password {
        ssh.also_password = false;
    }
    if !ssh.enabled {
        return Ok(());
    }
    if ssh.host.is_empty() {
        return Err("An SSH host is required.".into());
    }
    if ssh.user.is_empty() {
        return Err("An SSH user name is required.".into());
    }
    if ssh.auth == SshAuth::Key && ssh.key_path.is_empty() {
        return Err("Choose an SSH private key file.".into());
    }
    Ok(())
}

fn clear_server_auth(entry: &mut ConnectionEntry) {
    entry.password_source = PasswordSource::Password;
    entry.aws_region.clear();
    entry.aws_profile.clear();
    entry.password_command.clear();
    entry.ssl_ca_path.clear();
    entry.ssl_cert_path.clear();
    entry.ssl_key_path.clear();
}

fn sanitize_password_source(entry: &mut ConnectionEntry) -> Result<(), String> {
    entry.aws_region = entry.aws_region.trim().to_ascii_lowercase();
    entry.aws_profile = entry.aws_profile.trim().to_string();
    entry.password_command = entry.password_command.trim().to_string();
    let keeps_aws = reads_from_s3(entry);
    match entry.password_source {
        PasswordSource::Password => {
            if !keeps_aws {
                entry.aws_region.clear();
                entry.aws_profile.clear();
            }
            entry.password_command.clear();
        }
        PasswordSource::None => {
            if !keeps_aws {
                entry.aws_region.clear();
                entry.aws_profile.clear();
            }
            entry.password_command.clear();
            entry.save_password = false;
            entry.cleartext_auth = false;
        }
        PasswordSource::AwsIam => {
            entry.password_command.clear();
            if entry.aws_region.is_empty() {
                return Err("An AWS region is required for IAM logins.".into());
            }
            if !entry.requires_tls() {
                return Err(IAM_NEEDS_ENCRYPTION.into());
            }
            if entry.driver == Driver::Mysql {
                entry.cleartext_auth = true;
            }
        }
        PasswordSource::Command => {
            if !keeps_aws {
                entry.aws_region.clear();
                entry.aws_profile.clear();
            }
            if entry.password_command.is_empty() {
                return Err("Enter the command that prints the password.".into());
            }
        }
    }
    if entry.password_source.is_fetched() {
        entry.save_password = false;
    }
    Ok(())
}

/// The AWS profile and region also tell the AWS CLI how to read certificates from S3.
fn reads_from_s3(entry: &ConnectionEntry) -> bool {
    [
        &entry.ssl_ca_path,
        &entry.ssl_cert_path,
        &entry.ssl_key_path,
    ]
    .into_iter()
    .any(|location| tls::is_s3(location))
}

fn sanitize_tls(entry: &mut ConnectionEntry) -> Result<(), String> {
    entry.ssl_ca_path = entry.ssl_ca_path.trim().to_string();
    entry.ssl_cert_path = entry.ssl_cert_path.trim().to_string();
    entry.ssl_key_path = entry.ssl_key_path.trim().to_string();
    if !entry.verifies_certificate() {
        entry.ssl_ca_path.clear();
    }
    if !entry.requires_tls() {
        entry.ssl_cert_path.clear();
        entry.ssl_key_path.clear();
    }
    for location in [
        &entry.ssl_ca_path,
        &entry.ssl_cert_path,
        &entry.ssl_key_path,
    ] {
        if !location.is_empty() {
            tls::Location::parse(location)?;
        }
    }
    if entry.ssl_mode == "verify-full" && entry.ssh.enabled {
        return Err(HOST_CHECK_THROUGH_TUNNEL.into());
    }
    if entry.ssl_cert_path.is_empty() != entry.ssl_key_path.is_empty() {
        return Err("Choose both a client certificate and its key, or neither.".into());
    }
    Ok(())
}

pub fn sanitize_connection(mut entry: ConnectionEntry) -> Result<ConnectionEntry, String> {
    entry.name = entry.name.trim().to_string();
    entry.host = entry.host.trim().to_string();
    entry.user = entry.user.trim().to_string();
    entry.database = entry.database.trim().to_string();
    entry.file_path = entry.file_path.trim().to_string();
    entry.header_color = sanitize_color(&entry.header_color).unwrap_or_default();
    let ssl = entry.ssl_mode.trim().to_ascii_lowercase();
    entry.ssl_mode = if SSL_MODES.contains(&ssl.as_str()) {
        ssl
    } else {
        "prefer".into()
    };
    entry.flavor = entry.mysql_flavor();
    if entry.driver != Driver::Mongo {
        entry.uri.clear();
        entry.auth_database.clear();
    }
    match entry.driver {
        Driver::Sqlite => {
            if entry.file_path.is_empty() {
                return Err("Choose a SQLite database file.".into());
            }
            entry.host.clear();
            entry.port = 0;
            entry.user.clear();
            entry.database.clear();
            entry.save_password = false;
            entry.cleartext_auth = false;
            entry.ssh = SshTunnel::default();
            clear_server_auth(&mut entry);
            if entry.name.is_empty() {
                entry.name = Path::new(&entry.file_path)
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "SQLite".into());
            }
        }
        Driver::Redis => {
            if entry.host.is_empty() {
                entry.host = "127.0.0.1".into();
            }
            if entry.port == 0 {
                entry.port = entry.driver.default_port();
            }
            entry.database = match entry.database.as_str() {
                "" => "0".into(),
                index => index
                    .parse::<u32>()
                    .map_err(|_| "The Redis database is a number, like 0.".to_string())?
                    .to_string(),
            };
            entry.file_path.clear();
            entry.cleartext_auth = false;
            // Redis TLS is on or off, and checks the host name whenever it verifies.
            entry.ssl_mode = match entry.ssl_mode.as_str() {
                "prefer" => "disable".into(),
                "verify-ca" => "verify-full".into(),
                mode => mode.into(),
            };
            sanitize_ssh(&mut entry.ssh)?;
            sanitize_tls(&mut entry)?;
            if entry.password_source == PasswordSource::AwsIam {
                return Err("AWS IAM sign-in isn't available for Redis yet.".into());
            }
            sanitize_password_source(&mut entry)?;
            if entry.name.is_empty() {
                entry.name = entry.host.clone();
            }
        }
        Driver::Mongo => {
            entry.uri = entry.uri.trim().to_string();
            entry.auth_database = entry.auth_database.trim().to_string();
            entry.file_path.clear();
            entry.cleartext_auth = false;
            // MongoDB's TLS is on or off, and checks the host name whenever it verifies.
            entry.ssl_mode = match entry.ssl_mode.as_str() {
                "prefer" => "disable".into(),
                "verify-ca" => "verify-full".into(),
                mode => mode.into(),
            };
            if entry.uri.is_empty() {
                if entry.host.is_empty() {
                    entry.host = "127.0.0.1".into();
                }
                if entry.port == 0 {
                    entry.port = entry.driver.default_port();
                }
            } else {
                let (host, port) = crate::mongo::check_uri(&entry.uri)?;
                if entry.ssh.enabled {
                    return Err(MONGO_URI_THROUGH_TUNNEL.into());
                }
                entry.host = host;
                entry.port = port;
                entry.auth_database.clear();
            }
            crate::mongo::check_database_name(&entry.database)?;
            if !entry.auth_database.is_empty() {
                crate::mongo::check_database_name(&entry.auth_database)?;
            }
            sanitize_ssh(&mut entry.ssh)?;
            sanitize_tls(&mut entry)?;
            if entry.password_source == PasswordSource::AwsIam {
                return Err("AWS IAM sign-in isn't available for MongoDB yet.".into());
            }
            sanitize_password_source(&mut entry)?;
            if entry.name.is_empty() {
                entry.name = if entry.database.is_empty() {
                    entry.host.clone()
                } else {
                    format!("{}/{}", entry.host, entry.database)
                };
            }
        }
        Driver::Mysql | Driver::Postgres | Driver::Mssql => {
            if entry.host.is_empty() {
                entry.host = "127.0.0.1".into();
            }
            if entry.port == 0 {
                entry.port = entry.driver.default_port();
            }
            if entry.user.is_empty() {
                return Err("A user name is required.".into());
            }
            entry.file_path.clear();
            sanitize_ssh(&mut entry.ssh)?;
            sanitize_tls(&mut entry)?;
            sanitize_password_source(&mut entry)?;
            if entry.driver != Driver::Mysql {
                entry.cleartext_auth = false;
            }
            if entry.cleartext_auth && !entry.ssh.enabled && !entry.requires_tls() {
                return Err(CLEARTEXT_NEEDS_ENCRYPTION.into());
            }
            if entry.name.is_empty() {
                entry.name = if entry.database.is_empty() {
                    entry.host.clone()
                } else {
                    format!("{}/{}", entry.host, entry.database)
                };
            }
        }
    }
    Ok(entry)
}

fn sanitize_app_data(mut data: AppData) -> Result<AppData, String> {
    data.theme = sanitize_theme(&data.theme);
    data.editor_font_family = sanitize_font_family(&data.editor_font_family);
    data.editor_font_size = sanitize_font_size(data.editor_font_size, DEFAULT_EDITOR_FONT_SIZE);
    data.grid_font_family = sanitize_font_family(&data.grid_font_family);
    data.grid_font_size = sanitize_font_size(data.grid_font_size, DEFAULT_GRID_FONT_SIZE);
    data.list_font_family = sanitize_list_font_family(&data.list_font_family);
    data.list_font_size = sanitize_font_size(data.list_font_size, DEFAULT_LIST_FONT_SIZE);
    data.page_size = data.page_size.clamp(PAGE_SIZE_MIN, PAGE_SIZE_MAX);
    data.query_row_limit = data
        .query_row_limit
        .clamp(QUERY_ROW_LIMIT_MIN, QUERY_ROW_LIMIT_MAX);
    data.sidebar_width = data
        .sidebar_width
        .clamp(SIDEBAR_WIDTH_MIN, SIDEBAR_WIDTH_MAX);
    data.max_auto_column_width = data
        .max_auto_column_width
        .clamp(MAX_AUTO_COLUMN_WIDTH_MIN, MAX_AUTO_COLUMN_WIDTH_MAX);
    data.notifications = sanitize_notifications(&data.notifications);
    data.temperature_unit = sanitize_temperature_unit(&data.temperature_unit);
    data.toast_position = sanitize_toast_position(&data.toast_position);
    if let Some(window) = &mut data.window {
        window.width = window.width.max(crate::models::MIN_WINDOW_WIDTH);
        window.height = window.height.max(crate::models::MIN_WINDOW_HEIGHT);
    }
    let mut connections = Vec::with_capacity(data.connections.len());
    for mut entry in data.connections {
        if entry.id.trim().is_empty() {
            entry.id = uuid::Uuid::new_v4().to_string();
        }
        connections.push(sanitize_connection(entry)?);
    }
    data.connections = connections;
    for group in &mut data.groups {
        if group.id.trim().is_empty() {
            group.id = uuid::Uuid::new_v4().to_string();
        }
        group.name = group.name.trim().to_string();
        if group.name.is_empty() {
            return Err("Every group needs a name".into());
        }
        group.header_color =
            sanitize_color(&group.header_color).unwrap_or_else(|| DEFAULT_GROUP_COLOR.into());
        let mut next = Vec::with_capacity(group.connections.len());
        for mut entry in group.connections.drain(..) {
            if entry.id.trim().is_empty() {
                entry.id = uuid::Uuid::new_v4().to_string();
            }
            next.push(sanitize_connection(entry)?);
        }
        group.connections = next;
    }
    let saved = std::mem::take(&mut data.saved_queries);
    data.saved_queries = saved
        .into_iter()
        .filter(|query| data.find_connection(&query.connection_id).is_some())
        .map(sanitize_saved_query)
        .collect();
    data.s3_locations = std::mem::take(&mut data.s3_locations)
        .into_iter()
        .map(sanitize_s3_location)
        .collect::<Result<_, _>>()
        .map_err(|_| String::from("Every S3 location needs a bucket"))?;
    Ok(data)
}

fn sanitize_s3_location(location: S3Location) -> Result<S3Location, String> {
    let mut location = s3::sanitize(location)?;
    if location.id.trim().is_empty() {
        location.id = uuid::Uuid::new_v4().to_string();
    }
    Ok(location)
}

fn sanitize_saved_query(mut query: SavedQuery) -> SavedQuery {
    if query.id.trim().is_empty() {
        query.id = uuid::Uuid::new_v4().to_string();
    }
    query.name = query.name.trim().to_string();
    if query.name.is_empty() {
        query.name = "Untitled query".into();
    }
    query.description = query.description.trim().to_string();
    query
}

fn reorder_by_ids<T>(
    items: &mut Vec<T>,
    ids: Vec<String>,
    id_of: impl Fn(&T) -> &str,
    label: &str,
) -> Result<(), String> {
    if ids.len() != items.len() {
        return Err(format!("{label} list does not match saved {label}s."));
    }
    let mut by_id: HashMap<String, T> = items
        .drain(..)
        .map(|item| (id_of(&item).to_string(), item))
        .collect();
    let mut next = Vec::with_capacity(ids.len());
    for id in ids {
        let item = by_id
            .remove(&id)
            .ok_or_else(|| format!("{label} not found"))?;
        next.push(item);
    }
    *items = next;
    Ok(())
}

#[tauri::command]
pub fn get_state(state: State<AppState>) -> Result<AppData, String> {
    Ok(lock(&state)?.clone())
}

#[tauri::command]
pub fn create_group(
    app: AppHandle,
    state: State<AppState>,
    name: String,
    header_color: Option<String>,
) -> Result<ConnectionGroup, String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Group name is required".into());
    }
    let group = ConnectionGroup {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        expanded: true,
        header_color: header_color
            .as_deref()
            .and_then(sanitize_color)
            .unwrap_or_else(|| DEFAULT_GROUP_COLOR.into()),
        connections: Vec::new(),
    };
    let mut data = lock(&state)?;
    data.groups.insert(0, group.clone());
    data.dashboard_order.insert(0, group.id.clone());
    persist::save(&app, &data)?;
    Ok(group)
}

#[tauri::command]
pub fn update_group(
    app: AppHandle,
    state: State<AppState>,
    group_id: String,
    name: String,
    header_color: Option<String>,
) -> Result<(), String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Group name is required".into());
    }
    let mut data = lock(&state)?;
    let group = find_group_mut(&mut data, &group_id)?;
    group.name = name;
    if let Some(color) = header_color.as_deref().and_then(sanitize_color) {
        group.header_color = color;
    }
    persist::save(&app, &data)
}

#[tauri::command]
pub fn delete_group(
    app: AppHandle,
    state: State<AppState>,
    group_id: String,
) -> Result<(), String> {
    let mut data = lock(&state)?;
    let index = data
        .groups
        .iter()
        .position(|group| group.id == group_id)
        .ok_or_else(|| "Group not found".to_string())?;
    let group = data.groups.remove(index);
    data.saved_queries.retain(|query| {
        !group
            .connections
            .iter()
            .any(|entry| entry.id == query.connection_id)
    });
    persist::save(&app, &data)?;
    drop(data);
    for entry in group.connections {
        let _ = secrets::delete_all(&entry.id);
    }
    Ok(())
}

#[tauri::command]
pub fn toggle_group(
    app: AppHandle,
    state: State<AppState>,
    group_id: String,
) -> Result<bool, String> {
    let mut data = lock(&state)?;
    let group = find_group_mut(&mut data, &group_id)?;
    group.expanded = !group.expanded;
    let expanded = group.expanded;
    persist::save(&app, &data)?;
    Ok(expanded)
}

#[tauri::command]
pub fn set_all_groups_expanded(
    app: AppHandle,
    state: State<AppState>,
    expanded: bool,
) -> Result<(), String> {
    let mut data = lock(&state)?;
    for group in &mut data.groups {
        group.expanded = expanded;
    }
    persist::save(&app, &data)
}

/**
 * Applies a dashboard order of group ids and ungrouped connection ids. A
 * grouped connection listed here is moved out of its group.
 */
fn arrange_dashboard(data: &mut AppData, ids: Vec<String>) -> Result<(), String> {
    for id in &ids {
        let top_level = data.groups.iter().any(|group| &group.id == id)
            || data.connections.iter().any(|entry| &entry.id == id);
        if !top_level {
            let entry =
                take_connection(data, id).ok_or_else(|| "Connection not found".to_string())?;
            data.connections.push(entry);
        }
    }
    let expected = data.dashboard_ids();
    let unique: std::collections::HashSet<&String> = ids.iter().collect();
    if unique.len() != ids.len()
        || ids.len() != expected.len()
        || !expected.iter().all(|id| unique.contains(id))
    {
        return Err("Dashboard list does not match saved groups and connections.".into());
    }
    let position: HashMap<&str, usize> = ids
        .iter()
        .enumerate()
        .map(|(index, id)| (id.as_str(), index))
        .collect();
    data.groups
        .sort_by_key(|group| position.get(group.id.as_str()).copied());
    data.connections
        .sort_by_key(|entry| position.get(entry.id.as_str()).copied());
    data.dashboard_order = ids;
    Ok(())
}

#[tauri::command]
pub fn reorder_dashboard(
    app: AppHandle,
    state: State<AppState>,
    ids: Vec<String>,
) -> Result<(), String> {
    let mut data = lock(&state)?;
    let mut next = data.clone();
    arrange_dashboard(&mut next, ids)?;
    persist::save(&app, &next)?;
    *data = next;
    Ok(())
}

#[tauri::command]
pub fn save_connection(
    app: AppHandle,
    state: State<AppState>,
    group_id: Option<String>,
    connection: ConnectionEntry,
    password: Option<String>,
    ssh_secret: Option<String>,
    ssh_password: Option<String>,
) -> Result<ConnectionEntry, String> {
    let mut entry = sanitize_connection(connection)?;
    let is_new = entry.id.trim().is_empty();
    if is_new {
        entry.id = uuid::Uuid::new_v4().to_string();
    }
    {
        let mut data = lock(&state)?;
        let location = connection_location(&data, &entry.id);
        if !is_new && location.is_none() {
            return Err("Connection not found".into());
        }
        connection_list_mut(&mut data, group_id.as_deref())?;
        match location {
            Some((current_group, index)) if current_group == group_id => {
                connection_list_mut(&mut data, group_id.as_deref())?[index] = entry.clone();
            }
            _ => {
                take_connection(&mut data, &entry.id);
                connection_list_mut(&mut data, group_id.as_deref())?.push(entry.clone());
            }
        }
        persist::save(&app, &data)?;
    }
    if !entry.save_password {
        secrets::delete(&entry.id)?;
    } else if let Some(password) = password {
        if password.is_empty() {
            secrets::delete(&entry.id)?;
        } else {
            secrets::set(&entry.id, &password)?;
        }
    }
    let ssh_account = secrets::ssh_account(&entry.id);
    if !entry.ssh.uses_secret() {
        secrets::delete(&ssh_account)?;
    } else if let Some(secret) = ssh_secret.filter(|value| !value.is_empty()) {
        secrets::set(&ssh_account, &secret)?;
    }
    let ssh_password_account = secrets::ssh_password_account(&entry.id);
    if !entry.ssh.uses_second_password() {
        secrets::delete(&ssh_password_account)?;
    } else if let Some(password) = ssh_password.filter(|value| !value.is_empty()) {
        secrets::set(&ssh_password_account, &password)?;
    }
    Ok(entry)
}

#[tauri::command]
pub fn remove_connection(
    app: AppHandle,
    state: State<AppState>,
    connection_id: String,
) -> Result<(), String> {
    let removed = {
        let mut data = lock(&state)?;
        let removed = take_connection(&mut data, &connection_id)
            .ok_or_else(|| "Connection not found".to_string())?;
        data.saved_queries
            .retain(|query| query.connection_id != connection_id);
        persist::save(&app, &data)?;
        removed
    };
    let _ = query_log::clear(&connection_id, Some(&removed.name));
    secrets::delete_all(&connection_id)
}

#[tauri::command]
pub fn reorder_connections(
    app: AppHandle,
    state: State<AppState>,
    group_id: Option<String>,
    connection_ids: Vec<String>,
) -> Result<(), String> {
    let mut data = lock(&state)?;
    let list = connection_list_mut(&mut data, group_id.as_deref())?;
    reorder_by_ids(list, connection_ids, |entry| &entry.id, "Connection")?;
    persist::save(&app, &data)
}

#[tauri::command]
pub fn move_connection(
    app: AppHandle,
    state: State<AppState>,
    connection_id: String,
    group_id: Option<String>,
    connection_ids: Vec<String>,
) -> Result<(), String> {
    let mut data = lock(&state)?;
    let mut next = data.clone();
    let entry = take_connection(&mut next, &connection_id)
        .ok_or_else(|| "Connection not found".to_string())?;
    let list = connection_list_mut(&mut next, group_id.as_deref())?;
    list.push(entry);
    reorder_by_ids(list, connection_ids, |entry| &entry.id, "Connection")?;
    persist::save(&app, &next)?;
    *data = next;
    Ok(())
}

#[tauri::command]
pub fn save_query(
    app: AppHandle,
    state: State<AppState>,
    query: SavedQuery,
) -> Result<SavedQuery, String> {
    let mut query = sanitize_saved_query(query);
    query.updated_at = query_log::now_ms();
    let mut data = lock(&state)?;
    if data.find_connection(&query.connection_id).is_none() {
        return Err("Connection not found".into());
    }
    match data
        .saved_queries
        .iter_mut()
        .find(|item| item.id == query.id)
    {
        Some(existing) => *existing = query.clone(),
        None => data.saved_queries.push(query.clone()),
    }
    persist::save(&app, &data)?;
    Ok(query)
}

#[tauri::command]
pub fn delete_saved_query(
    app: AppHandle,
    state: State<AppState>,
    query_id: String,
) -> Result<(), String> {
    let mut data = lock(&state)?;
    data.saved_queries.retain(|query| query.id != query_id);
    persist::save(&app, &data)
}

#[tauri::command]
pub fn has_saved_password(connection_id: String) -> Result<bool, String> {
    Ok(secrets::get(&connection_id)?.is_some())
}

#[tauri::command]
pub fn list_ssh_keys() -> Vec<String> {
    crate::db::ssh::find_private_keys()
}

#[tauri::command]
pub fn has_saved_ssh_secret(connection_id: String) -> Result<bool, String> {
    Ok(secrets::get(&secrets::ssh_account(&connection_id))?.is_some())
}

#[tauri::command]
pub fn has_saved_ssh_password(connection_id: String) -> Result<bool, String> {
    Ok(secrets::get(&secrets::ssh_password_account(&connection_id))?.is_some())
}

#[tauri::command]
pub fn list_ssh_hosts() -> Vec<String> {
    crate::db::ssh_config::list_hosts()
}

#[tauri::command]
pub async fn list_aws_profiles() -> Vec<String> {
    crate::db::credentials::list_aws_profiles().await
}

#[tauri::command]
pub fn save_s3_location(
    app: AppHandle,
    state: State<AppState>,
    location: S3Location,
) -> Result<S3Location, String> {
    let location = sanitize_s3_location(location)?;
    let mut data = lock(&state)?;
    match data
        .s3_locations
        .iter_mut()
        .find(|item| item.id == location.id)
    {
        Some(existing) => *existing = location.clone(),
        None => data.s3_locations.push(location.clone()),
    }
    persist::save(&app, &data)?;
    Ok(location)
}

#[tauri::command]
pub fn delete_s3_location(
    app: AppHandle,
    state: State<AppState>,
    location_id: String,
) -> Result<(), String> {
    let mut data = lock(&state)?;
    data.s3_locations.retain(|item| item.id != location_id);
    persist::save(&app, &data)
}

#[tauri::command]
pub async fn test_s3_location(location: S3Location) -> Result<String, String> {
    s3::test(&s3::sanitize(location)?).await
}

/// Bucket names for the location's profile. Fails when the profile isn't allowed to list buckets.
#[tauri::command]
pub async fn list_s3_buckets(location: S3Location) -> Result<Vec<String>, String> {
    let location = S3Location {
        bucket: "-".into(),
        ..location
    };
    s3::list_buckets(&s3::sanitize(location)?).await
}

#[tauri::command]
pub async fn list_s3_objects(location: S3Location, prefix: String) -> Result<S3Listing, String> {
    s3::list(&s3::sanitize(location)?, &prefix).await
}

#[tauri::command]
pub async fn get_aws_identity(profile: String, region: String) -> Result<s3::AwsIdentity, String> {
    s3::identity(&profile, &region).await
}

#[tauri::command]
pub async fn sign_in_to_aws(profile: String) -> Result<(), String> {
    s3::sign_in(&profile).await
}

#[tauri::command]
pub async fn resolve_ssh_host(host: String) -> Option<crate::db::ssh_config::ResolvedHost> {
    crate::db::ssh_config::resolve(&host).await
}

#[tauri::command]
pub fn update_preferences(
    app: AppHandle,
    state: State<AppState>,
    patch: PreferencesPatch,
) -> Result<AppData, String> {
    let mut data = lock(&state)?;
    if let Some(value) = patch.theme {
        data.theme = sanitize_theme(&value);
    }
    if let Some(value) = patch.editor_font_family {
        data.editor_font_family = sanitize_font_family(&value);
    }
    if let Some(value) = patch.editor_font_size {
        data.editor_font_size = sanitize_font_size(value, DEFAULT_EDITOR_FONT_SIZE);
    }
    if let Some(value) = patch.grid_font_family {
        data.grid_font_family = sanitize_font_family(&value);
    }
    if let Some(value) = patch.grid_font_size {
        data.grid_font_size = sanitize_font_size(value, DEFAULT_GRID_FONT_SIZE);
    }
    if let Some(value) = patch.list_font_family {
        data.list_font_family = sanitize_list_font_family(&value);
    }
    if let Some(value) = patch.list_font_size {
        data.list_font_size = sanitize_font_size(value, DEFAULT_LIST_FONT_SIZE);
    }
    if let Some(value) = patch.page_size {
        data.page_size = value.clamp(PAGE_SIZE_MIN, PAGE_SIZE_MAX);
    }
    if let Some(value) = patch.query_row_limit {
        data.query_row_limit = value.clamp(QUERY_ROW_LIMIT_MIN, QUERY_ROW_LIMIT_MAX);
    }
    if let Some(value) = patch.sidebar_width {
        data.sidebar_width = value.clamp(SIDEBAR_WIDTH_MIN, SIDEBAR_WIDTH_MAX);
    }
    if let Some(value) = patch.max_auto_column_width {
        data.max_auto_column_width =
            value.clamp(MAX_AUTO_COLUMN_WIDTH_MIN, MAX_AUTO_COLUMN_WIDTH_MAX);
    }
    if let Some(value) = patch.auto_apply_filters {
        data.auto_apply_filters = value;
    }
    if let Some(value) = patch.multithreaded_import {
        data.multithreaded_import = value;
    }
    if let Some(value) = patch.notifications {
        data.notifications = sanitize_notifications(&value);
    }
    if let Some(value) = patch.auto_check_updates {
        data.auto_check_updates = value;
    }
    if let Some(machine_stats) = patch.machine_stats {
        data.machine_stats = machine_stats;
    }
    if let Some(value) = patch.temperature_unit {
        data.temperature_unit = sanitize_temperature_unit(&value);
    }
    if let Some(value) = patch.toast_position {
        data.toast_position = sanitize_toast_position(&value);
    }
    persist::save(&app, &data)?;
    Ok(data.clone())
}

#[tauri::command]
pub fn replace_app_data(
    app: AppHandle,
    state: State<AppState>,
    data: AppData,
) -> Result<AppData, String> {
    let sanitized = sanitize_app_data(data)?;
    let mut lock = lock(&state)?;
    *lock = sanitized.clone();
    persist::save(&app, &lock)?;
    Ok(sanitized)
}

#[tauri::command]
pub fn write_text_file(path: String, contents: String) -> Result<(), String> {
    if path.trim().is_empty() {
        return Err("Choose a file to export.".into());
    }
    if let Some(parent) = Path::new(&path).parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|err| format!("Could not create the export folder: {err}"))?;
        }
    }
    std::fs::write(&path, contents).map_err(|err| format!("Could not write the file: {err}"))
}

#[tauri::command]
pub fn read_text_file(path: String) -> Result<String, String> {
    if path.trim().is_empty() {
        return Err("Choose a file to import.".into());
    }
    std::fs::read_to_string(&path).map_err(|err| format!("Could not read the file: {err}"))
}

#[tauri::command]
pub fn settings_file_path(app: AppHandle) -> Result<String, String> {
    persist::data_path(&app)?
        .to_str()
        .map(str::to_string)
        .ok_or_else(|| "Settings path is not valid UTF-8".into())
}

#[tauri::command]
pub fn reveal_settings_file(app: AppHandle) -> Result<(), String> {
    let path = persist::data_path(&app)?;
    if !path.exists() {
        persist::save(&app, &AppData::default())?;
    }
    reveal_in_finder(&path, "settings file")
}

#[tauri::command]
pub fn reveal_path(path: String) -> Result<(), String> {
    reveal_in_finder(Path::new(&path), "file")
}

#[cfg(target_os = "macos")]
fn reveal_in_finder(path: &Path, label: &str) -> Result<(), String> {
    let status = std::process::Command::new("open")
        .arg("-R")
        .arg(path)
        .status()
        .map_err(|err| format!("Could not reveal the {label}: {err}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("Could not reveal the {label}."))
    }
}

#[cfg(not(target_os = "macos"))]
fn reveal_in_finder(path: &Path, label: &str) -> Result<(), String> {
    tauri_plugin_opener::reveal_item_in_dir(path)
        .map_err(|err| format!("Could not reveal the {label}: {err}"))
}

fn connection_name(state: &AppState, connection_id: &str) -> Result<Option<String>, String> {
    Ok(lock(state)?
        .find_connection(connection_id)
        .map(|entry| entry.name.clone()))
}

#[tauri::command]
pub fn query_history(
    state: State<AppState>,
    connection_id: String,
) -> Result<Vec<query_log::QueryLogEntry>, String> {
    let name = connection_name(&state, &connection_id)?;
    Ok(query_log::list(&connection_id, name.as_deref()))
}

#[tauri::command]
pub fn query_history_paused(connection_id: String) -> bool {
    query_log::paused(&connection_id)
}

#[tauri::command]
pub fn set_query_history_paused(connection_id: String, paused: bool) -> Result<(), String> {
    query_log::set_paused(&connection_id, paused)
}

#[tauri::command]
pub fn clear_query_history(state: State<AppState>, connection_id: String) -> Result<(), String> {
    let name = connection_name(&state, &connection_id)?;
    query_log::clear(&connection_id, name.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::MysqlFlavor;

    fn entry(driver: Driver) -> ConnectionEntry {
        ConnectionEntry {
            id: String::new(),
            name: String::new(),
            driver,
            flavor: None,
            host: String::new(),
            port: 0,
            user: "root".into(),
            database: String::new(),
            file_path: String::new(),
            ssl_mode: "bogus".into(),
            header_color: "nope".into(),
            save_password: true,
            cleartext_auth: false,
            password_source: PasswordSource::Password,
            aws_region: String::new(),
            aws_profile: String::new(),
            password_command: String::new(),
            ssl_ca_path: String::new(),
            ssl_cert_path: String::new(),
            ssl_key_path: String::new(),
            uri: String::new(),
            auth_database: String::new(),
            ssh: SshTunnel::default(),
        }
    }

    fn with_tunnel(mut entry: ConnectionEntry) -> ConnectionEntry {
        entry.ssh.enabled = true;
        entry.ssh.host = "bastion.example.com".into();
        entry.ssh.user = "deploy".into();
        entry
    }

    #[test]
    fn aws_iam_needs_region_and_tls_and_turns_on_cleartext() {
        let mut mysql = entry(Driver::Mysql);
        mysql.password_source = PasswordSource::AwsIam;
        mysql.ssl_mode = "require".into();
        mysql.password_command = "echo leftover".into();
        assert!(sanitize_connection(mysql.clone()).is_err());
        mysql.aws_region = " US-EAST-1 ".into();
        let saved = sanitize_connection(mysql.clone()).unwrap();
        assert_eq!(saved.aws_region, "us-east-1");
        assert!(saved.cleartext_auth);
        assert!(!saved.save_password);
        assert!(saved.password_command.is_empty());

        mysql.ssl_mode = "prefer".into();
        assert_eq!(
            sanitize_connection(mysql.clone()).unwrap_err(),
            IAM_NEEDS_ENCRYPTION
        );
        assert_eq!(
            sanitize_connection(with_tunnel(mysql)).unwrap_err(),
            IAM_NEEDS_ENCRYPTION
        );

        let mut postgres = entry(Driver::Postgres);
        postgres.password_source = PasswordSource::AwsIam;
        postgres.aws_region = "eu-west-1".into();
        postgres.ssl_mode = "verify-ca".into();
        assert!(!sanitize_connection(postgres).unwrap().cleartext_auth);
    }

    #[test]
    fn password_command_must_be_set() {
        let mut pg = entry(Driver::Postgres);
        pg.password_source = PasswordSource::Command;
        pg.aws_region = "us-east-1".into();
        assert!(sanitize_connection(pg.clone()).is_err());
        pg.password_command = "  op read op://db/password  ".into();
        let saved = sanitize_connection(pg).unwrap();
        assert_eq!(saved.password_command, "op read op://db/password");
        assert!(saved.aws_region.is_empty());
        assert!(!saved.save_password);
    }

    #[test]
    fn no_password_drops_password_settings() {
        let mut mysql = entry(Driver::Mysql);
        mysql.password_source = PasswordSource::None;
        mysql.save_password = true;
        mysql.cleartext_auth = true;
        mysql.aws_region = "us-east-1".into();
        mysql.aws_profile = "prod".into();
        mysql.password_command = "echo secret".into();
        let saved = sanitize_connection(mysql).unwrap();
        assert_eq!(saved.password_source, PasswordSource::None);
        assert!(!saved.save_password);
        assert!(!saved.cleartext_auth);
        assert!(saved.aws_region.is_empty());
        assert!(saved.aws_profile.is_empty());
        assert!(saved.password_command.is_empty());
    }

    #[test]
    fn validates_certificate_locations_and_keeps_aws_settings_for_s3() {
        let mut pg = entry(Driver::Postgres);
        pg.ssl_mode = "verify-ca".into();
        pg.ssl_ca_path = "http://example.com/ca.pem".into();
        assert_eq!(
            sanitize_connection(pg.clone()).unwrap_err(),
            tls::HTTP_NOT_ALLOWED
        );
        pg.ssl_ca_path = "s3://team-certs".into();
        assert!(sanitize_connection(pg.clone()).is_err());

        pg.ssl_ca_path = "https://truststore.pki.rds.amazonaws.com/global/global-bundle.pem".into();
        pg.aws_profile = "prod".into();
        let saved = sanitize_connection(pg.clone()).unwrap();
        assert!(saved.ssl_ca_path.starts_with("https://"));
        assert!(saved.aws_profile.is_empty());

        pg.ssl_ca_path = "s3://team-certs/db/ca.pem".into();
        pg.aws_region = " EU-WEST-1 ".into();
        let saved = sanitize_connection(pg.clone()).unwrap();
        assert_eq!(saved.aws_profile, "prod");
        assert_eq!(saved.aws_region, "eu-west-1");

        pg.password_source = PasswordSource::Command;
        pg.password_command = "op read op://db/password".into();
        assert_eq!(sanitize_connection(pg.clone()).unwrap().aws_profile, "prod");

        pg.ssl_mode = "prefer".into();
        let saved = sanitize_connection(pg).unwrap();
        assert!(saved.ssl_ca_path.is_empty() && saved.aws_profile.is_empty());
    }

    #[test]
    fn validates_certificate_settings() {
        let mut pg = entry(Driver::Postgres);
        pg.ssl_mode = "verify-full".into();
        pg.ssl_ca_path = " ~/certs/global-bundle.pem ".into();
        assert_eq!(
            sanitize_connection(pg.clone()).unwrap().ssl_ca_path,
            "~/certs/global-bundle.pem"
        );
        assert_eq!(
            sanitize_connection(with_tunnel(pg.clone())).unwrap_err(),
            HOST_CHECK_THROUGH_TUNNEL
        );
        pg.ssl_mode = "verify-ca".into();
        assert!(sanitize_connection(with_tunnel(pg.clone())).is_ok());

        pg.ssl_cert_path = "/tmp/client.pem".into();
        assert!(sanitize_connection(pg.clone()).is_err());
        pg.ssl_key_path = "/tmp/client.key".into();
        assert!(sanitize_connection(pg.clone()).is_ok());

        pg.ssl_mode = "require".into();
        let saved = sanitize_connection(pg.clone()).unwrap();
        assert!(saved.ssl_ca_path.is_empty());
        assert_eq!(saved.ssl_cert_path, "/tmp/client.pem");

        pg.ssl_mode = "prefer".into();
        let saved = sanitize_connection(pg).unwrap();
        assert!(saved.ssl_cert_path.is_empty() && saved.ssl_key_path.is_empty());
    }

    #[test]
    fn validates_ssh_tunnels() {
        let mut mysql = entry(Driver::Mysql);
        mysql.ssh.enabled = true;
        assert!(sanitize_connection(mysql.clone()).is_err());
        mysql.ssh.host = " bastion.example.com ".into();
        mysql.ssh.user = "deploy".into();
        mysql.ssh.port = 0;
        let saved = sanitize_connection(mysql.clone()).unwrap();
        assert_eq!(saved.ssh.host, "bastion.example.com");
        assert_eq!(saved.ssh.port, 22);
        mysql.ssh.auth = SshAuth::Key;
        assert!(sanitize_connection(mysql.clone()).is_err());
        mysql.ssh.key_path = "~/.ssh/id_ed25519".into();
        mysql.ssh.also_password = true;
        assert!(sanitize_connection(mysql.clone())
            .unwrap()
            .ssh
            .uses_second_password());
        mysql.ssh.auth = SshAuth::Password;
        assert!(!sanitize_connection(mysql).unwrap().ssh.also_password);

        let mut lite = entry(Driver::Sqlite);
        lite.file_path = "/tmp/app.db".into();
        lite.ssh.enabled = true;
        assert!(!sanitize_connection(lite).unwrap().ssh.enabled);
    }

    #[test]
    fn cleartext_auth_is_mysql_only_and_needs_encryption() {
        let mut mysql = entry(Driver::Mysql);
        mysql.cleartext_auth = true;
        mysql.ssl_mode = "prefer".into();
        assert_eq!(
            sanitize_connection(mysql.clone()).unwrap_err(),
            CLEARTEXT_NEEDS_ENCRYPTION
        );
        mysql.ssl_mode = "require".into();
        assert!(sanitize_connection(mysql.clone()).unwrap().cleartext_auth);

        mysql.ssl_mode = "disable".into();
        mysql.ssh.enabled = true;
        mysql.ssh.host = "bastion.example.com".into();
        mysql.ssh.user = "deploy".into();
        assert!(sanitize_connection(mysql).unwrap().cleartext_auth);

        let mut postgres = entry(Driver::Postgres);
        postgres.cleartext_auth = true;
        assert!(!sanitize_connection(postgres).unwrap().cleartext_auth);
    }

    #[test]
    fn only_mysql_keeps_a_flavor() {
        let mut maria = entry(Driver::Mysql);
        maria.flavor = Some(MysqlFlavor::Mariadb);
        let maria = sanitize_connection(maria).unwrap();
        assert_eq!(maria.flavor, Some(MysqlFlavor::Mariadb));
        assert_eq!(maria.port, 3306);

        let mut pg = entry(Driver::Postgres);
        pg.flavor = Some(MysqlFlavor::Singlestore);
        assert_eq!(sanitize_connection(pg).unwrap().flavor, None);
    }

    #[test]
    fn server_connections_get_defaults() {
        let mysql = sanitize_connection(entry(Driver::Mysql)).unwrap();
        assert_eq!(mysql.host, "127.0.0.1");
        assert_eq!(mysql.port, 3306);
        assert_eq!(mysql.ssl_mode, "prefer");
        assert_eq!(mysql.header_color, "");
        assert_eq!(mysql.name, "127.0.0.1");

        let mut pg = entry(Driver::Postgres);
        pg.database = "app".into();
        let pg = sanitize_connection(pg).unwrap();
        assert_eq!(pg.port, 5432);
        assert_eq!(pg.name, "127.0.0.1/app");
    }

    #[test]
    fn server_connections_require_user() {
        let mut mysql = entry(Driver::Mysql);
        mysql.user = " ".into();
        assert!(sanitize_connection(mysql).is_err());
    }

    #[test]
    fn sqlite_requires_file_and_drops_server_fields() {
        assert!(sanitize_connection(entry(Driver::Sqlite)).is_err());
        let mut lite = entry(Driver::Sqlite);
        lite.file_path = "/tmp/app.db".into();
        lite.password_source = PasswordSource::Command;
        lite.password_command = "echo hi".into();
        lite.ssl_ca_path = "/tmp/ca.pem".into();
        let lite = sanitize_connection(lite).unwrap();
        assert_eq!(lite.name, "app");
        assert!(lite.user.is_empty());
        assert!(!lite.save_password);
        assert_eq!(lite.password_source, PasswordSource::Password);
        assert!(lite.password_command.is_empty() && lite.ssl_ca_path.is_empty());
    }

    #[test]
    fn moves_connections_between_groups() {
        let mut data = AppData::default();
        data.groups.push(ConnectionGroup {
            id: "g1".into(),
            name: "Work".into(),
            expanded: true,
            header_color: DEFAULT_GROUP_COLOR.into(),
            connections: Vec::new(),
        });
        let mut conn = sanitize_connection(entry(Driver::Mysql)).unwrap();
        conn.id = "c1".into();
        data.connections.push(conn);
        assert_eq!(connection_location(&data, "c1"), Some((None, 0)));
        let taken = take_connection(&mut data, "c1").unwrap();
        find_group_mut(&mut data, "g1")
            .unwrap()
            .connections
            .push(taken);
        assert_eq!(
            connection_location(&data, "c1"),
            Some((Some("g1".into()), 0))
        );
        assert!(data.connections.is_empty());
    }

    #[test]
    fn arranges_groups_and_connections_together() {
        let mut data = AppData::default();
        for id in ["g1", "g2"] {
            data.groups.push(ConnectionGroup {
                id: id.into(),
                name: id.into(),
                expanded: true,
                header_color: DEFAULT_GROUP_COLOR.into(),
                connections: Vec::new(),
            });
        }
        let conn = |id: &str| {
            let mut conn = sanitize_connection(entry(Driver::Mysql)).unwrap();
            conn.id = id.into();
            conn
        };
        data.connections.push(conn("c1"));
        data.groups[1].connections.push(conn("c2"));
        assert_eq!(data.dashboard_ids(), ["c1", "g1", "g2"]);

        let ids = |items: &[&str]| items.iter().map(|id| id.to_string()).collect::<Vec<_>>();
        arrange_dashboard(&mut data, ids(&["g2", "c2", "c1", "g1"])).unwrap();
        assert_eq!(data.dashboard_ids(), ["g2", "c2", "c1", "g1"]);
        assert_eq!(connection_location(&data, "c2"), Some((None, 0)));
        assert_eq!(data.groups[0].id, "g2");
        assert!(data.groups[0].connections.is_empty());

        assert!(arrange_dashboard(&mut data, ids(&["g2", "c1", "g1"])).is_err());
        assert!(arrange_dashboard(&mut data, ids(&["g2", "c2", "c2", "c1", "g1"])).is_err());
    }

    #[test]
    fn sanitizes_saved_queries_and_drops_orphans() {
        let mut data = AppData::default();
        let mut conn = sanitize_connection(entry(Driver::Mysql)).unwrap();
        conn.id = "c1".into();
        data.connections.push(conn);
        let query = |connection_id: &str, name: &str| SavedQuery {
            id: String::new(),
            connection_id: connection_id.into(),
            name: name.into(),
            description: "  counts users \n".into(),
            sql: "SELECT 1;".into(),
            updated_at: 0,
        };
        data.saved_queries = vec![query("c1", "  "), query("gone", "Orphan")];
        let data = sanitize_app_data(data).unwrap();
        assert_eq!(data.saved_queries.len(), 1);
        let saved = &data.saved_queries[0];
        assert!(!saved.id.is_empty());
        assert_eq!(saved.name, "Untitled query");
        assert_eq!(saved.description, "counts users");
        assert_eq!(saved.sql, "SELECT 1;");
    }
}
