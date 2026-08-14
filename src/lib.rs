mod executor;
mod row;
mod db;
mod transaction;

pub use derive::FromRow;
pub use executor::SqlExecutor;
pub use row::{ColumnMap, FromRow};
pub use db::TursoDb;
pub use transaction::TursoTransaction;

//////////////////////////////////////////////
// TursoDb
//    │
//    ├── transaction()
//    │       │
//    │       ▼
//    │   Transaction
//    │       │
//    │       └── SqlExecutor
//    │              ├── execute
//    │              ├── query_one
//    │              ├── query_list
//    │              ├── insert
//    │              ├── update
//    │              └── delete
//    │
//    └── SqlExecutor
//           ├── execute
//           ├── query_one
//           ├── query_list
//           ├── insert
//           ├── update
//           └── delete
//////////////////////////////////////////////

