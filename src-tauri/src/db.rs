//! The saved queue: SQLite in the app's data folder.

use crate::engine::{Item, State};
use rusqlite::{params, Connection, Result};
use std::path::Path;

const SCHEMA: &str = "
PRAGMA journal_mode = WAL;
CREATE TABLE IF NOT EXISTS batches (
  id           INTEGER PRIMARY KEY,
  created_at   TEXT NOT NULL,
  label        TEXT
);
CREATE TABLE IF NOT EXISTS items (
  id            INTEGER PRIMARY KEY,
  batch_id      INTEGER NOT NULL REFERENCES batches(id),
  url           TEXT NOT NULL,
  source_host   TEXT NOT NULL,
  file_name     TEXT,
  dest_path     TEXT,
  state         TEXT NOT NULL,
  bytes_total   INTEGER,
  bytes_done    INTEGER NOT NULL DEFAULT 0,
  etag          TEXT,
  last_modified TEXT,
  attempts      INTEGER NOT NULL DEFAULT 0,
  error         TEXT,
  converted     INTEGER NOT NULL DEFAULT 0,
  position      INTEGER NOT NULL,
  created_at    TEXT NOT NULL,
  finished_at   TEXT
);
CREATE INDEX IF NOT EXISTS items_state ON items(state);
CREATE INDEX IF NOT EXISTS items_batch ON items(batch_id);
";

const SAVE: &str = "UPDATE items SET file_name=?2, dest_path=?3, state=?4, bytes_total=?5, bytes_done=?6,
  etag=?7, last_modified=?8, attempts=?9, error=?10, converted=?11,
  finished_at = CASE WHEN ?4 = 'done' THEN COALESCE(finished_at, datetime('now')) ELSE NULL END
  WHERE id=?1";

pub struct Db {
    conn: Connection,
}

fn save_with(conn: &Connection, it: &Item) -> Result<()> {
    conn.prepare_cached(SAVE)?.execute(params![
        it.id,
        it.file_name,
        it.dest_path,
        it.state.as_str(),
        it.bytes_total.map(|n| n as i64),
        it.bytes_done as i64,
        it.etag,
        it.last_modified,
        it.attempts,
        it.error,
        it.converted,
    ])?;
    Ok(())
}

impl Db {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self { conn })
    }

    #[cfg(test)]
    pub fn memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self { conn })
    }

    /// Everything still in the queue, in order.
    pub fn load(&self) -> Result<Vec<Item>> {
        let mut st = self.conn.prepare(
            "SELECT id, batch_id, url, source_host, file_name, dest_path, state, bytes_total, bytes_done,
                    etag, last_modified, attempts, error, converted, position
             FROM items WHERE state <> 'cancelled' ORDER BY position",
        )?;
        let rows = st.query_map([], |r| {
            let state: String = r.get(6)?;
            Ok(Item {
                id: r.get(0)?,
                batch_id: r.get(1)?,
                url: r.get(2)?,
                source_host: r.get(3)?,
                file_name: r.get(4)?,
                dest_path: r.get(5)?,
                state: State::parse(&state),
                bytes_total: r.get::<_, Option<i64>>(7)?.map(|n| n.max(0) as u64),
                bytes_done: r.get::<_, i64>(8)?.max(0) as u64,
                etag: r.get(9)?,
                last_modified: r.get(10)?,
                attempts: r.get(11)?,
                error: r.get(12)?,
                converted: r.get(13)?,
                position: r.get(14)?,
                speed: 0,
                eta: None,
                note: None,
            })
        })?;
        rows.collect()
    }

    /// Adds one batch of (address, host) pairs to the end of the queue.
    pub fn insert(&mut self, links: &[(String, String)]) -> Result<Vec<Item>> {
        let tx = self.conn.transaction()?;
        tx.execute("INSERT INTO batches (created_at) VALUES (datetime('now'))", [])?;
        let batch_id = tx.last_insert_rowid();
        let mut position: i64 = tx.query_row("SELECT COALESCE(MAX(position), 0) FROM items", [], |r| r.get(0))?;
        let mut items = Vec::with_capacity(links.len());
        {
            let mut st = tx.prepare(
                "INSERT INTO items (batch_id, url, source_host, state, position, created_at)
                 VALUES (?1, ?2, ?3, 'queued', ?4, datetime('now'))",
            )?;
            for (url, host) in links {
                position += 1;
                st.execute(params![batch_id, url, host, position])?;
                items.push(Item::new(tx.last_insert_rowid(), batch_id, url.clone(), host.clone(), position));
            }
        }
        tx.commit()?;
        Ok(items)
    }

    pub fn save(&self, it: &Item) -> Result<()> {
        save_with(&self.conn, it)
    }

    pub fn save_many(&mut self, items: &[Item]) -> Result<()> {
        let tx = self.conn.transaction()?;
        for it in items {
            save_with(&tx, it)?;
        }
        tx.commit()
    }

    pub fn progress(&self, id: i64, bytes_done: u64) -> Result<()> {
        self.conn
            .prepare_cached("UPDATE items SET bytes_done=?2 WHERE id=?1")?
            .execute(params![id, bytes_done as i64])?;
        Ok(())
    }

    pub fn mark_cancelled(&mut self, ids: &[i64]) -> Result<()> {
        let tx = self.conn.transaction()?;
        for id in ids {
            tx.execute("UPDATE items SET state='cancelled' WHERE id=?1", params![id])?;
        }
        tx.commit()
    }

    pub fn delete(&mut self, ids: &[i64]) -> Result<()> {
        let tx = self.conn.transaction()?;
        for id in ids {
            tx.execute("DELETE FROM items WHERE id=?1", params![id])?;
        }
        tx.commit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut db = Db::memory().unwrap();
        let mut items = db
            .insert(&[("https://a.example/1".into(), "a.example".into()), ("https://a.example/2".into(), "a.example".into())])
            .unwrap();
        assert_eq!(items.len(), 2);
        assert!(items[0].position < items[1].position);

        items[0].state = State::Done;
        items[0].file_name = Some("1.pdf".into());
        items[0].bytes_total = Some(10);
        items[0].bytes_done = 10;
        db.save(&items[0]).unwrap();
        db.mark_cancelled(&[items[1].id]).unwrap();

        let loaded = db.load().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].state, State::Done);
        assert_eq!(loaded[0].file_name.as_deref(), Some("1.pdf"));
        assert_eq!(loaded[0].bytes_total, Some(10));

        db.delete(&[items[0].id]).unwrap();
        assert!(db.load().unwrap().is_empty());
    }
}
