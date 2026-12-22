//! Small append-only, length-framed journal for development and tests.
//!
//! The format is deliberately versioned and self-contained. It is not claimed
//! to be compatible with the systemd journal file format or its APIs.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const MAGIC: &[u8; 8] = b"INTIUMJ1";
const MAX_RECORD_SIZE: usize = 1024 * 1024;

/// One immutable journal entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalRecord {
    /// Monotonically increasing sequence number within this file.
    pub sequence: u64,
    /// Wall-clock timestamp in milliseconds since the Unix epoch.
    pub unix_time_ms: u64,
    /// Event name.
    pub event: String,
    /// Opaque UTF-8 details.
    pub detail: String,
}

/// Append-only writer. Existing entries are never rewritten by this API.
#[derive(Debug)]
pub struct Journal {
    file: File,
    next_sequence: u64,
    poisoned: bool,
}

impl Journal {
    /// Open or initialize a journal file and recover its next sequence number.
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        if file.metadata()?.len() == 0 {
            file.write_all(MAGIC)?;
            file.sync_all()?;
        }
        let last_sequence = read_last_sequence_from(&mut file)?;
        let next_sequence = match last_sequence {
            Some(sequence) => sequence.checked_add(1).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "journal sequence exhausted")
            })?,
            None => 1,
        };
        file.seek(SeekFrom::End(0))?;
        Ok(Self {
            file,
            next_sequence,
            poisoned: false,
        })
    }

    /// Append a record and sync it to the underlying file before returning.
    pub fn append(&mut self, event: &str, detail: &str) -> io::Result<u64> {
        let event_bytes = event.as_bytes();
        let detail_bytes = detail.as_bytes();
        let event_len = u16::try_from(event_bytes.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "event name is too long"))?;
        let detail_len = u32::try_from(detail_bytes.len()).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidInput, "journal detail is too long")
        })?;
        let payload_len = 18usize
            .checked_add(event_bytes.len())
            .and_then(|size| size.checked_add(4 + detail_bytes.len()))
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "journal record too large")
            })?;
        if payload_len > MAX_RECORD_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "journal record exceeds size limit",
            ));
        }
        if self.poisoned {
            return Err(io::Error::other(
                "journal is unusable after an append rollback failure",
            ));
        }
        let sequence = self.next_sequence;
        let next_sequence = sequence.checked_add(1).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "journal sequence exhausted")
        })?;
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(u128::from(u64::MAX)) as u64;
        let mut payload = Vec::with_capacity(payload_len);
        payload.extend_from_slice(&sequence.to_be_bytes());
        payload.extend_from_slice(&timestamp.to_be_bytes());
        payload.extend_from_slice(&event_len.to_be_bytes());
        payload.extend_from_slice(event_bytes);
        payload.extend_from_slice(&detail_len.to_be_bytes());
        payload.extend_from_slice(detail_bytes);
        let frame_len = u32::try_from(payload.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "journal record too large"))?;
        let offset = self.file.seek(SeekFrom::End(0))?;
        let mut frame = Vec::with_capacity(4 + payload.len());
        frame.extend_from_slice(&frame_len.to_be_bytes());
        frame.extend_from_slice(&payload);
        if let Err(error) = self
            .file
            .write_all(&frame)
            .and_then(|()| self.file.sync_data())
        {
            return Err(self.rollback_failed_append(offset, error));
        }
        self.next_sequence = next_sequence;
        Ok(sequence)
    }

    fn rollback_failed_append(&mut self, offset: u64, cause: io::Error) -> io::Error {
        let rollback = self
            .file
            .set_len(offset)
            .and_then(|()| self.file.seek(SeekFrom::Start(offset)).map(|_| ()))
            .and_then(|()| self.file.sync_data());
        match rollback {
            Ok(()) => cause,
            Err(rollback_error) => {
                self.poisoned = true;
                io::Error::other(format!(
                    "journal append failed ({cause}); rollback also failed ({rollback_error})"
                ))
            }
        }
    }

    /// Read every record, rejecting corrupt or truncated frames.
    pub fn read_all(path: impl AsRef<Path>) -> io::Result<Vec<JournalRecord>> {
        let mut file = File::open(path)?;
        read_records_from(&mut file)
    }
}

fn read_records_from(file: &mut File) -> io::Result<Vec<JournalRecord>> {
    let mut records = Vec::new();
    scan_records_from(file, |record| {
        records.push(record);
        Ok(())
    })?;
    Ok(records)
}

fn read_last_sequence_from(file: &mut File) -> io::Result<Option<u64>> {
    let mut last_sequence = None;
    scan_records_from(file, |record| {
        last_sequence = Some(record.sequence);
        Ok(())
    })?;
    Ok(last_sequence)
}

fn scan_records_from(
    file: &mut File,
    mut consume: impl FnMut(JournalRecord) -> io::Result<()>,
) -> io::Result<()> {
    file.seek(SeekFrom::Start(0))?;
    let mut magic = [0u8; 8];
    file.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unrecognized INTIUM journal header",
        ));
    }
    let mut previous_sequence = None;
    loop {
        let mut length_bytes = [0u8; 4];
        match file.read(&mut length_bytes[..1])? {
            0 => break,
            1 => file.read_exact(&mut length_bytes[1..])?,
            _ => unreachable!("a one-byte read cannot exceed one byte"),
        }
        let length = u32::from_be_bytes(length_bytes) as usize;
        if !(22..=MAX_RECORD_SIZE).contains(&length) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid journal frame length",
            ));
        }
        let mut payload = vec![0u8; length];
        file.read_exact(&mut payload)?;
        let record = decode_record(&payload)?;
        let expected_sequence = previous_sequence.map_or(Some(1), |previous: u64| {
            previous.checked_add(1)
        });
        if expected_sequence != Some(record.sequence) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "journal sequence is not contiguous",
            ));
        }
        previous_sequence = Some(record.sequence);
        consume(record)?;
    }
    Ok(())
}

fn decode_record(payload: &[u8]) -> io::Result<JournalRecord> {
    let mut cursor = 0usize;
    let sequence = take_u64(payload, &mut cursor)?;
    let unix_time_ms = take_u64(payload, &mut cursor)?;
    let event_len = take_u16(payload, &mut cursor)? as usize;
    let event = take_string(payload, &mut cursor, event_len)?;
    let detail_len = take_u32(payload, &mut cursor)? as usize;
    let detail = take_string(payload, &mut cursor, detail_len)?;
    if cursor != payload.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "trailing bytes in journal record",
        ));
    }
    Ok(JournalRecord {
        sequence,
        unix_time_ms,
        event,
        detail,
    })
}

fn take_u16(bytes: &[u8], cursor: &mut usize) -> io::Result<u16> {
    let end = (*cursor).checked_add(2).ok_or_else(invalid_record)?;
    let slice = bytes.get(*cursor..end).ok_or_else(invalid_record)?;
    *cursor = end;
    Ok(u16::from_be_bytes([slice[0], slice[1]]))
}
fn take_u32(bytes: &[u8], cursor: &mut usize) -> io::Result<u32> {
    let end = (*cursor).checked_add(4).ok_or_else(invalid_record)?;
    let slice = bytes.get(*cursor..end).ok_or_else(invalid_record)?;
    *cursor = end;
    Ok(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
}
fn take_u64(bytes: &[u8], cursor: &mut usize) -> io::Result<u64> {
    let end = (*cursor).checked_add(8).ok_or_else(invalid_record)?;
    let slice = bytes.get(*cursor..end).ok_or_else(invalid_record)?;
    *cursor = end;
    Ok(u64::from_be_bytes([
        slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
    ]))
}
fn take_string(bytes: &[u8], cursor: &mut usize, length: usize) -> io::Result<String> {
    let end = (*cursor).checked_add(length).ok_or_else(invalid_record)?;
    let slice = bytes.get(*cursor..end).ok_or_else(invalid_record)?;
    *cursor = end;
    String::from_utf8(slice.to_vec())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}
fn invalid_record() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "truncated journal record")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn temporary_path() -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!("intium-journal-{}-{nonce}.bin", std::process::id()))
    }

    #[test]
    fn appends_and_recovers_sequence() {
        let path = temporary_path();
        {
            let mut journal = Journal::open(&path).expect("open journal");
            assert_eq!(
                journal
                    .append("unit.started", "demo.service")
                    .expect("append"),
                1
            );
            assert_eq!(
                journal
                    .append("unit.stopped", "demo.service")
                    .expect("append"),
                2
            );
        }
        let records = Journal::read_all(&path).expect("read records");
        assert_eq!(records.len(), 2);
        assert_eq!(records[1].sequence, 2);
        assert_eq!(records[1].event, "unit.stopped");
        let mut reopened = Journal::open(&path).expect("reopen");
        assert_eq!(
            reopened
                .append("again", "ok")
                .expect("append after recovery"),
            3
        );
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn rejects_non_contiguous_sequences() {
        let path = temporary_path();
        {
            let mut journal = Journal::open(&path).expect("open journal");
            journal.append("first", "one").expect("first append");
            journal.append("second", "two").expect("second append");
        }

        let mut file = OpenOptions::new()
            .write(true)
            .open(&path)
            .expect("open journal for corruption");
        // Header (8), first frame (4 + 8 + 8 + 2 + 5 + 4 + 3), second
        // frame header (4), then the second record's sequence field.
        file.seek(SeekFrom::Start(46))
            .expect("seek to second sequence");
        file.write_all(&9u64.to_be_bytes())
            .expect("corrupt sequence");
        file.sync_all().expect("sync corruption");

        assert_eq!(
            Journal::read_all(&path)
                .expect_err("non-contiguous sequence is rejected")
                .kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            Journal::open(&path)
                .err()
                .expect("open rejects non-contiguous sequence")
                .kind(),
            io::ErrorKind::InvalidData
        );
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn rejects_truncated_record_payload() {
        let path = temporary_path();
        let mut bytes = MAGIC.to_vec();
        bytes.extend_from_slice(&22u32.to_be_bytes());
        bytes.extend_from_slice(&[0, 1, 2]);
        std::fs::write(&path, bytes).expect("write truncated journal");

        assert_eq!(
            Journal::read_all(&path)
                .expect_err("truncated record is rejected")
                .kind(),
            io::ErrorKind::UnexpectedEof
        );
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn rejects_corrupt_header() {
        let path = temporary_path();
        std::fs::write(&path, b"not-a-journal").expect("write corrupt file");
        assert_eq!(
            Journal::open(&path).expect_err("bad header").kind(),
            io::ErrorKind::InvalidData
        );
        let _ = std::fs::remove_file(path);
    }
}
