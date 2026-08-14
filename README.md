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

```
┌──────────────────────────────────────────────┐
│                 FromRow                      │
├──────────────────────────────────────────────┤
│ 普通字段                                      │
│     pub id: i64                              │
│         ↓                                    │
│     row.get::<i64>()                         │
│                                              │
│ rename                                       │
│     #[from_row(rename = "todo_title")]       │
│         ↓                                    │
│     改 column name                           │
│                                              │
│ with + type                                  │
│     #[from_row(                              │
│         with = "enum_from_int",              │
│         type = "i64"                         │
│     )]                                       │
│         ↓                                    │
│     enum_from_int(row.get::<i64>()?)?        │
│                                              │
│ skip                                         │
│     Default::default()                       │
│                                              │
│ default                                      │
│     列不存在 → Default::default()             │
└──────────────────────────────────────────────┘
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

## 常见 `type`

可以是 Turso `Row::get<T>()` 支持的类型，例如：

```
type = "i64"
type = "i32"
type = "f64"
type = "String"
type = "bool"
type = "Vec<u8>"
```

也可以是：

```
type = "Option<i64>"
type = "Option<String>"
```

甚至以后可以是：

```
type = "chrono::NaiveDateTime"
```

**前提是这个类型本身实现了 Turso 的 `FromValue`。**

Turso 这里的约束就是 `Row::get<T>()` 要求 `T: FromValue`；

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
