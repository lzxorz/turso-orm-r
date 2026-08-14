use turso::{params::IntoParams, transaction::Transaction, Error};

use crate::executor::SqlExecutor;
use crate::row::{FromRow, query_one_row, query_list_rows};


/// 对 Turso Transaction 的 DAO 扩展。
///
/// `Transaction` 本身负责：
/// - begin
/// - commit
/// - rollback
///
/// `SqlExecutor` 负责：
/// - query_one
/// - query_list
/// - execute
/// - insert
/// - update
/// - delete
pub struct TursoTransaction<'a>(pub &'a Transaction<'a>);

impl<'a> TursoTransaction<'a> {
    pub fn new(tx: &'a Transaction<'a>) -> Self {
        Self(tx)
    }
}

impl<'a> SqlExecutor for TursoTransaction<'a> {
    async fn execute(&self, sql: &str, params: impl IntoParams) -> Result<u64, Error> {
        self.0.execute(sql, params).await
    }

    async fn select_one<T>(&self, sql: &str, params: impl IntoParams) -> Result<Option<T>, Error> where T: FromRow {
        let mut rows = self.0.query(sql, params).await?;
        query_one_row(&mut rows).await
    }

    async fn select_list<T>(&self, sql: &str, params: impl IntoParams) -> Result<Vec<T>, Error> where T: FromRow {
        let mut rows = self.0.query(sql, params).await?;
        query_list_rows(&mut rows).await
    }
}

// let tx = db.transaction().await?;
// tx.insert("INSERT INTO todo (title) VALUES (?)", ("hello",),).await?;
// tx.update("UPDATE todo SET completed = ? WHERE id = ?", (1_i64, 1_i64),).await?;
// let todo = tx.select_one::<Todo>("SELECT id, todo_title, completed FROM todo WHERE id = ?", (1_i64,),).await?;
// let todos = tx.select_list::<Todo>("SELECT * FROM todo", (),).await?;
// tx.delete("DELETE FROM todo WHERE id = ?", (2_i64,),).await?;
// tx.commit().await?;