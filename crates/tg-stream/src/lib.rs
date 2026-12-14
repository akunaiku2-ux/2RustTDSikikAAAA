//! Turns an HTTP `Range` request into concrete storage reads (F3).
//!
//! The streaming server (F4) will serve a file from the local plaintext cache.
//! This crate is the pure decision layer in front of it: given a manifest and
//! an optional `Range` header, it produces the HTTP status, `Content-Range`,
//! `Content-Length` and the exact list of chunks to read and the byte slice of
//! each to send.
//!
//! ```text
//! Range: bytes=1000-1999
//!     │
//!     ▼
//! ResponsePlan { status: 206, content_length: 1000, ... }
//!     │
//!     ▼
//! ChunkRead { part 0, chunk 1, read 524288..1048576, send 1000..1999 }
//! ```
//!
//! Reads are whole chunks because chunks are the storage unit; the send range
//! is the intersection with the request, so a player can seek without the
//! server buffering a whole part.

#![forbid(unsafe_code)]

use tg_chunk::{Manifest, PartSpec, MTPROTO_CHUNK_SIZE};
use tg_core_types::{select_range, unsatisfiable_content_range, RangeSelection};

/// HTTP `200 OK`.
pub const STATUS_OK: u16 = 200;
/// HTTP `206 Partial Content`.
pub const STATUS_PARTIAL: u16 = 206;
/// HTTP `416 Range Not Satisfiable`.
pub const STATUS_RANGE_NOT_SATISFIABLE: u16 = 416;

/// One chunk to read, and the slice of it to send.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkRead {
    /// Part index.
    pub part_index: u32,
    /// Chunk index inside the part.
    pub chunk_index: u32,
    /// First byte of the chunk in the file, inclusive.
    pub read_start: u64,
    /// Last byte of the chunk in the file, exclusive.
    pub read_end: u64,
    /// First byte to send, inclusive.
    pub send_start: u64,
    /// Last byte to send, exclusive.
    pub send_end: u64,
}

impl ChunkRead {
    /// Number of bytes to send.
    pub const fn send_len(&self) -> u64 {
        self.send_end - self.send_start
    }

    /// Number of bytes to read from storage.
    pub const fn read_len(&self) -> u64 {
        self.read_end - self.read_start
    }
}

/// The complete plan for one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResponsePlan {
    /// HTTP status code.
    pub status: u16,
    /// `Content-Length`.
    pub content_length: u64,
    /// `Content-Range`, present for `206` and `416`.
    pub content_range: Option<String>,
    /// Chunks to read, in file order.
    pub reads: Vec<ChunkRead>,
}

/// Plans the response for a `Range` header against a manifest.
pub fn plan_response(manifest: &Manifest, range_header: Option<&str>) -> ResponsePlan {
    let size = manifest.size;
    if size == 0 {
        // An empty file has no bytes to range over; a header is unsatisfiable
        // and no header is a plain 200 with zero length.
        return match select_range(range_header, size) {
            RangeSelection::Unsatisfiable => ResponsePlan {
                status: STATUS_RANGE_NOT_SATISFIABLE,
                content_length: 0,
                content_range: Some(unsatisfiable_content_range(size)),
                reads: Vec::new(),
            },
            _ => ResponsePlan {
                status: STATUS_OK,
                content_length: 0,
                content_range: None,
                reads: Vec::new(),
            },
        };
    }
    match select_range(range_header, size) {
        RangeSelection::Full => ResponsePlan {
            status: STATUS_OK,
            content_length: size,
            content_range: None,
            reads: reads_for_range(manifest, 0, size - 1),
        },
        RangeSelection::Partial { start, end } => ResponsePlan {
            status: STATUS_PARTIAL,
            content_length: end - start + 1,
            content_range: Some(format!("bytes {start}-{end}/{size}")),
            reads: reads_for_range(manifest, start, end),
        },
        RangeSelection::Unsatisfiable => ResponsePlan {
            status: STATUS_RANGE_NOT_SATISFIABLE,
            content_length: 0,
            content_range: Some(unsatisfiable_content_range(size)),
            reads: Vec::new(),
        },
    }
}

/// Plans the chunk reads that cover the inclusive byte range `[start, end]`.
///
/// Only the parts the range touches are walked, and each returned read covers
/// the intersection of one chunk with the range.
pub fn reads_for_range(manifest: &Manifest, start: u64, end: u64) -> Vec<ChunkRead> {
    if manifest.parts.is_empty() || start > end {
        return Vec::new();
    }
    let last_part = manifest.parts.len() as u64 - 1;
    let first_part = (start / manifest.part_size).min(last_part);
    let last_part = (end / manifest.part_size).min(last_part);

    let mut reads = Vec::new();
    for part_index in first_part..=last_part {
        let part = &manifest.parts[part_index as usize];
        let spec = PartSpec {
            index: part.index,
            start: part_index * manifest.part_size,
            end: part_index * manifest.part_size + part.size,
        };
        let chunks = match tg_chunk::plan_chunks(&spec) {
            Ok(chunks) => chunks,
            Err(_) => continue,
        };
        for chunk in chunks {
            if chunk.end <= start || chunk.start > end {
                continue;
            }
            reads.push(ChunkRead {
                part_index: chunk.part_index,
                chunk_index: chunk.chunk_index,
                read_start: chunk.start,
                read_end: chunk.end,
                send_start: chunk.start.max(start),
                send_end: chunk.end.min(end + 1),
            });
        }
    }
    reads
}

/// Whether a plan needs no storage read at all.
pub fn is_empty_plan(plan: &ResponsePlan) -> bool {
    plan.reads.is_empty()
}

const _: () = assert!(
    MTPROTO_CHUNK_SIZE <= 512 * 1024,
    "chunk size must stay within Telegram's 512 KiB limit",
);

#[cfg(test)]
mod tests {
    use super::*;
    use tg_chunk::Manifest;

    fn manifest(size: u64, parts: usize) -> Manifest {
        let hashes: Vec<String> = (0..parts).map(|i| format!("{i:064x}")).collect();
        Manifest::new("f.bin", size, &hashes, &"a".repeat(64)).unwrap()
    }

    #[test]
    fn no_header_serves_the_whole_file() {
        let manifest = manifest(MTPROTO_CHUNK_SIZE * 2 + 10, 1);
        let plan = plan_response(&manifest, None);
        assert_eq!(plan.status, STATUS_OK);
        assert_eq!(plan.content_length, manifest.size);
        assert_eq!(plan.content_range, None);
        let sent: u64 = plan.reads.iter().map(ChunkRead::send_len).sum();
        assert_eq!(sent, manifest.size);
        assert_eq!(plan.reads[0].read_start, 0);
        assert_eq!(plan.reads.last().unwrap().read_end, manifest.size);
    }

    #[test]
    fn a_range_inside_one_chunk_reads_the_whole_chunk() {
        let manifest = manifest(MTPROTO_CHUNK_SIZE * 3, 1);
        let plan = plan_response(&manifest, Some("bytes=1000-1999"));
        assert_eq!(plan.status, STATUS_PARTIAL);
        assert_eq!(plan.content_length, 1000);
        assert_eq!(
            plan.content_range.as_deref(),
            Some(format!("bytes 1000-1999/{}", manifest.size).as_str())
        );
        assert_eq!(plan.reads.len(), 1);
        let read = plan.reads[0];
        assert_eq!(read.part_index, 0);
        assert_eq!(read.chunk_index, 0);
        assert_eq!(read.read_start, 0);
        assert_eq!(read.read_end, MTPROTO_CHUNK_SIZE);
        assert_eq!(read.send_start, 1000);
        assert_eq!(read.send_end, 2000);
        assert_eq!(read.send_len(), 1000);
    }

    #[test]
    fn a_range_spanning_chunks_sends_only_the_intersection() {
        let manifest = manifest(MTPROTO_CHUNK_SIZE * 3, 1);
        let start = MTPROTO_CHUNK_SIZE - 100;
        let end = MTPROTO_CHUNK_SIZE + 100;
        let plan = plan_response(&manifest, Some(&format!("bytes={start}-{end}")));
        assert_eq!(plan.status, STATUS_PARTIAL);
        assert_eq!(plan.content_length, 201);
        assert_eq!(plan.reads.len(), 2);
        assert_eq!(plan.reads[0].send_start, start);
        assert_eq!(plan.reads[0].send_end, MTPROTO_CHUNK_SIZE);
        assert_eq!(plan.reads[1].send_start, MTPROTO_CHUNK_SIZE);
        assert_eq!(plan.reads[1].send_end, end + 1);
        assert_eq!(plan.reads[0].read_end, MTPROTO_CHUNK_SIZE);
        assert_eq!(plan.reads[1].read_start, MTPROTO_CHUNK_SIZE);
    }

    #[test]
    fn an_open_ended_range_runs_to_the_end() {
        let size = MTPROTO_CHUNK_SIZE * 2 + 5;
        let manifest = manifest(size, 1);
        let plan = plan_response(&manifest, Some("bytes=10-"));
        assert_eq!(plan.status, STATUS_PARTIAL);
        assert_eq!(plan.content_length, size - 10);
        assert_eq!(plan.reads.first().unwrap().send_start, 10);
        assert_eq!(plan.reads.last().unwrap().send_end, size);
    }

    #[test]
    fn a_suffix_range_starts_at_size_minus_n() {
        let size = MTPROTO_CHUNK_SIZE * 2 + 5;
        let manifest = manifest(size, 1);
        let plan = plan_response(&manifest, Some("bytes=-100"));
        assert_eq!(plan.status, STATUS_PARTIAL);
        assert_eq!(plan.content_length, 100);
        // The suffix starts inside the second chunk and ends at the last byte.
        assert_eq!(plan.reads.len(), 2);
        assert_eq!(plan.reads[0].send_start, size - 100);
        assert_eq!(plan.reads.last().unwrap().send_end, size);
    }

    #[test]
    fn a_suffix_longer_than_the_file_serves_everything() {
        let size = 500;
        let manifest = manifest(size, 1);
        let plan = plan_response(&manifest, Some("bytes=-1000"));
        assert_eq!(plan.status, STATUS_PARTIAL);
        assert_eq!(plan.content_length, size);
        assert_eq!(plan.reads.len(), 1);
    }

    #[test]
    fn an_unsatisfiable_range_is_416() {
        let manifest = manifest(1000, 1);
        let plan = plan_response(&manifest, Some("bytes=5000-6000"));
        assert_eq!(plan.status, STATUS_RANGE_NOT_SATISFIABLE);
        assert_eq!(plan.content_length, 0);
        assert_eq!(plan.content_range.as_deref(), Some("bytes */1000"));
        assert!(plan.reads.is_empty());
        assert!(is_empty_plan(&plan));
    }

    #[test]
    fn a_reversed_range_is_416() {
        let manifest = manifest(1000, 1);
        let plan = plan_response(&manifest, Some("bytes=900-100"));
        assert_eq!(plan.status, STATUS_RANGE_NOT_SATISFIABLE);
    }

    #[test]
    fn a_zero_suffix_is_416() {
        let manifest = manifest(1000, 1);
        let plan = plan_response(&manifest, Some("bytes=-0"));
        assert_eq!(plan.status, STATUS_RANGE_NOT_SATISFIABLE);
    }

    #[test]
    fn a_malformed_header_falls_back_to_200() {
        let manifest = manifest(1000, 1);
        let plan = plan_response(&manifest, Some("nonsense"));
        assert_eq!(plan.status, STATUS_OK);
        assert_eq!(plan.content_length, 1000);
    }

    #[test]
    fn a_multipart_header_falls_back_to_200() {
        let manifest = manifest(1000, 1);
        let plan = plan_response(&manifest, Some("bytes=0-1,3-4"));
        assert_eq!(plan.status, STATUS_OK);
    }

    #[test]
    fn an_empty_file_is_200_without_a_header() {
        let manifest = manifest(0, 1);
        let plan = plan_response(&manifest, None);
        assert_eq!(plan.status, STATUS_OK);
        assert_eq!(plan.content_length, 0);
        assert!(plan.reads.is_empty());
    }

    #[test]
    fn an_empty_file_is_416_with_a_header() {
        let manifest = manifest(0, 1);
        let plan = plan_response(&manifest, Some("bytes=0-"));
        assert_eq!(plan.status, STATUS_RANGE_NOT_SATISFIABLE);
        assert_eq!(plan.content_range.as_deref(), Some("bytes */0"));
    }

    #[test]
    fn reads_stay_inside_one_part() {
        let part_size = tg_core_types::ByteSize::MAX_PART;
        let size = part_size * 2 + 10;
        let manifest = manifest(size, 3);
        let plan = plan_response(&manifest, Some("bytes=0-10"));
        assert_eq!(plan.status, STATUS_PARTIAL);
        assert!(plan.reads.iter().all(|r| r.part_index == 0));

        let start = part_size + 5;
        let plan = plan_response(&manifest, Some(&format!("bytes={start}-")));
        assert_eq!(plan.status, STATUS_PARTIAL);
        // Part 0 is untouched; the range runs from part 1 into the short part 2.
        assert!(plan.reads.iter().all(|r| r.part_index >= 1));
        assert_eq!(plan.reads.first().unwrap().part_index, 1);
        assert_eq!(plan.reads.last().unwrap().part_index, 2);
        let last_part_reads = plan.reads.iter().filter(|r| r.part_index == 2).count();
        assert_eq!(last_part_reads, 1);
    }

    #[test]
    fn the_last_part_is_addressable() {
        let part_size = tg_core_types::ByteSize::MAX_PART;
        let size = part_size + 7;
        let manifest = manifest(size, 2);
        let plan = plan_response(&manifest, Some(&format!("bytes={}-", part_size)));
        assert_eq!(plan.status, STATUS_PARTIAL);
        assert_eq!(plan.content_length, 7);
        assert!(plan.reads.iter().all(|r| r.part_index == 1));
        assert_eq!(plan.reads[0].read_start, part_size);
        assert_eq!(plan.reads[0].read_end, size);
    }

    #[test]
    fn reads_are_ordered_and_non_overlapping() {
        let manifest = manifest(MTPROTO_CHUNK_SIZE * 4, 1);
        let plan = plan_response(&manifest, Some("bytes=10-"));
        for pair in plan.reads.windows(2) {
            assert!(pair[0].read_end <= pair[1].read_start);
            assert!(pair[0].send_end <= pair[1].send_start);
        }
    }

    #[test]
    fn reads_cover_exactly_the_requested_range() {
        let manifest = manifest(MTPROTO_CHUNK_SIZE * 4, 1);
        let start = 123;
        let end = MTPROTO_CHUNK_SIZE * 2 + 456;
        let plan = plan_response(&manifest, Some(&format!("bytes={start}-{end}")));
        assert_eq!(plan.reads[0].send_start, start);
        assert_eq!(plan.reads.last().unwrap().send_end, end + 1);
        let sent: u64 = plan.reads.iter().map(ChunkRead::send_len).sum();
        assert_eq!(sent, plan.content_length);
    }

    #[test]
    fn an_empty_range_request_yields_no_reads() {
        let manifest = manifest(1000, 1);
        assert!(reads_for_range(&manifest, 5, 4).is_empty());
        assert!(reads_for_range(&manifest, 0, 0).len() == 1);
    }
}
