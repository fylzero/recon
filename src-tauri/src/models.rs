use serde::{Deserialize, Serialize};

fn default_code_font() -> String {
    "jetbrains".into()
}

fn default_list_font() -> String {
    "ui".into()
}

fn default_editor_font_size() -> f64 {
    DEFAULT_EDITOR_FONT_SIZE
}

fn default_grid_font_size() -> f64 {
    DEFAULT_GRID_FONT_SIZE
}

fn default_list_font_size() -> f64 {
    DEFAULT_LIST_FONT_SIZE
}

fn default_page_size() -> u32 {
    300
}

fn default_query_row_limit() -> u32 {
    10_000
}

fn default_sidebar_width() -> u32 {
    260
}

fn default_max_auto_column_width() -> u32 {
    480
}

fn default_auto_apply_filters() -> bool {
    true
}

fn default_notifications() -> String {
    "background".into()
}

pub fn sanitize_notifications(value: &str) -> String {
    match value.trim() {
        "always" => "always".into(),
        "off" => "off".into(),
        _ => default_notifications(),
    }
}

fn default_temperature_unit() -> String {
    "fahrenheit".into()
}

pub fn sanitize_temperature_unit(value: &str) -> String {
    match value.trim() {
        "celsius" => "celsius".into(),
        _ => default_temperature_unit(),
    }
}

fn default_toast_position() -> String {
    "bottom-left".into()
}

/// One of the nine spots in src/toastPosition.ts; anything else is bottom left.
pub fn sanitize_toast_position(value: &str) -> String {
    match value.trim() {
        value @ ("top-left" | "top-center" | "top-right" | "middle-left" | "middle-center"
        | "middle-right" | "bottom-left" | "bottom-center" | "bottom-right") => value.into(),
        _ => default_toast_position(),
    }
}

fn default_theme() -> String {
    "system".into()
}

pub fn sanitize_theme(value: &str) -> String {
    match value.trim() {
        "light" => "light".into(),
        "dark" => "dark".into(),
        _ => default_theme(),
    }
}

fn default_header_color() -> String {
    "#16323c".into()
}

fn default_ssl_mode() -> String {
    "prefer".into()
}

fn default_true() -> bool {
    true
}

pub const DEFAULT_EDITOR_FONT_SIZE: f64 = 14.0;
pub const DEFAULT_GRID_FONT_SIZE: f64 = 13.0;
pub const DEFAULT_LIST_FONT_SIZE: f64 = 12.5;
pub const PAGE_SIZE_MIN: u32 = 50;
pub const PAGE_SIZE_MAX: u32 = 5_000;
pub const QUERY_ROW_LIMIT_MIN: u32 = 100;
pub const QUERY_ROW_LIMIT_MAX: u32 = 200_000;
pub const SIDEBAR_WIDTH_MIN: u32 = 180;
pub const SIDEBAR_WIDTH_MAX: u32 = 560;
pub const MAX_AUTO_COLUMN_WIDTH_MIN: u32 = 120;
pub const MAX_AUTO_COLUMN_WIDTH_MAX: u32 = 1_600;

pub fn sanitize_font_family(value: &str) -> String {
    sanitize_font_family_or(value, default_code_font)
}

pub fn sanitize_list_font_family(value: &str) -> String {
    sanitize_font_family_or(value, default_list_font)
}

fn sanitize_font_family_or(value: &str, default: fn() -> String) -> String {
    let value = value.trim();
    if value.is_empty()
        || value.len() > 80
        || value
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\' | ';' | '{' | '}'))
    {
        return default();
    }
    match value.to_ascii_lowercase().as_str() {
        "ui" | "inter" | "interface" => "ui".into(),
        "jetbrains" | "jetbrains mono" => "jetbrains".into(),
        "system" | "system mono" | "default" | "ui-monospace" => "system".into(),
        "sf-mono" | "sf mono" | "sfmono" => "sf-mono".into(),
        "menlo" => "menlo".into(),
        "monaco" => "monaco".into(),
        "courier" | "courier new" => "courier".into(),
        _ => value.replace(['\'', '"'], ""),
    }
}

pub fn sanitize_font_size(value: f64, default: f64) -> f64 {
    if !value.is_finite() {
        return default;
    }
    let clamped = value.clamp(9.0, 22.0);
    (clamped * 2.0).round() / 2.0
}

pub fn sanitize_color(color: &str) -> Option<String> {
    let color = color.trim();
    let hex = color.strip_prefix('#')?;
    if (hex.len() == 6 || hex.len() == 3) && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(color.to_string())
    } else {
        None
    }
}

pub const MIN_WINDOW_WIDTH: u32 = 960;
pub const MIN_WINDOW_HEIGHT: u32 = 640;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowState {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub maximized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Driver {
    Mysql,
    Postgres,
    Sqlite,
    Mssql,
    Redis,
    #[serde(rename = "mongodb")]
    Mongo,
}

impl Driver {
    pub fn default_port(self) -> u16 {
        match self {
            Driver::Mysql => 3306,
            Driver::Postgres => 5432,
            Driver::Sqlite => 0,
            Driver::Mssql => 1433,
            Driver::Redis => 6379,
            Driver::Mongo => 27017,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Driver::Mysql => "MySQL",
            Driver::Postgres => "PostgreSQL",
            Driver::Sqlite => "SQLite",
            Driver::Mssql => "SQL Server",
            Driver::Redis => "Redis",
            Driver::Mongo => "MongoDB",
        }
    }
}

/// Servers that speak the MySQL protocol and connect through the MySQL driver, but show
/// up as their own database type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MysqlFlavor {
    Mariadb,
    Singlestore,
}

impl MysqlFlavor {
    pub fn label(self) -> &'static str {
        match self {
            MysqlFlavor::Mariadb => "MariaDB",
            MysqlFlavor::Singlestore => "SingleStore",
        }
    }
}

pub const DEFAULT_SSH_PORT: u16 = 22;

fn default_ssh_port() -> u16 {
    DEFAULT_SSH_PORT
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SshAuth {
    #[default]
    Password,
    Key,
    Agent,
}

/// Where the database password comes from each time a connection signs in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PasswordSource {
    #[default]
    Password,
    /// Connect without supplying a database password.
    None,
    /// A short-lived RDS token from `aws rds generate-db-auth-token`.
    AwsIam,
    /// Whatever a shell command prints.
    Command,
}

impl PasswordSource {
    pub fn is_fetched(self) -> bool {
        matches!(self, PasswordSource::AwsIam | PasswordSource::Command)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SshTunnel {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub host: String,
    #[serde(default = "default_ssh_port")]
    pub port: u16,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub auth: SshAuth,
    #[serde(default)]
    pub key_path: String,
    /// The server asks for the SSH password after accepting the key or agent login.
    #[serde(default)]
    pub also_password: bool,
}

impl Default for SshTunnel {
    fn default() -> Self {
        Self {
            enabled: false,
            host: String::new(),
            port: DEFAULT_SSH_PORT,
            user: String::new(),
            auth: SshAuth::default(),
            key_path: String::new(),
            also_password: false,
        }
    }
}

impl SshTunnel {
    pub fn uses_secret(&self) -> bool {
        self.enabled && self.auth != SshAuth::Agent
    }

    pub fn uses_second_password(&self) -> bool {
        self.enabled && self.auth != SshAuth::Password && self.also_password
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionEntry {
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub driver: Driver,
    /// MySQL only: the server is MariaDB or SingleStore rather than MySQL itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flavor: Option<MysqlFlavor>,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub database: String,
    #[serde(default)]
    pub file_path: String,
    #[serde(default = "default_ssl_mode")]
    pub ssl_mode: String,
    #[serde(default)]
    pub header_color: String,
    #[serde(default = "default_true")]
    pub save_password: bool,
    /// MySQL only: allow mysql_clear_password, for PAM, LDAP, and AWS IAM logins.
    #[serde(default)]
    pub cleartext_auth: bool,
    #[serde(default)]
    pub password_source: PasswordSource,
    #[serde(default)]
    pub aws_region: String,
    #[serde(default)]
    pub aws_profile: String,
    #[serde(default)]
    pub password_command: String,
    /// CA certificate (PEM) to verify the server with, instead of the public roots.
    #[serde(default)]
    pub ssl_ca_path: String,
    #[serde(default)]
    pub ssl_cert_path: String,
    #[serde(default)]
    pub ssl_key_path: String,
    /// MongoDB only: a mongodb:// or mongodb+srv:// connection string, used instead of
    /// the host and port. It never holds the password, which stays in the keychain.
    #[serde(default)]
    pub uri: String,
    /// MongoDB only: the database the user signs in against (authSource), "admin" when empty.
    #[serde(default)]
    pub auth_database: String,
    #[serde(default)]
    pub ssh: SshTunnel,
}

impl ConnectionEntry {
    /// The flavor that applies, which only a MySQL connection can have.
    pub fn mysql_flavor(&self) -> Option<MysqlFlavor> {
        self.flavor.filter(|_| self.driver == Driver::Mysql)
    }

    /// The database type to name in messages: MariaDB or SingleStore instead of MySQL.
    pub fn type_label(&self) -> &'static str {
        self.mysql_flavor()
            .map_or_else(|| self.driver.label(), MysqlFlavor::label)
    }

    pub fn verifies_certificate(&self) -> bool {
        self.ssl_mode.starts_with("verify-")
    }

    pub fn requires_tls(&self) -> bool {
        self.ssl_mode == "require" || self.verifies_certificate()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionGroup {
    pub id: String,
    pub name: String,
    #[serde(default = "default_true")]
    pub expanded: bool,
    #[serde(default = "default_header_color")]
    pub header_color: String,
    #[serde(default)]
    pub connections: Vec<ConnectionEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedQuery {
    #[serde(default)]
    pub id: String,
    pub connection_id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub sql: String,
    #[serde(default)]
    pub updated_at: u64,
}

/// A bucket, and optionally a folder in it, that backups and imports can use through the AWS CLI.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct S3Location {
    pub id: String,
    pub name: String,
    /// The AWS CLI profile, or empty for its default credentials.
    pub profile: String,
    /// Empty uses the profile's region.
    pub region: String,
    pub bucket: String,
    /// A folder inside the bucket, ending in "/" when set.
    pub prefix: String,
    /// For S3-compatible storage such as Cloudflare R2 or MinIO.
    pub endpoint: String,
    /// "" leaves it to the bucket's default, or "AES256" or "aws:kms".
    pub encryption: String,
    pub kms_key_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppData {
    #[serde(default)]
    pub groups: Vec<ConnectionGroup>,
    #[serde(default)]
    pub connections: Vec<ConnectionEntry>,
    /// Group ids and ungrouped connection ids, in dashboard order.
    #[serde(default)]
    pub dashboard_order: Vec<String>,
    #[serde(default)]
    pub saved_queries: Vec<SavedQuery>,
    #[serde(default)]
    pub s3_locations: Vec<S3Location>,
    /// Color theme: "system", "light", or "dark".
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_code_font")]
    pub editor_font_family: String,
    #[serde(default = "default_editor_font_size")]
    pub editor_font_size: f64,
    #[serde(default = "default_code_font")]
    pub grid_font_family: String,
    #[serde(default = "default_grid_font_size")]
    pub grid_font_size: f64,
    #[serde(default = "default_list_font")]
    pub list_font_family: String,
    #[serde(default = "default_list_font_size")]
    pub list_font_size: f64,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
    #[serde(default = "default_query_row_limit")]
    pub query_row_limit: u32,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: u32,
    #[serde(default = "default_max_auto_column_width")]
    pub max_auto_column_width: u32,
    /// Table filters reload the rows as they're edited, instead of waiting for Apply.
    #[serde(default = "default_auto_apply_filters")]
    pub auto_apply_filters: bool,
    /// Import a file over several connections when its result can't depend on statement order.
    #[serde(default = "default_true")]
    pub multithreaded_import: bool,
    /// When to use system notifications: "background", "always", or "off".
    #[serde(default = "default_notifications")]
    pub notifications: String,
    /// Look for a new release at launch and every few hours, and say when one
    /// is ready to install.
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    /// Import and restore may show this machine's load and temperature.
    #[serde(default)]
    pub machine_stats: bool,
    /// Unit for machine temperatures: "fahrenheit" or "celsius".
    #[serde(default = "default_temperature_unit")]
    pub temperature_unit: String,
    /// Where toasts show in the window: "top-left", "middle-center",
    /// "bottom-right" and so on, nine in all.
    #[serde(default = "default_toast_position")]
    pub toast_position: String,
    #[serde(default)]
    pub window: Option<WindowState>,
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            groups: Vec::new(),
            connections: Vec::new(),
            dashboard_order: Vec::new(),
            saved_queries: Vec::new(),
            s3_locations: Vec::new(),
            theme: default_theme(),
            editor_font_family: default_code_font(),
            editor_font_size: default_editor_font_size(),
            grid_font_family: default_code_font(),
            grid_font_size: default_grid_font_size(),
            list_font_family: default_list_font(),
            list_font_size: default_list_font_size(),
            page_size: default_page_size(),
            query_row_limit: default_query_row_limit(),
            sidebar_width: default_sidebar_width(),
            max_auto_column_width: default_max_auto_column_width(),
            auto_apply_filters: default_auto_apply_filters(),
            multithreaded_import: true,
            notifications: default_notifications(),
            auto_check_updates: true,
            machine_stats: false,
            temperature_unit: default_temperature_unit(),
            toast_position: default_toast_position(),
            window: None,
        }
    }
}

impl AppData {
    pub fn find_connection(&self, connection_id: &str) -> Option<&ConnectionEntry> {
        self.connections
            .iter()
            .chain(
                self.groups
                    .iter()
                    .flat_map(|group| group.connections.iter()),
            )
            .find(|entry| entry.id == connection_id)
    }

    /**
     * The saved dashboard order without stale ids. Anything missing from it
     * follows, ungrouped connections first, matching the layout before
     * groups and connections could be interleaved.
     */
    pub fn dashboard_ids(&self) -> Vec<String> {
        let known: Vec<&str> = self
            .connections
            .iter()
            .map(|entry| entry.id.as_str())
            .chain(self.groups.iter().map(|group| group.id.as_str()))
            .collect();
        let mut ids: Vec<String> = Vec::with_capacity(known.len());
        for id in self
            .dashboard_order
            .iter()
            .map(String::as_str)
            .chain(known.iter().copied())
        {
            if known.contains(&id) && !ids.iter().any(|item| item == id) {
                ids.push(id.to_string());
            }
        }
        ids
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PreferencesPatch {
    pub theme: Option<String>,
    pub editor_font_family: Option<String>,
    pub editor_font_size: Option<f64>,
    pub grid_font_family: Option<String>,
    pub grid_font_size: Option<f64>,
    pub list_font_family: Option<String>,
    pub list_font_size: Option<f64>,
    pub page_size: Option<u32>,
    pub query_row_limit: Option<u32>,
    pub sidebar_width: Option<u32>,
    pub max_auto_column_width: Option<u32>,
    pub auto_apply_filters: Option<bool>,
    pub multithreaded_import: Option<bool>,
    pub notifications: Option<String>,
    pub auto_check_updates: Option<bool>,
    pub machine_stats: Option<bool>,
    pub temperature_unit: Option<String>,
    pub toast_position: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_connections_as_camel_case_json() {
        let mut data = AppData::default();
        data.groups.push(ConnectionGroup {
            id: "g1".into(),
            name: "Work".into(),
            expanded: true,
            header_color: "#16323c".into(),
            connections: vec![ConnectionEntry {
                id: "c1".into(),
                name: "Local".into(),
                driver: Driver::Postgres,
                flavor: None,
                host: "127.0.0.1".into(),
                port: 5432,
                user: "postgres".into(),
                database: "app".into(),
                file_path: String::new(),
                ssl_mode: "prefer".into(),
                header_color: String::new(),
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
            }],
        });
        let json = serde_json::to_string(&data).unwrap();
        assert!(json.contains("\"driver\":\"postgres\""));
        assert!(json.contains("\"savePassword\":true"));
        assert!(!json.to_lowercase().contains("password\":\""));
        let parsed: AppData = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.groups[0].connections[0].port, 5432);
        assert!(parsed.find_connection("c1").is_some());
    }

    #[test]
    fn missing_fields_use_defaults() {
        let parsed: AppData = serde_json::from_str(r#"{"groups":[]}"#).unwrap();
        assert_eq!(parsed.page_size, 300);
        assert_eq!(parsed.query_row_limit, 10_000);
        assert_eq!(parsed.editor_font_family, "jetbrains");
        assert_eq!(parsed.editor_font_size, 14.0);
        assert_eq!(parsed.grid_font_size, 13.0);
        assert_eq!(parsed.list_font_family, "ui");
        assert_eq!(parsed.list_font_size, 12.5);
        assert_eq!(parsed.notifications, "background");
        assert!(parsed.auto_check_updates);
        assert_eq!(parsed.theme, "system");
        assert_eq!(sanitize_theme(" light "), "light");
        assert_eq!(sanitize_theme("sepia"), "system");

        let entry: ConnectionEntry =
            serde_json::from_str(r#"{"name":"old","driver":"mysql"}"#).unwrap();
        assert!(!entry.ssh.enabled);
        assert_eq!(entry.ssh.port, 22);
        assert_eq!(entry.ssh.auth, SshAuth::Password);
        assert!(!entry.ssh.also_password);
        assert!(!entry.cleartext_auth);
        assert_eq!(entry.password_source, PasswordSource::Password);
        assert!(entry.ssl_ca_path.is_empty());
        assert_eq!(entry.flavor, None);
        assert_eq!(entry.type_label(), "MySQL");
        assert!(!serde_json::to_string(&entry).unwrap().contains("flavor"));

        let maria: ConnectionEntry =
            serde_json::from_str(r#"{"name":"m","driver":"mysql","flavor":"mariadb"}"#).unwrap();
        assert_eq!(maria.mysql_flavor(), Some(MysqlFlavor::Mariadb));
        assert_eq!(maria.type_label(), "MariaDB");
        let store: ConnectionEntry =
            serde_json::from_str(r#"{"name":"s","driver":"mysql","flavor":"singlestore"}"#)
                .unwrap();
        assert_eq!(store.type_label(), "SingleStore");
        let stray: ConnectionEntry =
            serde_json::from_str(r#"{"name":"p","driver":"postgres","flavor":"mariadb"}"#).unwrap();
        assert_eq!(stray.mysql_flavor(), None);
        assert_eq!(stray.type_label(), "PostgreSQL");

        let iam: ConnectionEntry =
            serde_json::from_str(r#"{"name":"rds","driver":"mysql","passwordSource":"aws-iam"}"#)
                .unwrap();
        assert_eq!(iam.password_source, PasswordSource::AwsIam);

        let none: ConnectionEntry =
            serde_json::from_str(r#"{"name":"local","driver":"postgres","passwordSource":"none"}"#)
                .unwrap();
        assert_eq!(none.password_source, PasswordSource::None);
        assert_eq!(
            serde_json::to_value(none).unwrap()["passwordSource"],
            "none"
        );
    }

    #[test]
    fn sanitizes_font_family_aliases_and_rejects_paths() {
        assert_eq!(sanitize_font_family("JetBrains Mono"), "jetbrains");
        assert_eq!(sanitize_font_family("SF Mono"), "sf-mono");
        assert_eq!(sanitize_font_family("Fira Code"), "Fira Code");
        assert_eq!(sanitize_font_family(""), "jetbrains");
        assert_eq!(
            sanitize_font_family("/System/Library/Fonts/Menlo.ttc"),
            "jetbrains"
        );
    }

    #[test]
    fn sanitizes_colors() {
        assert_eq!(sanitize_color("#abc"), Some("#abc".into()));
        assert_eq!(sanitize_color(" #16323c "), Some("#16323c".into()));
        assert_eq!(sanitize_color("#zzzzzz"), None);
        assert_eq!(sanitize_color("red"), None);
    }

    #[test]
    fn sanitizes_notifications_mode() {
        assert_eq!(sanitize_notifications("always"), "always");
        assert_eq!(sanitize_notifications(" off "), "off");
        assert_eq!(sanitize_notifications("background"), "background");
        assert_eq!(sanitize_notifications("loud"), "background");
    }
}
