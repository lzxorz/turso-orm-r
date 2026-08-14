use std::collections::HashMap;
use turso::{Row, Rows, Error};


#[derive(Debug, Clone)]
pub struct ColumnMap {
    indexes: HashMap<String, usize>,
}

impl ColumnMap {
    pub fn new(columns: &[String]) -> Self {
        let mut indexes = HashMap::with_capacity(columns.len() * 2);
        for (index, name) in columns.iter().enumerate() {
            indexes.insert(name.to_ascii_lowercase(), index);
        }
        Self { indexes }
    }

    pub fn index(&self, name: &str) -> Option<usize> {
        self.indexes.get(&name.to_ascii_lowercase()).copied()
    }
}

pub trait FromRow: Sized {
    fn from_row(row: &Row, columns: &ColumnMap) -> Result<Self, Error>;
}


/// 从查询结果中读取第一行，并转换成 Rust struct。
pub async fn query_one_row<T>(rows: &mut Rows) -> Result<Option<T>, Error> where T: FromRow {
    let columns = ColumnMap::new(&rows.column_names());

    match rows.next().await? {
        Some(row) => Ok(Some(T::from_row(&row, &columns)?)),
        None => Ok(None),
    }
}

/// 从查询结果中读取所有行，并转换成 Rust struct。
pub async fn query_list_rows<T>(rows: &mut Rows) -> Result<Vec<T>, Error> where T: FromRow {
    let columns = ColumnMap::new(&rows.column_names());

    let mut result = Vec::new();

    while let Some(row) = rows.next().await? {
        result.push(T::from_row(&row, &columns)?);
    }

    Ok(result)
}
