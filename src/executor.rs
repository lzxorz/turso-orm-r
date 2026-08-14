use turso::{params::IntoParams, Error};
// use turso::transaction::Transaction;

use crate::row::FromRow;

#[allow(async_fn_in_trait)]
pub trait SqlExecutor {
    async fn execute(&self, sql: &str, params: impl IntoParams,) -> Result<u64, Error>;

    async fn select_one<T>(&self, sql: &str, params: impl IntoParams,) -> Result<Option<T>, Error> where T: FromRow;

    async fn select_list<T>(&self, sql: &str, params: impl IntoParams,) -> Result<Vec<T>, Error> where T: FromRow;

    async fn insert(&self, sql: &str, params: impl IntoParams,) -> Result<u64, Error> {
        self.execute(sql, params).await
    }

    async fn update(&self, sql: &str, params: impl IntoParams,) -> Result<u64, Error> {
        self.execute(sql, params).await
    }

    async fn delete(&self, sql: &str, params: impl IntoParams,) -> Result<u64, Error> {
        self.execute(sql, params).await
    }
}