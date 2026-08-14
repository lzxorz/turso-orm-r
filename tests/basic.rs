use turso::Error;
use turso_orm::{FromRow, SqlExecutor, TursoDb};



fn bool_from_int(value: i64) -> Result<bool, Error> { Ok(value != 0) }

#[derive(Debug, PartialEq, FromRow)]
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
    flag_color: Option<String>,
}

#[tokio::test]
async fn derive_from_row_and_crud() -> Result<(), Box<dyn std::error::Error>> {
    let db = TursoDb::memory().await?;

    db.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS todo (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            todo_title TEXT NOT NULL,
            description TEXT,
            completed INTEGER NOT NULL DEFAULT 0,
            selected INTEGER NOT NULL DEFAULT 0,
            flag_color STRING DEFAULT NULL
        );

        INSERT INTO todo (todo_title, completed, description) VALUES ('hello', 1, NULL);
        INSERT INTO todo (todo_title, completed, description) VALUES ('world', 0, 'desc');
        "#,
    ).await?;

    // INSERT
    db.insert("INSERT INTO todo (todo_title, completed, description) VALUES (?, ?, ?)", ("foo", 1_i8, Option::<String>::None),).await?;
    db.insert("INSERT INTO todo (todo_title, completed, description) VALUES (?, ?, ?)", ("bar", 0_i8, Some("bar desc".to_string())),).await?;
    // db.insert("INSERT INTO todo (todo_title,description, completed) VALUES (?, ?, ?)", ("学习 Dioxus", "Dioxus 是一个基于 Rust 的 UI 框架，用于构建跨平台的用户界面", 0_i64),).await?;
    // db.insert("INSERT INTO todo (todo_title,description, completed) VALUES (?, ?, ?)", ("学习 Turso", "Turso 是一个基于 Rust 的 database 框架，用于构建跨平台的数据库", 1_i64),).await?;

    let one = db.select_one::<Todo>("SELECT id, todo_title, completed, description FROM todo WHERE id = ?", (1_i8,),).await?.expect("todo");
    println!("one = {one:?}");
    
    assert_eq!(one, Todo { id: 1, title: "hello".into(), description: None, completed: true, selected: false, flag_color: None });

    assert_eq!(one.id, 1);
    assert_eq!(one.title, "hello");
    assert!(one.completed);
    assert_eq!(one.description, None);
    assert!(!one.selected);
    assert_eq!(one.flag_color, None);

    let list = db.select_list::<Todo>("SELECT completed, description, id, todo_title FROM todo ORDER BY id",(),).await?;
    println!("list = {list:?}");

    assert_eq!(list.len(), 4);
    assert_eq!(list[0].title, "hello");
    assert!(list[0].completed);
    assert!(!list[1].completed);
    assert_eq!(list[1].description.as_deref(), Some("desc"));

    // let affected = db.update("UPDATE todo SET completed = ? WHERE id = ?", (1_i8, 2_i8),).await?;
    // assert_eq!(affected, 1);

    // let affected = db.delete("DELETE FROM todo WHERE id = ?", (2_i8,),).await?;
    // assert_eq!(affected, 1);
    
    Ok(())
}
