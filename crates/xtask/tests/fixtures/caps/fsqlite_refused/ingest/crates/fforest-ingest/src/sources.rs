pub fn open() -> fsqlite::Connection {
    fsqlite::Connection::open_in_memory()
}
