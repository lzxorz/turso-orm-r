# turso-orm

Small Rust DAO layer for Turso with compile-time `#[derive(FromRow)]`.

```rust
use turso_orm::{FromRow, TursoDb};

#[derive(Debug, FromRow)]
struct Todo {
    id: i64,
    #[from_row(rename = "todo_title")]
    title: String,
    description: Option<String>,
    #[from_row(with = "bool_from_int", type = "i64")]
    completed: bool,
    #[from_row(skip)]
    selected: bool,
    #[from_row(default)]
    missing_value: Option<String>,
}

let todo = db.query_one::<Todo>(sql, params).await?;
let todos = db.query_list::<Todo>(sql, params).await?;
```

`ColumnMap` is created once per query result and maps result-column names to indexes. `rename` changes the column name used for lookup. `with + type` generates code such as `bool_from_int(row.get::<i64>(index)?)?`. `skip` uses `Default::default()`. `default` uses `Default::default()` only when the column is absent.


`skip` does not read a database column and initializes the field with `Default::default()`:

```rust
#[from_row(skip)]
selected: bool,
```

`default` uses `Default::default()` when the requested result-set column is missing:

```rust
#[from_row(default)]
missing_value: Option<String>,
```

## Custom conversion with `with` + `type`

The `type` value is parsed as a Rust type, so it can be a primitive, generic type, or another valid Rust type.

```rust
fn bool_from_int(value: i64) -> Result<bool, turso::Error> {
    Ok(value != 0)
}

#[derive(Debug, FromRow)]
struct Todo {
    id: i64,

    #[from_row(with = "bool_from_int", type = "i64")]
    completed: bool,
}
```

The derive macro generates the equivalent of:

```rust
completed: bool_from_int(row.get::<i64>(index)?)?,
```

The converter function should normally have the shape:

```text
fn converter(value: InputType) -> Result<FieldType, turso::Error>
```

This makes the pattern suitable for helpers such as:

```text
enum_from_int
enum_from_string
date_from_int
date_from_string
```

For example:

```rust
#[from_row(with = "enum_from_int", type = "i64")]
status: Status,

#[from_row(with = "date_from_int", type = "i64")]
created_at: MyDate,
```

The macro does not impose a naming convention on converter functions; `with` is simply parsed as a Rust function/path.

## Query

```rust
let todo = db
    .query_one::<Todo>(sql, params)
    .await?;

let todos = db
    .query_list::<Todo>(sql, params)
    .await?;
```

`query_one` returns `Option<T>` and `query_list` returns `Vec<T>`.
