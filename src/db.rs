use crate::model::Paste;
use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use tracing::*;

const PASTES_TABLE: TableDefinition<&str, &[u8]> = TableDefinition::new("pastes");

pub fn init_db(path: PathBuf) -> anyhow::Result<Arc<Database>> {
    let db = Database::builder()
        .set_cache_size(crate::CACHE_SIZE)
        .create(path)?;
    let write_db = db.begin_write()?;
    {
        write_db.open_table(PASTES_TABLE)?;
    }
    write_db.commit()?;

    Ok(Arc::new(db))
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn gen_unique(db: &Database) -> anyhow::Result<String> {
    let read_db = db.begin_read()?;
    let table = read_db.open_table(PASTES_TABLE)?;
    loop {
        let id = nanoid::nanoid!(crate::PASTE_ID_LEN);
        if table.get(id.as_str())?.is_none() {
            return Ok(id);
        }
    }
}

pub fn save(db: &Database, id: &str, paste: &Paste) -> anyhow::Result<()> {
    let struct_bytes = postcard::to_allocvec(paste)?;
    let write_db = db.begin_write()?;
    {
        let mut table = write_db.open_table(PASTES_TABLE)?;
        table.insert(id, struct_bytes.as_slice())?;
    }
    write_db.commit()?;

    Ok(())
}

pub fn read(db: &Database, id: &str) -> anyhow::Result<Option<Paste>> {
    let write_db = db.begin_write()?;

    let result = {
        let mut table = write_db.open_table(PASTES_TABLE)?;
        let Some(guard) = table.get(id)? else {
            return Ok(None);
        };

        let mut paste: Paste = postcard::from_bytes(guard.value())?;
        drop(guard);

        if now_unix() >= paste.expires {
            table.remove(id)?;
            None
        } else {
            if let Some(reads) = &mut paste.remaining_reads {
                if *reads <= 1 {
                    table.remove(id)?;
                } else {
                    *reads -= 1;
                    let updated = postcard::to_allocvec(&paste)?;
                    table.insert(id, updated.as_slice())?;
                }
            }
            Some(paste)
        }
    };

    write_db.commit()?;
    Ok(result)
}

pub fn reap(db: &Database) -> anyhow::Result<()> {
    let write_db = db.begin_write()?;

    {
        let mut table = write_db.open_table(PASTES_TABLE)?;

        let mut to_delete = Vec::new();

        let now = now_unix();
        for entry in table.iter()? {
            let (key_guard, val_guard) = entry?;
            let paste: Paste = postcard::from_bytes(val_guard.value())?;
            if now >= paste.expires {
                to_delete.push(key_guard.value().to_string());
            }
        }

        for id in &to_delete {
            table.remove(id.as_str())?;
        }
        trace!("reaped {} pastes", to_delete.len());
    }

    write_db.commit()?;

    Ok(())
}
