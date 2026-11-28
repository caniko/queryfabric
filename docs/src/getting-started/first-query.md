# Tutorial: Your First Query

The QueryFabric pipeline has four stages: parse, bind, analyze, emit.

## Setup

Create a new Rust project:

```bash
cargo new queryfabric-demo && cd queryfabric-demo
cargo add queryfabric
```

## Step 1: Parse

```rust,ignore
use queryfabric::{
    GenericSqlDialect, QueryCompiler, QueryParameters, MemoryCatalog, RelationSchema,
    ColumnSchema, RelationKind, DataType, bind_and_validate_query, ClickHouseAdapter,
};

let compiler = QueryCompiler::default();
let sql = "SELECT record_id, score FROM records WHERE score > $1 LIMIT 5";

let parsed = compiler.parse(&GenericSqlDialect, sql)?;
```

`ParsedQuery` holds the syntax tree and source spans. Parsing leaves names
unresolved: it doesn't check whether `records` or `score` exist.

## Step 2: Bind

Describe your schema in a catalog:

```rust,ignore
let mut catalog = MemoryCatalog::default();
catalog.register_relation(RelationSchema {
    namespace: None,
    name: "records".into(),
    aliases: vec!["r".into()],
    kind: RelationKind::Table,
    columns: vec![
        ColumnSchema {
            name: "record_id".into(),
            data_type: DataType::Uuid,
            nullable: false,
            metadata: Default::default(),
        },
        ColumnSchema {
            name: "score".into(),
            data_type: DataType::Float64,
            nullable: true,
            metadata: Default::default(),
        },
    ],
    metadata: Default::default(),
});
```

Bind the query with the catalog and parameter values:

```rust,ignore
let mut params = QueryParameters::default();
params.insert_positional(1, queryfabric::ParameterValue::Float64("100.0".into()));
let bound = bind_and_validate_query(&parsed, &catalog, &params)?;
```

Binding fails with a structured diagnostic if a referenced table or column
is missing from the catalog.

## Step 3: Analyze

```rust,ignore
let analysis = compiler.analyze(&bound, &ClickHouseAdapter, &catalog);
println!("Supported: {}", analysis.supported);
for diagnostic in &analysis.diagnostics {
    println!("  [{}] {}", diagnostic.severity, diagnostic.message);
}
```

Analysis checks ClickHouse support for every feature the query uses, reports
advisories such as materialized view wrapping, and describes the result schema.

## Step 4: Emit

```rust,ignore
let artifact = compiler.emit(&bound, &ClickHouseAdapter, &catalog)?;
let sql = artifact.as_sql().expect("SQL artifact");

println!("Emitted SQL:\n{}", sql.text);
println!("Result schema:");
for field in sql.result_schema.fields() {
    println!("  {}: {:?}", field.name, field.data_type);
}
```

SQL emission is backend-specific. Pass `&PostgresAdapter` to emit the same
`BoundQuery` for PostgreSQL.

## Full example

```rust,ignore
fn main() -> Result<(), queryfabric::QueryFabricError> {
    let compiler = QueryCompiler::default();
    let parsed = compiler.parse(&GenericSqlDialect,
        "SELECT record_id, score FROM records WHERE score > $1 LIMIT 5")?;

    let mut catalog = MemoryCatalog::default();
    catalog.register_relation(RelationSchema {
        namespace: None, name: "records".into(), aliases: vec![],
        kind: RelationKind::Table,
        columns: vec![
            ColumnSchema { name: "record_id".into(), data_type: DataType::Uuid, nullable: false, metadata: Default::default() },
            ColumnSchema { name: "score".into(), data_type: DataType::Float64, nullable: true, metadata: Default::default() },
        ],
        metadata: Default::default(),
    });

    let mut params = QueryParameters::default();
    params.insert_positional(1, queryfabric::ParameterValue::Float64("100.0".into()));
    let bound = bind_and_validate_query(&parsed, &catalog, &params)?;

    let analysis = compiler.analyze(&bound, &ClickHouseAdapter, &catalog);
    println!("supported: {}", analysis.supported);

    let artifact = compiler.emit(&bound, &ClickHouseAdapter, &catalog)?;
    println!("{}", artifact.as_sql().unwrap().text);
    Ok(())
}
```

## What's next

- Run the [multi-backend example] to emit one query for two backends.
- Embed QueryFabric in your application with the [host integration guide].
- Run the pipeline in Python with the [Python bindings tutorial].

[multi-backend example]: ../backends/clickhouse-and-postgres.md
[host integration guide]: ../integration/host-integration.md
[Python bindings tutorial]: ./python-tutorial.md
