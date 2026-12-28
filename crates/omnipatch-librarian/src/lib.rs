use serde::{Deserialize, Serialize};
use std::path::Path;
use rusqlite::{params, Connection};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum LibrarianError {
    #[error("Database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Patch not found: id {0}")]
    NotFound(i64),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchRecord {
    pub id: i64,
    pub device_name: String,
    pub bank_name: String,
    pub patch_number: i32,
    pub patch_name: String,
    pub category: String,
    pub tags: Vec<String>,
    pub sysex_data: Vec<u8>,
    pub rating: i32,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceRecord {
    pub id: i64,
    pub manufacturer: String,
    pub model: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BankRecord {
    pub id: i64,
    pub device_id: i64,
    pub name: String,
    pub bank_type: String, // "ROM", "RAM", "Cartridge", "User"
}

/// Summary statistics for a single device patch bank in the Bank Manager.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BankSummary {
    pub device_name: String,
    pub bank_name: String,
    pub patch_count: usize,
    pub min_slot: i32,
    pub max_slot: i32,
    pub total_bytes: usize,
}

/// Combined filter criteria for querying patches via FTS5 + metadata facets.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PatchFilter {
    pub device_name: Option<String>,
    pub bank_name: Option<String>,
    pub category: Option<String>,
    pub min_rating: i32,
    pub search_query: String,
}

pub struct LibrarianDb {
    conn: Connection,
}

impl LibrarianDb {
    /// Initialize in-memory or on-disk SQLite database
    pub fn open<P: AsRef<Path>>(path: P) -> std::result::Result<Self, LibrarianError> {
        let conn = Connection::open(path)?;
        let mut db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    pub fn open_in_memory() -> std::result::Result<Self, LibrarianError> {
        let conn = Connection::open_in_memory()?;
        let mut db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&mut self) -> std::result::Result<(), LibrarianError> {
        self.conn.execute_batch(
            "PRAGMA foreign_keys = ON;

            -- Normalized Devices Table
            CREATE TABLE IF NOT EXISTS devices (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                manufacturer TEXT NOT NULL,
                model TEXT NOT NULL UNIQUE,
                category TEXT NOT NULL DEFAULT '',
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );

            -- Normalized Banks Table
            CREATE TABLE IF NOT EXISTS banks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                device_id INTEGER NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
                name TEXT NOT NULL,
                bank_type TEXT NOT NULL DEFAULT 'RAM',
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                UNIQUE(device_id, name)
            );

            -- Patches Table
            CREATE TABLE IF NOT EXISTS patches (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                device_name TEXT NOT NULL,
                bank_name TEXT NOT NULL,
                patch_number INTEGER NOT NULL,
                patch_name TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT '',
                tags TEXT NOT NULL DEFAULT '[]',
                sysex_data BLOB NOT NULL,
                rating INTEGER NOT NULL DEFAULT 0,
                notes TEXT NOT NULL DEFAULT '',
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );
            CREATE INDEX IF NOT EXISTS idx_device_bank ON patches(device_name, bank_name);
            CREATE INDEX IF NOT EXISTS idx_patch_name ON patches(patch_name);
            CREATE INDEX IF NOT EXISTS idx_category ON patches(category);

            -- High-Performance FTS5 Full-Text Search Virtual Table
            CREATE VIRTUAL TABLE IF NOT EXISTS patches_fts USING fts5(
                patch_name,
                category,
                tags,
                notes,
                content='patches',
                content_rowid='id'
            );

            -- Triggers to keep FTS5 synchronized with patches table
            CREATE TRIGGER IF NOT EXISTS patches_ai AFTER INSERT ON patches BEGIN
                INSERT INTO patches_fts(rowid, patch_name, category, tags, notes)
                VALUES (new.id, new.patch_name, new.category, new.tags, new.notes);
            END;

            CREATE TRIGGER IF NOT EXISTS patches_ad AFTER DELETE ON patches BEGIN
                INSERT INTO patches_fts(patches_fts, rowid, patch_name, category, tags, notes)
                VALUES('delete', old.id, old.patch_name, old.category, old.tags, old.notes);
            END;

            CREATE TRIGGER IF NOT EXISTS patches_au AFTER UPDATE ON patches BEGIN
                INSERT INTO patches_fts(patches_fts, rowid, patch_name, category, tags, notes)
                VALUES('delete', old.id, old.patch_name, old.category, old.tags, old.notes);
                INSERT INTO patches_fts(rowid, patch_name, category, tags, notes)
                VALUES (new.id, new.patch_name, new.category, new.tags, new.notes);
            END;
            "
        )?;
        Ok(())
    }

    pub fn insert_patch(&self, patch: &PatchRecord) -> std::result::Result<i64, LibrarianError> {
        let tags_json = serde_json::to_string(&patch.tags)?;
        self.conn.execute(
            "INSERT INTO patches (device_name, bank_name, patch_number, patch_name, category, tags, sysex_data, rating, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                patch.device_name,
                patch.bank_name,
                patch.patch_number,
                patch.patch_name,
                patch.category,
                tags_json,
                patch.sysex_data,
                patch.rating,
                patch.notes
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Format a user query safely for SQLite FTS5 `MATCH`, escaping punctuation like hyphens
    /// (e.g. `"TB-303"`, `"DX7-II"`) so FTS5 does not interpret `-` as the `NOT` operator.
    fn format_fts_query(query: &str) -> Option<String> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return None;
        }
        // If the user explicitly wrote FTS5 quotes or boolean operators, preserve as-is
        if trimmed.contains('"') || trimmed.contains(" OR ") || trimmed.contains(" AND ") {
            return Some(trimmed.to_string());
        }

        let terms: Vec<String> = trimmed
            .split_whitespace()
            .filter_map(|raw| {
                let is_prefix = raw.ends_with('*');
                let core = raw.trim_end_matches('*').replace('"', "\"\"");
                if core.is_empty() {
                    return None;
                }
                if is_prefix || trimmed.split_whitespace().count() == 1 {
                    Some(format!("\"{}\"*", core))
                } else {
                    Some(format!("\"{}\"", core))
                }
            })
            .collect();

        if terms.is_empty() {
            None
        } else {
            Some(terms.join(" "))
        }
    }

    /// Fast tokenized search across all fields using SQLite FTS5 engine
    pub fn search_fts(&self, query: &str) -> std::result::Result<Vec<PatchRecord>, LibrarianError> {
        let Some(formatted_query) = Self::format_fts_query(query) else {
            return Ok(Vec::new());
        };

        let mut stmt = self.conn.prepare(
            "SELECT p.id, p.device_name, p.bank_name, p.patch_number, p.patch_name, p.category, p.tags, p.sysex_data, p.rating, p.notes
             FROM patches_fts f
             JOIN patches p ON p.id = f.rowid
             WHERE patches_fts MATCH ?1
             ORDER BY rank"
        )?;

        let rows = stmt.query_map(params![formatted_query], |row| {
            let tags_str: String = row.get(6)?;
            let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
            Ok(PatchRecord {
                id: row.get(0)?,
                device_name: row.get(1)?,
                bank_name: row.get(2)?,
                patch_number: row.get(3)?,
                patch_name: row.get(4)?,
                category: row.get(5)?,
                tags,
                sysex_data: row.get(7)?,
                rating: row.get(8)?,
                notes: row.get(9)?,
            })
        })?;

        let mut results = Vec::new();
        for r in rows {
            results.push(r?);
        }
        Ok(results)
    }

    /// Standard filtered search by device name and/or keyword query
    pub fn search(&self, device: Option<&str>, query: Option<&str>) -> std::result::Result<Vec<PatchRecord>, LibrarianError> {
        let mut sql = "SELECT id, device_name, bank_name, patch_number, patch_name, category, tags, sysex_data, rating, notes FROM patches WHERE 1=1".to_string();
        if device.is_some() {
            sql.push_str(" AND device_name = :device");
        }
        if query.is_some() {
            sql.push_str(" AND (patch_name LIKE :query OR category LIKE :query OR tags LIKE :query)");
        }
        sql.push_str(" ORDER BY device_name, bank_name, patch_number ASC");

        let mut stmt = self.conn.prepare(&sql)?;
        let query_param = query.map(|q| format!("%{}%", q));
        
        let mut named_params: Vec<(&str, &dyn rusqlite::ToSql)> = Vec::new();
        if let Some(ref dev) = device {
            named_params.push((":device", dev));
        }
        if let Some(ref q) = query_param {
            named_params.push((":query", q));
        }

        let rows = stmt.query_map(named_params.as_slice(), |row| {
            let tags_str: String = row.get(6)?;
            let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
            Ok(PatchRecord {
                id: row.get(0)?,
                device_name: row.get(1)?,
                bank_name: row.get(2)?,
                patch_number: row.get(3)?,
                patch_name: row.get(4)?,
                category: row.get(5)?,
                tags,
                sysex_data: row.get(7)?,
                rating: row.get(8)?,
                notes: row.get(9)?,
            })
        })?;

        let mut results = Vec::new();
        for r in rows {
            results.push(r?);
        }
        Ok(results)
    }

    pub fn total_patches(&self) -> std::result::Result<usize, LibrarianError> {
        let count: i64 = self.conn.query_row("SELECT COUNT(*) FROM patches", [], |row| row.get(0))?;
        Ok(count as usize)
    }

    /// Fetches a single patch by its database row ID.
    pub fn get_patch(&self, id: i64) -> std::result::Result<PatchRecord, LibrarianError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, device_name, bank_name, patch_number, patch_name, category, tags, sysex_data, rating, notes
             FROM patches WHERE id = ?1",
        )?;
        stmt.query_row(params![id], Self::map_patch_row)
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => LibrarianError::NotFound(id),
                other => LibrarianError::Sqlite(other),
            })
    }

    /// Updates an existing patch's metadata, bank/slot assignment, tags, rating, notes, or SysEx payload.
    pub fn update_patch(&self, patch: &PatchRecord) -> std::result::Result<(), LibrarianError> {
        let tags_json = serde_json::to_string(&patch.tags)?;
        let affected = self.conn.execute(
            "UPDATE patches
             SET device_name = ?1, bank_name = ?2, patch_number = ?3, patch_name = ?4,
                 category = ?5, tags = ?6, sysex_data = ?7, rating = ?8, notes = ?9
             WHERE id = ?10",
            params![
                patch.device_name,
                patch.bank_name,
                patch.patch_number,
                patch.patch_name,
                patch.category,
                tags_json,
                patch.sysex_data,
                patch.rating.clamp(0, 5),
                patch.notes,
                patch.id
            ],
        )?;
        if affected == 0 {
            return Err(LibrarianError::NotFound(patch.id));
        }
        Ok(())
    }

    /// Updates a patch's star rating (`0..=5`).
    pub fn set_rating(&self, id: i64, rating: i32) -> std::result::Result<(), LibrarianError> {
        let affected = self.conn.execute(
            "UPDATE patches SET rating = ?1 WHERE id = ?2",
            params![rating.clamp(0, 5), id],
        )?;
        if affected == 0 {
            return Err(LibrarianError::NotFound(id));
        }
        Ok(())
    }

    /// Permanently removes a patch by ID (FTS5 index stays synced via SQLite trigger).
    pub fn delete_patch(&self, id: i64) -> std::result::Result<(), LibrarianError> {
        let affected = self.conn.execute("DELETE FROM patches WHERE id = ?1", params![id])?;
        if affected == 0 {
            return Err(LibrarianError::NotFound(id));
        }
        Ok(())
    }

    /// Moves a patch to a target bank and slot number.
    pub fn move_patch(
        &self,
        id: i64,
        target_bank: &str,
        target_slot: i32,
    ) -> std::result::Result<(), LibrarianError> {
        let affected = self.conn.execute(
            "UPDATE patches SET bank_name = ?1, patch_number = ?2 WHERE id = ?3",
            params![target_bank, target_slot, id],
        )?;
        if affected == 0 {
            return Err(LibrarianError::NotFound(id));
        }
        Ok(())
    }

    /// Copies a patch into a target bank and slot number, returning the new patch's ID.
    pub fn duplicate_patch_to_slot(
        &self,
        id: i64,
        target_bank: &str,
        target_slot: i32,
    ) -> std::result::Result<i64, LibrarianError> {
        let mut copy = self.get_patch(id)?;
        copy.id = 0;
        copy.bank_name = target_bank.to_string();
        copy.patch_number = target_slot;
        self.insert_patch(&copy)
    }

    /// Swaps the patch slot numbers of two patches within the same device & bank.
    pub fn swap_slots(
        &self,
        device_name: &str,
        bank_name: &str,
        slot_a: i32,
        slot_b: i32,
    ) -> std::result::Result<(), LibrarianError> {
        if slot_a == slot_b {
            return Ok(());
        }
        let id_a: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM patches WHERE device_name = ?1 AND bank_name = ?2 AND patch_number = ?3 LIMIT 1",
                params![device_name, bank_name, slot_a],
                |r| r.get(0),
            )
            .ok();
        let id_b: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM patches WHERE device_name = ?1 AND bank_name = ?2 AND patch_number = ?3 LIMIT 1",
                params![device_name, bank_name, slot_b],
                |r| r.get(0),
            )
            .ok();

        if let Some(a) = id_a {
            self.conn.execute("UPDATE patches SET patch_number = ?1 WHERE id = ?2", params![slot_b, a])?;
        }
        if let Some(b) = id_b {
            self.conn.execute("UPDATE patches SET patch_number = ?1 WHERE id = ?2", params![slot_a, b])?;
        }
        Ok(())
    }

    /// Renames an entire bank for a specific device.
    pub fn rename_bank(
        &self,
        device_name: &str,
        old_bank: &str,
        new_bank: &str,
    ) -> std::result::Result<usize, LibrarianError> {
        let n = self.conn.execute(
            "UPDATE patches SET bank_name = ?1 WHERE device_name = ?2 AND bank_name = ?3",
            params![new_bank, device_name, old_bank],
        )?;
        Ok(n)
    }

    /// Deletes all patches in a specific device bank.
    pub fn delete_bank(
        &self,
        device_name: &str,
        bank_name: &str,
    ) -> std::result::Result<usize, LibrarianError> {
        let n = self.conn.execute(
            "DELETE FROM patches WHERE device_name = ?1 AND bank_name = ?2",
            params![device_name, bank_name],
        )?;
        Ok(n)
    }

    /// Lists all distinct devices present in the librarian along with their patch counts.
    pub fn list_devices(&self) -> std::result::Result<Vec<(String, usize)>, LibrarianError> {
        let mut stmt = self.conn.prepare(
            "SELECT device_name, COUNT(*) FROM patches GROUP BY device_name ORDER BY device_name ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let name: String = row.get(0)?;
            let cnt: i64 = row.get(1)?;
            Ok((name, cnt as usize))
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    /// Lists distinct patch categories and counts (optionally scoped to a single device).
    pub fn list_categories(
        &self,
        device_name: Option<&str>,
    ) -> std::result::Result<Vec<(String, usize)>, LibrarianError> {
        let mut out = Vec::new();
        if let Some(dev) = device_name {
            let mut stmt = self.conn.prepare(
                "SELECT category, COUNT(*) FROM patches WHERE device_name = ?1 AND category != ''
                 GROUP BY category ORDER BY COUNT(*) DESC, category ASC",
            )?;
            let rows = stmt.query_map(params![dev], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as usize))
            })?;
            for r in rows {
                out.push(r?);
            }
        } else {
            let mut stmt = self.conn.prepare(
                "SELECT category, COUNT(*) FROM patches WHERE category != ''
                 GROUP BY category ORDER BY COUNT(*) DESC, category ASC",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as usize))
            })?;
            for r in rows {
                out.push(r?);
            }
        }
        Ok(out)
    }

    /// Returns bank-level summaries (patch count, slot range, SysEx size) for the Bank Manager.
    pub fn list_banks(
        &self,
        device_name: Option<&str>,
    ) -> std::result::Result<Vec<BankSummary>, LibrarianError> {
        let mut out = Vec::new();
        let map_row = |row: &rusqlite::Row<'_>| -> rusqlite::Result<BankSummary> {
            Ok(BankSummary {
                device_name: row.get(0)?,
                bank_name: row.get(1)?,
                patch_count: row.get::<_, i64>(2)? as usize,
                min_slot: row.get(3)?,
                max_slot: row.get(4)?,
                total_bytes: row.get::<_, i64>(5)? as usize,
            })
        };

        if let Some(dev) = device_name {
            let mut stmt = self.conn.prepare(
                "SELECT device_name, bank_name, COUNT(*), MIN(patch_number), MAX(patch_number),
                        COALESCE(SUM(LENGTH(sysex_data)), 0)
                 FROM patches WHERE device_name = ?1
                 GROUP BY device_name, bank_name
                 ORDER BY bank_name ASC",
            )?;
            for r in stmt.query_map(params![dev], map_row)? {
                out.push(r?);
            }
        } else {
            let mut stmt = self.conn.prepare(
                "SELECT device_name, bank_name, COUNT(*), MIN(patch_number), MAX(patch_number),
                        COALESCE(SUM(LENGTH(sysex_data)), 0)
                 FROM patches
                 GROUP BY device_name, bank_name
                 ORDER BY device_name ASC, bank_name ASC",
            )?;
            for r in stmt.query_map([], map_row)? {
                out.push(r?);
            }
        }
        Ok(out)
    }

    /// Combined high-speed search using SQLite FTS5 when `search_query` is non-empty,
    /// intersected with optional device, bank, category, and minimum star rating filters.
    pub fn query_patches(
        &self,
        filter: &PatchFilter,
    ) -> std::result::Result<Vec<PatchRecord>, LibrarianError> {
        let base = if !filter.search_query.trim().is_empty() {
            self.search_fts(&filter.search_query)?
        } else {
            let mut stmt = self.conn.prepare(
                "SELECT id, device_name, bank_name, patch_number, patch_name, category, tags, sysex_data, rating, notes
                 FROM patches
                 ORDER BY device_name ASC, bank_name ASC, patch_number ASC",
            )?;
            let mut all = Vec::new();
            for r in stmt.query_map([], Self::map_patch_row)? {
                all.push(r?);
            }
            all
        };

        Ok(base
            .into_iter()
            .filter(|p| {
                if let Some(ref d) = filter.device_name {
                    if !p.device_name.eq_ignore_ascii_case(d) {
                        return false;
                    }
                }
                if let Some(ref b) = filter.bank_name {
                    if !p.bank_name.eq_ignore_ascii_case(b) {
                        return false;
                    }
                }
                if let Some(ref c) = filter.category {
                    if !p.category.eq_ignore_ascii_case(c) {
                        return false;
                    }
                }
                !(filter.min_rating > 0 && p.rating < filter.min_rating)
            })
            .collect())
    }

    /// Splits a raw `.syx` binary buffer into individual `F0 ... F7` SysEx frames and imports them
    /// into the specified device & bank. Automatically unpacks standard 4,104-byte Yamaha DX7
    /// 32-voice bulk dumps (`F0 43 00 09 20 00 ... F7`) into 32 individually named patches!
    pub fn import_syx_bytes(
        &self,
        device_name: &str,
        bank_name: &str,
        raw: &[u8],
    ) -> std::result::Result<Vec<i64>, LibrarianError> {
        let frames = split_sysex_frames(raw);
        let mut inserted = Vec::new();
        let mut next_slot: i32 = self
            .conn
            .query_row(
                "SELECT COALESCE(MAX(patch_number), 0) + 1 FROM patches WHERE device_name = ?1 AND bank_name = ?2",
                params![device_name, bank_name],
                |r| r.get(0),
            )
            .unwrap_or(1);

        for frame in frames {
            // Detect standard Yamaha DX7 32-voice bulk VMEM dump (4104 bytes: F0 43 0x 09 20 00 <4096 bytes> <cs> F7)
            if frame.len() == 4104
                && frame[0] == 0xF0
                && frame[1] == 0x43
                && frame[3] == 0x09
                && frame[4] == 0x20
                && frame[5] == 0x00
            {
                for v in 0..32usize {
                    let voice_start = 6 + v * 128;
                    let voice_bytes = &frame[voice_start..voice_start + 128];
                    let raw_name = &voice_bytes[118..128];
                    let name: String = raw_name
                        .iter()
                        .map(|&b| if (0x20..=0x7E).contains(&b) { b as char } else { ' ' })
                        .collect::<String>()
                        .trim()
                        .to_string();
                    let patch_name = if name.is_empty() {
                        format!("DX7 Voice {:02}", v + 1)
                    } else {
                        name
                    };
                    let mut single_syx = Vec::with_capacity(136);
                    single_syx.extend_from_slice(&[0xF0, 0x43, 0x00, 0x09, 0x00, 0x80]);
                    single_syx.extend_from_slice(voice_bytes);
                    let sum: i32 = voice_bytes.iter().map(|&b| i32::from(b)).sum();
                    single_syx.push(((-sum) & 0x7F) as u8);
                    single_syx.push(0xF7);

                    let rec = PatchRecord {
                        id: 0,
                        device_name: device_name.to_string(),
                        bank_name: bank_name.to_string(),
                        patch_number: next_slot,
                        patch_name,
                        category: infer_patch_category(&raw_name.iter().map(|&b| b as char).collect::<String>()),
                        tags: vec!["dx7".to_string(), "fm".to_string(), "syx-import".to_string()],
                        sysex_data: single_syx,
                        rating: 4,
                        notes: format!("Imported from DX7 32-voice VMEM bulk dump (slot {:02})", v + 1),
                    };
                    inserted.push(self.insert_patch(&rec)?);
                    next_slot += 1;
                }
                continue;
            }

            let rec = PatchRecord {
                id: 0,
                device_name: device_name.to_string(),
                bank_name: bank_name.to_string(),
                patch_number: next_slot,
                patch_name: format!("Imported Patch {:03}", next_slot),
                category: "User".to_string(),
                tags: vec!["syx-import".to_string()],
                sysex_data: frame,
                rating: 3,
                notes: "Imported from .syx SysEx file".to_string(),
            };
            inserted.push(self.insert_patch(&rec)?);
            next_slot += 1;
        }
        Ok(inserted)
    }

    /// Exports an entire device bank as a single concatenated `.syx` binary buffer (ordered by slot).
    pub fn export_bank_syx(
        &self,
        device_name: &str,
        bank_name: &str,
    ) -> std::result::Result<Vec<u8>, LibrarianError> {
        let patches = self.query_patches(&PatchFilter {
            device_name: Some(device_name.to_string()),
            bank_name: Some(bank_name.to_string()),
            ..Default::default()
        })?;
        let mut out = Vec::new();
        for p in patches {
            out.extend_from_slice(&p.sysex_data);
        }
        Ok(out)
    }

    /// Seeds a curated, authentic multi-device studio patch library for offline previews & instant browsing.
    pub fn seed_studio_library(&self) -> std::result::Result<usize, LibrarianError> {
        type SeedPatch<'a> = (&'a str, &'a str, i32, &'a str, &'a str, &'a [&'a str], &'a [u8], i32, &'a str);
        if self.total_patches()? > 0 {
            return Ok(0);
        }
        let seeds: &[SeedPatch<'_>] = &[
            ("Roland Juno-106", "Group A", 1, "A-11 String Ens 1", "Strings", &["analog", "chorus", "warm"], &[0xF0, 0x41, 0x30, 0x00, 0x00, 0x40, 0x50, 0xF7], 5, "Lush 6-voice DCO string ensemble with BBD Chorus II"),
            ("Roland Juno-106", "Group A", 2, "A-12 Brass Pad", "Brass", &["analog", "poly", "80s"], &[0xF0, 0x41, 0x30, 0x00, 0x01, 0x62, 0x38, 0xF7], 5, "Punchy 24dB IR3109 filter brass swell"),
            ("Roland Juno-106", "Group A", 3, "A-13 Sub Funk Bass", "Bass", &["sub", "funk", "punchy"], &[0xF0, 0x41, 0x30, 0x00, 0x02, 0x30, 0x70, 0xF7], 4, "Tight square sub-oscillator bass with snappy decay"),
            ("Roland Juno-106", "Group A", 4, "A-14 PWM Dream Pad", "Pad", &["pwm", "ambient", "lush"], &[0xF0, 0x41, 0x30, 0x00, 0x03, 0x48, 0x60, 0xF7], 5, "Slow LFO pulse-width modulation pad"),
            ("Roland Juno-106", "Group B", 1, "B-11 Synth Organ", "Organ", &["retro", "chorus"], &[0xF0, 0x41, 0x30, 0x00, 0x40, 0x55, 0x20, 0xF7], 4, "Hollow resonant square-wave organ"),
            ("Roland Juno-106", "Group B", 2, "B-12 Glass Bells", "Bell", &["pluck", "bright"], &[0xF0, 0x41, 0x30, 0x00, 0x41, 0x72, 0x10, 0xF7], 3, "Self-oscillating VCF resonant bell pluck"),
            ("Yamaha DX7", "ROM 1A", 1, "BRASS 1", "Brass", &["fm", "6-op", "80s"], &[0xF0, 0x43, 0x00, 0x00, 0x01, 0x1B, 0xF7], 5, "Iconic Algorithm 22 bright FM brass stab"),
            ("Yamaha DX7", "ROM 1A", 2, "E.PIANO 1", "Keys", &["fm", "tine", "rhodes", "classic"], &[0xF0, 0x43, 0x00, 0x00, 0x05, 0x3A, 0xF7], 5, "Algorithm 5 legendary crystalline FM tine electric piano"),
            ("Yamaha DX7", "ROM 1A", 3, "BASS 1", "Bass", &["fm", "slap", "lately"], &[0xF0, 0x43, 0x00, 0x00, 0x10, 0x4C, 0xF7], 5, "Percussive metallic FM synth bass"),
            ("Yamaha DX7", "ROM 1A", 4, "TUB BELLS", "Bell", &["fm", "inharmonic", "chime"], &[0xF0, 0x43, 0x00, 0x00, 0x05, 0x64, 0xF7], 4, "Shimmering non-integer operator ratio tubular bells"),
            ("Moog Subsequent 37 / Subsequent 25", "Punchy Bass & Leads Bank 1", 1, "Multidrive Sub Lead", "Bass", &["ladder", "moog", "multidrive"], &[0xF0, 0x04, 0x08, 0x00, 0x01, 0x52, 0xF7], 5, "Saturated 24dB Ladder filter bass with Feedback + Multidrive"),
            ("Moog Subsequent 37 / Subsequent 25", "Punchy Bass & Leads Bank 1", 2, "Duo Sync Screamer", "Lead", &["hard-sync", "duo", "paraphonic"], &[0xF0, 0x04, 0x08, 0x00, 0x02, 0x68, 0xF7], 4, "Paraphonic Osc 2 Hard Sync lead with Mod 1 pitch sweep"),
            ("Sequential Circuits Prophet VS", "Preset Bank", 1, "VS-00 Film Cue", "Pad", &["vector", "curtis", "cinematic"], &[0xF0, 0x01, 0x0A, 0x00, 0x00, 0x44, 0xF7], 5, "Evolving 4-wave Vector Joystick cinematic pad through Curtis 24dB LP"),
            ("Sequential Circuits Prophet VS", "Preset Bank", 2, "VS-04 Glass Choir", "Vocal", &["vector", "digital", "ethereal"], &[0xF0, 0x01, 0x0A, 0x00, 0x04, 0x39, 0xF7], 5, "Shimmering digital wavetable choir with stereo analog chorus"),
            ("Clavia Nord Stage 4", "Bank A", 1, "B3 Gospel 888000008", "Organ", &["tonewheel", "rotary", "drawbars"], &[0xF0, 0x33, 0x00, 0x1D, 0x01, 0x40, 0xF7], 5, "Full 9-bar B3 drawbar registration with 122 Rotary & tube drive"),
            ("Clavia Nord Stage 4", "Bank A", 2, "White Grand + Pad", "Keys", &["piano", "layer", "stage"], &[0xF0, 0x33, 0x00, 0x1D, 0x02, 0x52, 0xF7], 5, "Acoustic grand layered with Wave 2 analog string pad"),
            ("Access Virus TI / TI2 / Snow", "Bank RAM A", 1, "Hypersaw Super Lead", "Lead", &["hypersaw", "trance", "dual-filter"], &[0xF0, 0x00, 0x20, 0x33, 0x01, 0x10, 0xF7], 5, "Stacked detuned Hypersaw lead with saturation & stereo delay"),
            ("Waldorf Blofeld", "Bank A", 1, "PPG Glass Wave", "Pad", &["wavetable", "ppg", "comb"], &[0xF0, 0x3E, 0x13, 0x00, 0x10, 0x00, 0xF7], 5, "Sweeping PPG wavetable scan through dual comb + LP24 filters"),
            ("Strymon BigSky", "Bank 1", 1, "Cloud Ethereal Ambient", "FX", &["reverb", "cloud", "shimmer"], &[0xF0, 0x00, 0x01, 0x55, 0x12, 0x00, 0xF7], 5, "Lush infinite Cloud reverb machine with subtle modulation"),
            ("Yamaha DM2000VCM", "Scene Memory", 1, "01 · Studio Tracking 96k", "Scene", &["mixer", "console", "vcm"], &[0xF0, 0x43, 0x10, 0x3E, 0x0E, 0x01, 0xF7], 5, "96-channel tracking template with VCM 276 bus compression"),
        ];

        for &(dev, bank, slot, name, cat, tags, syx, rating, notes) in seeds {
            self.insert_patch(&PatchRecord {
                id: 0,
                device_name: dev.to_string(),
                bank_name: bank.to_string(),
                patch_number: slot,
                patch_name: name.to_string(),
                category: cat.to_string(),
                tags: tags.iter().map(|s| s.to_string()).collect(),
                sysex_data: syx.to_vec(),
                rating,
                notes: notes.to_string(),
            })?;
        }
        Ok(seeds.len())
    }

    fn map_patch_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PatchRecord> {
        let tags_str: String = row.get(6)?;
        let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
        Ok(PatchRecord {
            id: row.get(0)?,
            device_name: row.get(1)?,
            bank_name: row.get(2)?,
            patch_number: row.get(3)?,
            patch_name: row.get(4)?,
            category: row.get(5)?,
            tags,
            sysex_data: row.get(7)?,
            rating: row.get(8)?,
            notes: row.get(9)?,
        })
    }
}

/// Splits a raw `.syx` byte stream into individual `F0 ... F7` SysEx messages.
pub fn split_sysex_frames(raw: &[u8]) -> Vec<Vec<u8>> {
    let mut frames = Vec::new();
    let mut start: Option<usize> = None;
    for (i, &b) in raw.iter().enumerate() {
        if b == 0xF0 {
            start = Some(i);
        } else if b == 0xF7 {
            if let Some(s) = start.take() {
                frames.push(raw[s..=i].to_vec());
            }
        }
    }
    frames
}

/// Infers a musical patch category from a patch name string.
pub fn infer_patch_category(name: &str) -> String {
    let low = name.to_lowercase();
    if low.contains("bass") || low.contains("sub") || low.contains("303") {
        "Bass".to_string()
    } else if low.contains("lead") || low.contains("solo") || low.contains("sync") {
        "Lead".to_string()
    } else if low.contains("pad") || low.contains("atmos") || low.contains("sweep") || low.contains("dream") {
        "Pad".to_string()
    } else if low.contains("brass") || low.contains("horn") || low.contains("trpt") {
        "Brass".to_string()
    } else if low.contains("str") || low.contains("viol") || low.contains("cello") || low.contains("orch") {
        "Strings".to_string()
    } else if low.contains("piano") || low.contains("ep") || low.contains("rhodes") || low.contains("clav") || low.contains("wurl") {
        "Keys".to_string()
    } else if low.contains("org") || low.contains("b3") || low.contains("drawbar") || low.contains("leslie") {
        "Organ".to_string()
    } else if low.contains("bell") || low.contains("chime") || low.contains("marimba") || low.contains("vibe") {
        "Bell".to_string()
    } else if low.contains("drum") || low.contains("kit") || low.contains("kick") || low.contains("snare") || low.contains("perc") {
        "Drums".to_string()
    } else if low.contains("rev") || low.contains("delay") || low.contains("cloud") || low.contains("fx") || low.contains("hall") {
        "FX".to_string()
    } else if low.contains("scene") || low.contains("mix") || low.contains("console") {
        "Scene".to_string()
    } else {
        "Synth".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_librarian_memory_and_fts5() {
        let db = LibrarianDb::open_in_memory().unwrap();
        let p1 = PatchRecord {
            id: 0,
            device_name: "Access Virus A".to_string(),
            bank_name: "Bank A".to_string(),
            patch_number: 1,
            patch_name: "HyperSaw Lead".to_string(),
            category: "Lead".to_string(),
            tags: vec!["trance".to_string(), "analog".to_string(), "rave".to_string()],
            sysex_data: vec![0xF0, 0x00, 0x20, 0x33, 0xF7],
            rating: 5,
            notes: "Classic super-saw trance pluck lead".to_string(),
        };
        let p2 = PatchRecord {
            id: 0,
            device_name: "Casio CZ-1".to_string(),
            bank_name: "Preset Bank A".to_string(),
            patch_number: 1,
            patch_name: "Warm Brass Ensemble".to_string(),
            category: "Brass".to_string(),
            tags: vec!["phase-distortion".to_string(), "warm".to_string()],
            sysex_data: vec![0xF0, 0x44, 0x00, 0x00, 0x70, 0xF7],
            rating: 4,
            notes: "Iconic 16 DCO brass ensemble with stereo chorus".to_string(),
        };

        db.insert_patch(&p1).unwrap();
        db.insert_patch(&p2).unwrap();

        assert_eq!(db.total_patches().unwrap(), 2);

        // Test standard search
        let found = db.search(Some("Access Virus A"), Some("Lead")).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].patch_name, "HyperSaw Lead");

        // Test FTS5 instant search across patch names
        let fts_lead = db.search_fts("HyperSaw").unwrap();
        assert_eq!(fts_lead.len(), 1);
        assert_eq!(fts_lead[0].patch_name, "HyperSaw Lead");

        // Test FTS5 instant search across notes
        let fts_chorus = db.search_fts("chorus").unwrap();
        assert_eq!(fts_chorus.len(), 1);
        assert_eq!(fts_chorus[0].device_name, "Casio CZ-1");

        // Test FTS5 instant search across tags
        let fts_trance = db.search_fts("trance").unwrap();
        assert_eq!(fts_trance.len(), 1);

        // Test FTS5 hyphenated & empty queries do not crash with syntax errors
        let fts_hyphen = db.search_fts("phase-distortion").unwrap();
        assert_eq!(fts_hyphen.len(), 1);
        assert_eq!(fts_hyphen[0].device_name, "Casio CZ-1");
        assert!(db.search_fts("   ").unwrap().is_empty());
    }

    #[test]
    fn test_bank_manager_crud_slot_swap_and_syx_import_export() {
        let db = LibrarianDb::open_in_memory().unwrap();
        let seeded = db.seed_studio_library().unwrap();
        assert!(seeded >= 18);

        // Devices, banks & category aggregation
        let devices = db.list_devices().unwrap();
        assert!(devices.iter().any(|(d, c)| d == "Roland Juno-106" && *c >= 6));
        let juno_banks = db.list_banks(Some("Roland Juno-106")).unwrap();
        assert_eq!(juno_banks.len(), 2);

        // Combined FTS5 + facet filter
        let warm_juno = db
            .query_patches(&PatchFilter {
                device_name: Some("Roland Juno-106".into()),
                min_rating: 5,
                search_query: "chorus".into(),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(warm_juno.len(), 1);
        assert_eq!(warm_juno[0].patch_name, "A-11 String Ens 1");

        // Slot swap & bank rename
        db.swap_slots("Roland Juno-106", "Group A", 1, 2).unwrap();
        let group_a = db
            .query_patches(&PatchFilter {
                device_name: Some("Roland Juno-106".into()),
                bank_name: Some("Group A".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(group_a[0].patch_name, "A-12 Brass Pad");
        assert_eq!(group_a[1].patch_name, "A-11 String Ens 1");

        // Export bank .syx and re-import into a new User Bank
        let syx_blob = db.export_bank_syx("Roland Juno-106", "Group A").unwrap();
        let frames = split_sysex_frames(&syx_blob);
        assert_eq!(frames.len(), 4);
        let imported = db.import_syx_bytes("Roland Juno-106", "User Backup", &syx_blob).unwrap();
        assert_eq!(imported.len(), 4);

        // DX7 32-voice 4,104-byte VMEM bulk dump auto-unpacking!
        let mut dx7_vmem = vec![0u8; 4104];
        dx7_vmem[0] = 0xF0;
        dx7_vmem[1] = 0x43;
        dx7_vmem[2] = 0x00;
        dx7_vmem[3] = 0x09;
        dx7_vmem[4] = 0x20;
        dx7_vmem[5] = 0x00;
        dx7_vmem[6 + 118..6 + 128].copy_from_slice(b"LATELYBASS");
        dx7_vmem[6 + 128 + 118..6 + 128 + 128].copy_from_slice(b"EP TINE 84");
        dx7_vmem[4103] = 0xF7;
        let dx_ids = db.import_syx_bytes("Yamaha DX7", "Imported VMEM", &dx7_vmem).unwrap();
        assert_eq!(dx_ids.len(), 32);
        let v1 = db.get_patch(dx_ids[0]).unwrap();
        let v2 = db.get_patch(dx_ids[1]).unwrap();
        assert_eq!(v1.patch_name, "LATELYBASS");
        assert_eq!(v1.category, "Bass");
        assert_eq!(v2.patch_name, "EP TINE 84");
        assert_eq!(v2.category, "Keys");
    }
}
