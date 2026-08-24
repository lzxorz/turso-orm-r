use turso::{Builder, Connection, Database, Rows, params::IntoParams, transaction::Transaction, Error};

use crate::row::{FromRow, query_one_row, query_list_rows};
use crate::executor::SqlExecutor;

pub struct TursoDb {
    db: Database,
    conn: Connection,
}

impl TursoDb {
    /// 对字符串进行 SQL 转义
    pub fn quote_identifier(&self, s: &str) -> String {
        format!("\"{}\"", s.replace('"', "\"\""))
    }

    // =========================================================
    // Database
    // =========================================================
    /// 打开本地数据库
    pub async fn open(path: impl AsRef<std::path::Path>) -> Result<Self, Error> {
        let path = path.as_ref().to_string_lossy();
        let db = Builder::new_local(path.as_ref()).build().await?;
        let conn = db.connect()?;
        Ok(Self { db, conn })
    }

    /// 创建内存数据库
    pub async fn memory() -> Result<Self, Error> {
        let db = Builder::new_local(":memory:").build().await?;
        let conn = db.connect()?;
        Ok(Self { db, conn })
    }

    /// 获取数据库
    pub fn database(&self) -> &Database { &self.db }
    /// 获取连接
    pub fn connection(&self) -> &Connection { &self.conn }

    // =========================================================
    // DDL
    // =========================================================

    /// 创建表,示例: 
    /// db.create_table(
    ///     r#"
    ///     CREATE TABLE IF NOT EXISTS todo (
    ///         id INTEGER PRIMARY KEY AUTOINCREMENT, 
    ///         title TEXT NOT NULL, 
    ///         content TEXT, 
    ///         completed BOOLEAN DEFAULT 0,
    ///         created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    ///         updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
    ///     )
    ///     "#
    /// ).await?;
    pub async fn create_table(&self, sql: &str) -> Result<(), Error> {
        self.conn.execute(sql, ()).await?;
        Ok(())
    }

    /// 删除表,示例: 
    /// db.drop_table("todo").await?;
    pub async fn drop_table(&self, table: &str) -> Result<(), Error> {
        let sql = format!( "DROP TABLE IF EXISTS {}", self.quote_identifier(table));

        self.conn.execute(&sql, ()).await?;
        Ok(())
    }

    /// 判断是否存在行
    /// SQL 语句格式: 
    ///     SELECT 1 FROM ... WHERE ... LIMIT 1
    /// 示例: 
    ///     let exists = db.exists("SELECT 1 FROM sqlite_schema WHERE tbl_name=? AND type='table' LIMIT 1", (name,)).await?;
    ///     println!("{exists}");
    pub async fn exists(&self, sql: &str, params: impl IntoParams) -> Result<bool> {
        // 提取 SELECT 至 FROM 之间的内容
        let select = sql.split_once("SELECT ").unwrap().1.split_once(" FROM ").unwrap().0;

        let mut rows = self.conn.query(sql, params).await?;
        Ok(rows.next().await.is_some())
    }

    /// 获取count数值
    /// SQL 语句格式: 
    ///     SELECT COUNT(*) FROM ... WHERE ...
    /// 示例: 
    ///     println!("count: {}", db.count("SELECT COUNT(*) FROM todo WHERE completed=0", ()).await?);
    pub async fn count(&self, sql: &str, params: impl IntoParams) -> Result<i64> {
        let row = self.conn.query_one(sql, params).await?;
        Ok(row.get::<i64>(0)?)
    }

    /// 执行批量 DDL 语句：通常初始化脚本使用
    /// 示例: db.execute_batch(
    ///     r#"
    ///     CREATE TABLE IF NOT EXISTS todo (
    ///         id INTEGER PRIMARY KEY AUTOINCREMENT,
    ///         title TEXT NOT NULL
    ///     );

    ///     CREATE INDEX IF NOT EXISTS idx_todo_created_at
    ///     ON todo(created_at);
    ///     "#
    /// ).await?;
    pub async fn execute_batch(&self, sql: &str) -> Result<(), Error> {
        self.conn.execute_batch(sql).await?;
        Ok(())
    }

    /// 底层 Query raw Rows API 查询数据示例: let mut rows = db.query("SELECT id, name FROM todo WHERE id = ?", (1_i64,),).await?;
    // while let Some(row) = rows.next().await? {
    //     let id: i64 = row.get(0)?;
    //     let name: String = row.get(1)?;
    //     println!("{id}: {name}");
    // }
    pub async fn query(&self, sql: &str, params: impl IntoParams) -> Result<Rows, Error> {
        self.conn.query(sql, params).await
    }

    /// Query → Struct 根据ID查询数据示例: let todo = db.select_one_by_id::<Todo>("SELECT * FROM todo WHERE id = ?", 1_i64).await?;
    /// match todo {
    ///     Some(todo) => println!("{todo:?}"),
    ///     None => println!("没有找到"),
    /// }
    pub async fn select_one_by_id<T>(&self, sql: &str, id: i64) -> Result<Option<T>, Error>
    where T: FromRow {
        let mut rows = self.conn.query(sql, &[id]).await?;
        query_one_row(&mut rows).await
    }

    /// 开启事务, 示例:
    // let tx = db.transaction().await?;
    // tx.execute("INSERT INTO plan (name) VALUES (?)", ("学习计划",),).await?;
    // tx.execute("INSERT INTO todo (title) VALUES (?)", ("学习 Dioxus",),).await?;
    // tx.commit().await?;
    pub async fn transaction(&self) -> Result<Transaction<'_>, Error> {
        self.conn.unchecked_transaction().await
    }
}

impl SqlExecutor for TursoDb {
    /// 执行任意 INSERT / UPDATE / DELETE / DDL 语句,返回影响的行数
    /// IntoParams示例: () ("Alice",) (1_i64, "Alice")
    async fn execute(&self, sql: &str, params: impl IntoParams) -> Result<u64, Error> {
        self.conn.execute(sql, params).await
    }

    /// Query → Struct 查询单条数据示例: let todo = db.select_one::<Todo>("SELECT id, title, completed FROM todo WHERE id = ?", (1_i64,),).await?;
    async fn select_one<T>(&self, sql: &str, params: impl IntoParams) -> Result<Option<T>, Error>
    where T: FromRow {
        let mut rows = self.conn.query(sql, params).await?;
        query_one_row(&mut rows).await
    }

    /// 查询所有数据示例: let todos = db.select_list::<Todo>("SELECT * FROM todo ORDER BY created_at DESC", (),).await?;
    /// while let Some(todo) = todos.next().await? {
    ///     println!("{:?}", todo);
    /// }
    async fn select_list<T>(&self, sql: &str, params: impl IntoParams) -> Result<Vec<T>, Error>
    where T: FromRow {
        let mut rows = self.conn.query(sql, params).await?;
        query_list_rows(&mut rows).await
    }

    // /// 插入数据示例: let affected = db.insert("INSERT INTO todo (title, completed) VALUES (?, ?)", ("学习 Dioxus", false),).await?;
    // async fn insert(&self, sql: &str, params: impl IntoParams) -> Result<u64, Error> { self.execute(sql, params).await }

    // /// 更新数据示例: let affected = db.update("UPDATE todo SET completed = ? WHERE id = ?", (true, 1_i64),).await?;
    // async fn update(&self, sql: &str, params: impl IntoParams) -> Result<u64, Error> { self.execute(sql, params).await }

    // /// 删除数据示例: let affected = db.delete("DELETE FROM todo WHERE id = ?", (1_i64,),).await?;
    // async fn delete(&self, sql: &str, params: impl IntoParams) -> Result<u64, Error> { self.execute(sql, params).await }

}
