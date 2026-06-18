use serde::Serialize;
use sqlx::{mysql::{MySqlPoolOptions, MySqlRow}, MySqlPool, Row, Column, TypeInfo};
use std::time::Duration;

#[derive(Clone)]
pub struct Db {
    pub pool: MySqlPool,
    pub default_limit: u64,
    pub max_limit: u64,
}

#[derive(Debug, Serialize)]
pub struct DatabaseInfo { pub name: String }

#[derive(Debug, Serialize)]
pub struct TableInfo {
    pub name: String,
    pub engine: Option<String>,
    pub rows: Option<u64>,
    pub collation: Option<String>,
    pub data_mb: Option<f64>,
    pub index_mb: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct ColumnInfo {
    pub name: String,
    pub column_type: String,
    pub nullable: String,
    pub key: String,
    pub default_value: Option<String>,
    pub extra: String,
}

#[derive(Debug, Serialize)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub affected_rows: u64,
}

impl Db {
    pub async fn connect(database_url: &str, min_connections: u32, max_connections: u32, default_limit: u64, max_limit: u64) -> anyhow::Result<Self> {
        let pool = MySqlPoolOptions::new()
            .min_connections(min_connections)
            .max_connections(max_connections)
            .acquire_timeout(Duration::from_secs(5))
            .idle_timeout(Duration::from_secs(300))
            .max_lifetime(Duration::from_secs(1800))
            .connect(database_url)
            .await?;
        Ok(Self { pool, default_limit, max_limit })
    }

    pub async fn databases(&self) -> anyhow::Result<Vec<DatabaseInfo>> {
        let rows = sqlx::query("SHOW DATABASES").fetch_all(&self.pool).await?;
        Ok(rows.into_iter().map(|row| DatabaseInfo { name: row.get::<String, _>(0) }).collect())
    }

    pub async fn tables(&self, database: &str) -> anyhow::Result<Vec<TableInfo>> {
        let sql = r#"
            SELECT TABLE_NAME, ENGINE, TABLE_ROWS, TABLE_COLLATION,
                   ROUND(DATA_LENGTH / 1024 / 1024, 2) AS DATA_MB,
                   ROUND(INDEX_LENGTH / 1024 / 1024, 2) AS INDEX_MB
            FROM information_schema.TABLES
            WHERE TABLE_SCHEMA = ?
            ORDER BY TABLE_NAME
        "#;
        let rows = sqlx::query(sql).bind(database).fetch_all(&self.pool).await?;
        Ok(rows.into_iter().map(|row| TableInfo {
            name: row.get("TABLE_NAME"),
            engine: row.try_get("ENGINE").ok(),
            rows: row.try_get::<Option<u64>, _>("TABLE_ROWS").ok().flatten(),
            collation: row.try_get("TABLE_COLLATION").ok(),
            data_mb: row.try_get::<Option<f64>, _>("DATA_MB").ok().flatten(),
            index_mb: row.try_get::<Option<f64>, _>("INDEX_MB").ok().flatten(),
        }).collect())
    }

    pub async fn columns(&self, database: &str, table: &str) -> anyhow::Result<Vec<ColumnInfo>> {
        let sql = r#"
            SELECT COLUMN_NAME, COLUMN_TYPE, IS_NULLABLE, COLUMN_KEY, COLUMN_DEFAULT, EXTRA
            FROM information_schema.COLUMNS
            WHERE TABLE_SCHEMA = ? AND TABLE_NAME = ?
            ORDER BY ORDINAL_POSITION
        "#;
        let rows = sqlx::query(sql).bind(database).bind(table).fetch_all(&self.pool).await?;
        Ok(rows.into_iter().map(|row| ColumnInfo {
            name: row.get("COLUMN_NAME"),
            column_type: row.get("COLUMN_TYPE"),
            nullable: row.get("IS_NULLABLE"),
            key: row.get("COLUMN_KEY"),
            default_value: row.try_get("COLUMN_DEFAULT").ok(),
            extra: row.get("EXTRA"),
        }).collect())
    }

    pub async fn browse_table(&self, database: &str, table: &str, page: u64, requested_limit: Option<u64>) -> anyhow::Result<QueryResult> {
        let limit = requested_limit.unwrap_or(self.default_limit).clamp(1, self.max_limit);
        let offset = page.saturating_sub(1) * limit;
        let sql = format!("SELECT * FROM `{}`.`{}` LIMIT {} OFFSET {}", escape_identifier(database), escape_identifier(table), limit, offset);
        self.run_select_unchecked(&sql).await
    }

    pub async fn wordpress_posts(&self, database: &str, post_type: &str, limit: u64) -> anyhow::Result<QueryResult> {
        let limit = limit.clamp(1, self.max_limit);
        let sql = format!(
            "SELECT ID, post_title, post_status, post_type, post_modified FROM `{}`.`wp_posts` WHERE post_type = ? ORDER BY post_modified DESC LIMIT {}",
            escape_identifier(database), limit
        );
        let rows = sqlx::query(&sql).bind(post_type).fetch_all(&self.pool).await?;
        Ok(rows_to_result(rows))
    }

    pub async fn run_sql(&self, sql: &str, readonly: bool) -> anyhow::Result<QueryResult> {
        let trimmed = sql.trim();
        if readonly && !is_read_only_query(trimmed) {
            anyhow::bail!("Read-only mode is enabled. Only SELECT, SHOW, DESCRIBE, DESC, and EXPLAIN are allowed.");
        }
        if trimmed.ends_with(';') && trimmed[..trimmed.len() - 1].contains(';') {
            anyhow::bail!("Multiple statements are disabled for safety.");
        }
        self.run_select_unchecked(trimmed).await
    }

    async fn run_select_unchecked(&self, sql: &str) -> anyhow::Result<QueryResult> {
        let rows = sqlx::query(sql).fetch_all(&self.pool).await?;
        Ok(rows_to_result(rows))
    }
}

fn rows_to_result(rows: Vec<MySqlRow>) -> QueryResult {
    let columns = rows.first().map(|row| row.columns().iter().map(|c| c.name().to_string()).collect()).unwrap_or_default();
    let data = rows.into_iter().map(|row| {
        row.columns().iter().enumerate().map(|(idx, col)| cell_to_string(&row, idx, col.type_info().name())).collect()
    }).collect();
    QueryResult { columns, rows: data, affected_rows: 0 }
}

fn cell_to_string(row: &MySqlRow, idx: usize, type_name: &str) -> String {
    if let Ok(v) = row.try_get::<Option<String>, _>(idx) { return v.unwrap_or_else(|| "NULL".to_string()); }
    if let Ok(v) = row.try_get::<Option<i64>, _>(idx) { return v.map(|x| x.to_string()).unwrap_or_else(|| "NULL".to_string()); }
    if let Ok(v) = row.try_get::<Option<u64>, _>(idx) { return v.map(|x| x.to_string()).unwrap_or_else(|| "NULL".to_string()); }
    if let Ok(v) = row.try_get::<Option<f64>, _>(idx) { return v.map(|x| x.to_string()).unwrap_or_else(|| "NULL".to_string()); }
    format!("<{type_name}>")
}

fn is_read_only_query(sql: &str) -> bool {
    let lowered = sql.trim_start().to_ascii_lowercase();
    ["select", "show", "describe", "desc", "explain"].iter().any(|kw| lowered.starts_with(kw))
}

fn escape_identifier(value: &str) -> String { value.replace('`', "``") }
