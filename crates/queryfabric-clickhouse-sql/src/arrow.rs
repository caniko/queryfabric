use std::borrow::Cow;
use std::sync::Arc;

use arrow::datatypes::{
    DataType as ArrowDataType, Field as ArrowField, Schema as ArrowSchema, TimeUnit,
};
use queryfabric_catalog::{SqlArtifact, unsupported};
use queryfabric_ir::{DataType, Result, ResultField, ResultSchema};

/// Escape a value for interpolation inside a ClickHouse single-quoted string
/// literal (`\` -> `\\`, `'` -> `\'`).
///
/// Returns [`Cow::Borrowed`] when no escaping is needed.
pub fn escape_clickhouse_string(value: &str) -> Cow<'_, str> {
    if value.contains('\\') || value.contains('\'') {
        Cow::Owned(value.replace('\\', "\\\\").replace('\'', "\\'"))
    } else {
        Cow::Borrowed(value)
    }
}

/// Validate that `name` is a safe unquoted ClickHouse ASCII identifier
/// (`[a-zA-Z_][a-zA-Z0-9_]*`).
pub fn is_valid_clickhouse_identifier(name: &str) -> bool {
    let mut bytes = name.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Quote an arbitrary identifier for ClickHouse SQL (`"..."`), escaping
/// backslashes (`\` -> `\\`) and double quotes (`"` -> `""`).
pub fn quote_clickhouse_identifier(identifier: &str) -> String {
    format!(
        "\"{}\"",
        identifier.replace('\\', "\\\\").replace('"', "\"\"")
    )
}

/// Build a ClickHouse SQL statement from an artifact, wrapping it for Arrow
/// output safety so JSON and UUID columns are cast to strings.
pub fn clickhouse_arrow_safe_artifact_sql(artifact: &SqlArtifact) -> String {
    clickhouse_arrow_safe_sql(&artifact.text, &artifact.result_schema)
}

/// Rewrite a ClickHouse query so JSON and UUID output columns are cast to
/// strings via `toJSONString` and `toString`, using ClickHouse-safe quoting
/// (`\` -> `\\`, `"` -> `""`) on every wrapped column identifier.
///
/// ClickHouse's native Arrow output cannot round-trip UUID or JSON types
/// through the binary protocol. Wrapping the query in a subquery with
/// explicit casts avoids the issue.
pub fn clickhouse_arrow_safe_sql(sql: &str, result_schema: &ResultSchema) -> String {
    if !result_schema
        .fields()
        .iter()
        .any(result_field_needs_arrow_cast)
    {
        return sql.to_owned();
    }

    let projections = result_schema
        .fields()
        .iter()
        .map(arrow_safe_projection_expr)
        .collect::<Vec<_>>()
        .join(", ");

    format!(
        "SELECT {projections} FROM ({sql}) AS {}",
        quote_clickhouse_identifier("_syndb_arrow_safe"),
    )
}

/// Convert a QueryFabric [`ResultSchema`] into the Arrow [`ArrowSchema`]
/// emitted by ClickHouse Arrow-safe queries (`Uuid` and `Json` mapped to
/// `Utf8`).
pub fn clickhouse_result_schema_to_arrow(result_schema: &ResultSchema) -> Result<ArrowSchema> {
    let fields = result_schema
        .fields()
        .iter()
        .map(result_field_to_arrow_field)
        .collect::<Result<Vec<_>>>()?;
    Ok(ArrowSchema::new(fields))
}

/// Convert a single QueryFabric [`DataType`] into the Arrow [`ArrowDataType`]
/// emitted by ClickHouse Arrow-safe queries (`Uuid` and `Json` mapped to
/// `Utf8`).
pub fn clickhouse_data_type_to_arrow(data_type: &DataType) -> Result<ArrowDataType> {
    Ok(match data_type {
        DataType::Boolean => ArrowDataType::Boolean,
        DataType::Int32 => ArrowDataType::Int32,
        DataType::Int64 => ArrowDataType::Int64,
        DataType::Float64 => ArrowDataType::Float64,
        DataType::Utf8 | DataType::Uuid | DataType::Json => ArrowDataType::Utf8,
        DataType::Date => ArrowDataType::Date32,
        DataType::Decimal { precision, scale } => ArrowDataType::Decimal128(*precision, *scale),
        DataType::Timestamp { timezone } => {
            ArrowDataType::Timestamp(TimeUnit::Microsecond, timezone.clone().map(Into::into))
        }
        DataType::List(inner) => ArrowDataType::List(Arc::new(ArrowField::new(
            "item",
            clickhouse_data_type_to_arrow(inner)?,
            true,
        ))),
        DataType::Struct(fields) => ArrowDataType::Struct(
            fields
                .iter()
                .map(result_field_to_arrow_field)
                .collect::<Result<Vec<_>>>()?
                .into(),
        ),
        DataType::Unknown => {
            return Err(unsupported(
                "arrow-schema",
                "cannot encode a ClickHouse Arrow result with unknown column types",
            ));
        }
        _ => {
            return Err(unsupported(
                "arrow-schema",
                "cannot encode a ClickHouse Arrow result with this column type",
            ));
        }
    })
}

fn result_field_to_arrow_field(field: &ResultField) -> Result<ArrowField> {
    Ok(ArrowField::new(
        &field.name,
        clickhouse_data_type_to_arrow(&field.data_type)?,
        field.nullable,
    ))
}

fn result_field_needs_arrow_cast(field: &ResultField) -> bool {
    matches!(field.data_type, DataType::Uuid | DataType::Json)
}

fn arrow_safe_projection_expr(field: &ResultField) -> String {
    let ident = quote_clickhouse_identifier(&field.name);
    let alias = ident.clone();
    match field.data_type {
        DataType::Uuid => format!("toString({ident}) AS {alias}"),
        DataType::Json => format!("toJSONString({ident}) AS {alias}"),
        _ => format!("{ident} AS {alias}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_wrap_when_no_uuid_or_json_columns() {
        let schema = ResultSchema::new(vec![ResultField::new("x", DataType::Int64, false)]);
        let sql = clickhouse_arrow_safe_sql("SELECT x FROM t", &schema);
        assert_eq!(sql, "SELECT x FROM t");
    }

    #[test]
    fn wraps_uuid_and_json_outputs() {
        let schema = ResultSchema::new(vec![
            ResultField::new("id", DataType::Uuid, false),
            ResultField::new("attrs", DataType::Json, false),
            ResultField::new("name", DataType::Utf8, false),
        ]);
        let sql = clickhouse_arrow_safe_sql("SELECT id, attrs, name FROM t", &schema);
        assert_eq!(
            sql,
            r#"SELECT toString("id") AS "id", toJSONString("attrs") AS "attrs", "name" AS "name" FROM (SELECT id, attrs, name FROM t) AS "_syndb_arrow_safe""#,
            "name is Utf8, not String"
        );
    }

    #[test]
    fn clickhouse_arrow_safe_sql_escapes_backslashes_and_quotes_in_identifiers() {
        let schema = ResultSchema::new(vec![
            ResultField::new("meta\\\"", DataType::Json, false),
            ResultField::new("id\\", DataType::Uuid, false),
        ]);
        let wrapped = clickhouse_arrow_safe_sql("SELECT 1", &schema);
        assert!(
            wrapped.contains("toJSONString(\"meta\\\\\"\"\") AS \"meta\\\\\"\"\""),
            "got: {wrapped}"
        );
        assert!(
            wrapped.contains("toString(\"id\\\\\") AS \"id\\\\\""),
            "got: {wrapped}"
        );
    }

    #[test]
    fn escape_and_identifier_helpers_match_clickhouse_lexer() {
        assert!(matches!(escape_clickhouse_string("plain_text"), Cow::Borrowed("plain_text")));
        assert_eq!(escape_clickhouse_string("a\\'b\\"), "a\\\\\\'b\\\\");
        assert_eq!(quote_clickhouse_identifier("col\\\"x\\"), "\"col\\\\\"\"x\\\\\"");
        assert!(is_valid_clickhouse_identifier("neurons_v6"));
        assert!(is_valid_clickhouse_identifier("_internal"));
        assert!(!is_valid_clickhouse_identifier(""));
        assert!(!is_valid_clickhouse_identifier("1leading"));
        assert!(!is_valid_clickhouse_identifier("bad;drop"));
        assert!(!is_valid_clickhouse_identifier("db.table"));
    }

    #[test]
    fn result_schema_to_arrow_maps_all_supported_types_and_rejects_unknown() {
        let schema = ResultSchema::new(vec![
            ResultField::new("flag", DataType::Boolean, false),
            ResultField::new("id", DataType::Uuid, false),
            ResultField::new("attrs", DataType::Json, true),
            ResultField::new("ts", DataType::Timestamp { timezone: Some("UTC".into()) }, true),
            ResultField::new("tags", DataType::List(Box::new(DataType::Utf8)), true),
            ResultField::new(
                "nested",
                DataType::Struct(vec![ResultField::new("k", DataType::Int64, false)]),
                false,
            ),
        ]);
        let arrow_schema = clickhouse_result_schema_to_arrow(&schema).expect("arrow schema");
        assert_eq!(arrow_schema.fields().len(), 6);
        assert_eq!(arrow_schema.field(0).data_type(), &ArrowDataType::Boolean);
        assert_eq!(arrow_schema.field(1).data_type(), &ArrowDataType::Utf8);
        assert_eq!(arrow_schema.field(2).data_type(), &ArrowDataType::Utf8);
        assert_eq!(
            arrow_schema.field(3).data_type(),
            &ArrowDataType::Timestamp(TimeUnit::Microsecond, Some("UTC".into()))
        );
        assert_eq!(
            arrow_schema.field(4).data_type(),
            &ArrowDataType::List(Arc::new(ArrowField::new("item", ArrowDataType::Utf8, true)))
        );
        assert!(matches!(arrow_schema.field(5).data_type(), ArrowDataType::Struct(_)));

        let unknown = ResultSchema::new(vec![ResultField::new("x", DataType::Unknown, true)]);
        assert!(clickhouse_result_schema_to_arrow(&unknown).is_err());
    }
}
