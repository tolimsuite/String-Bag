use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use connectx::data::{
    Coalesced, Coalescer, Compression, TtlCache, compress, compress_if_smaller, decompress,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompressionReport {
    pub algo: Compression,
    pub algo_name: String,
    pub accept_encoding: String,
    pub input_len: usize,
    pub compressed_len: usize,
    pub decompressed_len: usize,
    pub ratio: f64,
    pub roundtrip_ok: bool,
    pub compressed_if_smaller_len: Option<usize>,
    pub smaller_roundtrip_ok: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoalesceReport {
    pub workers: usize,
    pub executions: usize,
    pub shared_count: usize,
    pub leader_count: usize,
    pub all_values_match: bool,
    pub in_flight_after: usize,
    pub sequential_shared: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheReport {
    pub capacity: usize,
    pub default_ttl_ms: u64,
    pub hit_value: Option<String>,
    pub missing_value: Option<String>,
    pub len_after_puts: usize,
    pub expired_value: Option<String>,
    pub purged: usize,
    pub len_after_purge: usize,
    pub remove_returns: Option<String>,
    pub inserted_at_present: bool,
    pub is_empty_after_clear: bool,
    pub zero_ttl_len: usize,
    pub zero_capacity_len: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataSelfTest {
    pub compression: CompressionReport,
    pub coalesce: CoalesceReport,
    pub cache: CacheReport,
    pub ready: bool,
}

pub fn parse_compression(algo: &str) -> Result<Compression, String> {
    Compression::from_content_encoding(algo)
        .ok_or_else(|| format!("不支持的压缩算法 `{algo}`（可选 gzip / deflate）"))
}

pub fn data_compress_impl(
    data: &[u8],
    algo: Compression,
    level: u32,
    min_size: usize,
) -> Result<CompressionReport, String> {
    let compressed = compress(data, algo, level).map_err(|e| e.to_string())?;
    let decompressed = decompress(&compressed, algo).map_err(|e| e.to_string())?;
    let roundtrip_ok = decompressed == data;
    let smaller = compress_if_smaller(data, algo, level, min_size).map_err(|e| e.to_string())?;
    let compressed_if_smaller_len = smaller.as_ref().map(Vec::len);
    let smaller_roundtrip_ok = match &smaller {
        Some(bytes) => Some(decompress(bytes, algo).map_err(|e| e.to_string())? == data),
        None => None,
    };
    let ratio = if data.is_empty() {
        0.0
    } else {
        compressed.len() as f64 / data.len() as f64
    };
    Ok(CompressionReport {
        algo,
        algo_name: algo.as_str().to_string(),
        accept_encoding: Compression::accept_encoding_value().to_string(),
        input_len: data.len(),
        compressed_len: compressed.len(),
        decompressed_len: decompressed.len(),
        ratio,
        roundtrip_ok,
        compressed_if_smaller_len,
        smaller_roundtrip_ok,
    })
}

pub fn data_coalesce_demo_impl(workers: usize) -> Result<CoalesceReport, String> {
    if workers == 0 || workers > 32 {
        return Err("workers 必须在 1..=32 范围内".into());
    }
    let coalescer: Arc<Coalescer<String, String>> = Arc::new(Coalescer::new());
    let executions = Arc::new(AtomicUsize::new(0));
    let barrier = Arc::new(Barrier::new(workers));
    let mut handles = Vec::with_capacity(workers);
    for _ in 0..workers {
        let coalescer = Arc::clone(&coalescer);
        let executions = Arc::clone(&executions);
        let barrier = Arc::clone(&barrier);
        handles.push(thread::spawn(
            move || -> Result<Coalesced<String>, String> {
                barrier.wait();
                coalescer
                    .execute("shared-key".to_string(), || {
                        executions.fetch_add(1, Ordering::SeqCst);
                        thread::sleep(Duration::from_millis(120));
                        Ok("shared-value".to_string())
                    })
                    .map_err(|e| e.to_string())
            },
        ));
    }
    let mut values = Vec::with_capacity(workers);
    let mut shared_count = 0usize;
    let mut leader_count = 0usize;
    for handle in handles {
        let out = handle
            .join()
            .map_err(|_| "合并演示线程异常退出".to_string())??;
        if out.shared {
            shared_count += 1;
        } else {
            leader_count += 1;
        }
        values.push(out.value);
    }
    let execution_count = executions.load(Ordering::SeqCst);
    let all_values_match = values.iter().all(|v| v == "shared-value");
    let in_flight_after = coalescer.in_flight();
    let sequential = coalescer
        .execute("shared-key".to_string(), || Ok("shared-value".to_string()))
        .map_err(|e| e.to_string())?;

    Ok(CoalesceReport {
        workers,
        executions: execution_count,
        shared_count,
        leader_count,
        all_values_match,
        in_flight_after,
        sequential_shared: sequential.shared,
    })
}

pub fn data_cache_demo_impl(capacity: usize, ttl_ms: u64) -> Result<CacheReport, String> {
    if ttl_ms == 0 {
        return Err("ttl_ms 必须大于 0".into());
    }
    let ttl = Duration::from_millis(ttl_ms);
    let cache: TtlCache<String, String> = TtlCache::new(capacity, ttl);
    let capacity = cache.capacity();
    let default_ttl_ms = cache.default_ttl().as_millis() as u64;

    cache.put("a".to_string(), "alpha".to_string());
    cache.put_with_ttl(
        "b".to_string(),
        "beta".to_string(),
        Duration::from_millis(10),
    );
    let hit_value = cache.get(&"a".to_string());
    let missing_value = cache.get(&"missing".to_string());
    let len_after_puts = cache.len();

    let wait_ms = ttl_ms.max(10) + 25;
    thread::sleep(Duration::from_millis(wait_ms));
    let expired_value = cache.get(&"b".to_string());
    let purged = cache.purge_expired();
    let len_after_purge = cache.len();

    cache.put("c".to_string(), "gamma".to_string());
    cache.put("d".to_string(), "delta".to_string());
    let remove_returns = cache.remove(&"c".to_string());
    let inserted_at_present = cache.inserted_at(&"d".to_string()).is_some();
    cache.clear();
    let is_empty_after_clear = cache.is_empty();

    let zero_ttl: TtlCache<&str, u32> = TtlCache::new(4, Duration::from_secs(1));
    zero_ttl.put_with_ttl("a", 1, Duration::ZERO);
    let zero_ttl_len = zero_ttl.len();

    let zero_capacity: TtlCache<&str, u32> = TtlCache::new(0, Duration::from_secs(1));
    zero_capacity.put("a", 1);
    let zero_capacity_len = zero_capacity.len();

    Ok(CacheReport {
        capacity,
        default_ttl_ms,
        hit_value,
        missing_value,
        len_after_puts,
        expired_value,
        purged,
        len_after_purge,
        remove_returns,
        inserted_at_present,
        is_empty_after_clear,
        zero_ttl_len,
        zero_capacity_len,
    })
}

pub fn data_self_test_impl() -> Result<DataSelfTest, String> {
    let payload = b"string-bag compression payload ".repeat(40);
    let compression = data_compress_impl(&payload, Compression::Gzip, 6, 64)?;
    let coalesce = data_coalesce_demo_impl(4)?;
    let cache = data_cache_demo_impl(4, 30)?;
    let ready = compression.roundtrip_ok
        && compression.compressed_len < compression.input_len
        && compression.smaller_roundtrip_ok == Some(true)
        && coalesce.executions == 1
        && coalesce.shared_count == coalesce.workers - 1
        && coalesce.in_flight_after == 0
        && !coalesce.sequential_shared
        && cache.expired_value.is_none()
        && cache.purged >= 1
        && cache.is_empty_after_clear;
    Ok(DataSelfTest {
        compression,
        coalesce,
        cache,
        ready,
    })
}

#[tauri::command]
pub fn data_compress(
    data: String,
    algo: Option<String>,
    level: Option<u32>,
    min_size: Option<usize>,
) -> Result<CompressionReport, String> {
    let algorithm = match algo.as_deref() {
        Some(name) => parse_compression(name)?,
        None => Compression::Gzip,
    };
    data_compress_impl(
        data.as_bytes(),
        algorithm,
        level.unwrap_or(6),
        min_size.unwrap_or(64),
    )
}

#[tauri::command]
pub fn data_coalesce_demo(workers: Option<usize>) -> Result<CoalesceReport, String> {
    data_coalesce_demo_impl(workers.unwrap_or(6))
}

#[tauri::command]
pub fn data_cache_demo(
    capacity: Option<usize>,
    ttl_ms: Option<u64>,
) -> Result<CacheReport, String> {
    data_cache_demo_impl(capacity.unwrap_or(4), ttl_ms.unwrap_or(40))
}

#[tauri::command]
pub fn data_self_test() -> Result<DataSelfTest, String> {
    data_self_test_impl()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compress_roundtrips_and_reports_size() {
        let payload = b"hello string-bag ".repeat(100);
        let report = data_compress_impl(&payload, Compression::Gzip, 6, 64).unwrap();
        assert_eq!(report.algo, Compression::Gzip);
        assert_eq!(report.algo_name, "gzip");
        assert_eq!(report.accept_encoding, "gzip, deflate");
        assert_eq!(report.input_len, payload.len());
        assert_eq!(report.decompressed_len, payload.len());
        assert!(report.roundtrip_ok);
        assert!(report.compressed_len < report.input_len);
        assert!(report.ratio < 1.0);
        assert!(report.compressed_if_smaller_len.is_some());
        assert_eq!(report.smaller_roundtrip_ok, Some(true));
        assert!(serde_json::to_value(&report).is_ok());

        let deflate = data_compress_impl(&payload, Compression::Deflate, 6, 64).unwrap();
        assert_eq!(deflate.algo, Compression::Deflate);
        assert_eq!(deflate.algo_name, "deflate");
        assert!(deflate.roundtrip_ok);

        let skipped = data_compress_impl(b"short", Compression::Gzip, 6, 100).unwrap();
        assert_eq!(skipped.compressed_if_smaller_len, None);
        assert_eq!(skipped.smaller_roundtrip_ok, None);
    }

    #[test]
    fn compression_algo_parser_accepts_aliases_and_rejects_unknown() {
        assert_eq!(parse_compression("GZIP").unwrap(), Compression::Gzip);
        assert_eq!(parse_compression("x-gzip").unwrap(), Compression::Gzip);
        assert_eq!(
            parse_compression(" deflate ").unwrap(),
            Compression::Deflate
        );
        assert!(parse_compression("br").is_err());
        let report = data_compress("abc".repeat(50), Some("gzip".into()), None, None).unwrap();
        assert!(report.roundtrip_ok);
    }

    #[test]
    fn coalesce_demo_runs_once_for_concurrent_callers() {
        let report = data_coalesce_demo_impl(4).unwrap();
        assert_eq!(report.workers, 4);
        assert_eq!(report.executions, 1);
        assert_eq!(report.shared_count, 3);
        assert_eq!(report.leader_count, 1);
        assert!(report.all_values_match);
        assert_eq!(report.in_flight_after, 0);
        assert!(!report.sequential_shared);
        assert!(serde_json::to_value(&report).is_ok());
        assert!(data_coalesce_demo_impl(0).is_err());
    }

    #[test]
    fn cache_demo_hits_expires_purges_and_clears() {
        let report = data_cache_demo_impl(4, 30).unwrap();
        assert_eq!(report.capacity, 4);
        assert_eq!(report.default_ttl_ms, 30);
        assert_eq!(report.hit_value.as_deref(), Some("alpha"));
        assert_eq!(report.missing_value, None);
        assert_eq!(report.len_after_puts, 2);
        assert_eq!(report.expired_value, None);
        assert_eq!(report.purged, 1);
        assert_eq!(report.len_after_purge, 0);
        assert_eq!(report.remove_returns.as_deref(), Some("gamma"));
        assert!(report.inserted_at_present);
        assert!(report.is_empty_after_clear);
        assert_eq!(report.zero_ttl_len, 0);
        assert_eq!(report.zero_capacity_len, 0);
        assert!(serde_json::to_value(&report).is_ok());
        assert!(data_cache_demo_impl(4, 0).is_err());
    }

    #[test]
    fn data_self_test_passes() {
        let report = data_self_test_impl().unwrap();
        assert!(report.ready);
        assert!(report.compression.roundtrip_ok);
        assert_eq!(report.coalesce.executions, 1);
        assert!(serde_json::to_value(&report).is_ok());
    }
}
