use fsqlite as sql;
pub fn open() -> sql::Connection {
    sql::Connection::open_in_memory()
}
