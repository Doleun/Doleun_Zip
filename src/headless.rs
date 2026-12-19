use std::collections::{BTreeMap, HashSet};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use interprocess::local_socket::{
    GenericNamespaced, ListenerNonblockingMode, ListenerOptions, Stream, prelude::*,
};

use crate::archive::{self, CompressOptions, CompressionLevel, Event, ZipTask};
use crate::util::unique_zip_destination;

const COALESCE_SOCKET: &str = "doleun_zip-compress-now-v1";
const EXTRACT_SOCKET: &str = "doleun_zip-extract-v1";
const COALESCE_QUIET: Duration = Duration::from_millis(600);
const COALESCE_MAX: Duration = Duration::from_secs(8);
const COALESCE_RETRY: Duration = Duration::from_millis(25);
const COALESCE_TRIES: usize = 120;

#[derive(Debug, Clone)]
pub struct BatchItem {
    pub paths: Vec<PathBuf>,
    pub destination: PathBuf,
}

pub fn compress_now(paths: Vec<PathBuf>) -> Result<usize, String> {
    match collect_paths(paths)? {
        Some(paths) => compress_batch(paths),
        None => Ok(0),
    }
}

/// 우클릭 "여기에 풀기"도 여러 프로세스가 보낸 경로를 모아 하나의 상태창에서 순서대로 푼다.
pub fn collect_extract_paths(paths: Vec<PathBuf>) -> Result<Option<Vec<PathBuf>>, String> {
    let paths = dedupe_existing(paths);
    if paths.is_empty() {
        return Err("풀 압축 파일을 찾지 못했습니다.".to_string());
    }

    coalesce(EXTRACT_SOCKET, paths)
}

/// 여러 프로세스가 보낸 경로를 모은다. 이미 다른 프로세스가 모으는 중이면 `None`.
pub fn collect_paths(paths: Vec<PathBuf>) -> Result<Option<Vec<PathBuf>>, String> {
    let paths = dedupe_existing(paths);
    if paths.is_empty() {
        return Err("압축할 항목을 찾지 못했습니다.".to_string());
    }

    coalesce(COALESCE_SOCKET, paths)
}

/// 탐색기는 다중 선택 시 파일마다 프로세스를 하나씩 띄운다.
/// 먼저 뜬 프로세스가 잠깐 기다리며 나머지 경로를 모아 하나의 ZIP으로 묶는다.
fn coalesce(socket: &str, paths: Vec<PathBuf>) -> Result<Option<Vec<PathBuf>>, String> {
    let name = socket
        .to_ns_name::<GenericNamespaced>()
        .map_err(|_| "작업을 준비하지 못했습니다.".to_string())?;

    for _ in 0..COALESCE_TRIES {
        if let Ok(stream) = Stream::connect(name.clone()) {
            if forward(stream, &paths) {
                return Ok(None);
            }
        }

        match ListenerOptions::new().name(name.clone()).create_sync() {
            Ok(listener) => return collect(listener, paths).map(Some),
            Err(error) if is_socket_contention(&error) => {
                thread::sleep(COALESCE_RETRY);
            }
            Err(_) => {
                return Err("작업 창을 열지 못했습니다. 잠시 후 다시 시도해 주세요.".to_string());
            }
        }
    }

    Ok(Some(paths))
}

fn is_socket_contention(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::AddrInUse | io::ErrorKind::PermissionDenied
    )
}

fn forward(stream: Stream, paths: &[PathBuf]) -> bool {
    let Ok(text) = serde_json::to_string(paths) else {
        return false;
    };

    let mut stream = stream;
    if stream.write_all(text.as_bytes()).is_err() || stream.write_all(b"\n").is_err() {
        return false;
    }

    let mut reader = BufReader::new(stream);
    let mut answer = String::new();
    reader.read_line(&mut answer).is_ok() && answer.trim() == "ok"
}

fn collect(
    listener: LocalSocketListener,
    mut paths: Vec<PathBuf>,
) -> Result<Vec<PathBuf>, String> {
    listener
        .set_nonblocking(ListenerNonblockingMode::Accept)
        .map_err(|_| "작업을 준비하지 못했습니다.".to_string())?;
    let stop = Arc::new(AtomicBool::new(false));
    let stop_flag = stop.clone();
    let (tx, rx) = mpsc::channel();

    let accept_thread = thread::spawn(move || {
        while !stop_flag.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok(connection) => {
                    let mut reader = BufReader::new(connection);
                    let mut line = String::new();
                    if reader.read_line(&mut line).is_err() {
                        continue;
                    }
                    if reader.get_mut().write_all(b"ok\n").is_err() {
                        continue;
                    }
                    if let Ok(incoming) = serde_json::from_str::<Vec<PathBuf>>(line.trim()) {
                        if tx.send(incoming).is_err() {
                            break;
                        }
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(_) => {
                    thread::sleep(Duration::from_millis(5));
                }
            }
        }
    });

    let started = Instant::now();
    loop {
        let remaining = COALESCE_MAX.saturating_sub(started.elapsed());
        if remaining.is_zero() {
            break;
        }
        match rx.recv_timeout(COALESCE_QUIET.min(remaining)) {
            Ok(more) => paths.extend(more),
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => break,
        }
    }
    stop.store(true, Ordering::SeqCst);
    let _ = accept_thread.join();

    Ok(dedupe_existing(paths))
}

fn dedupe_existing(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    paths
        .into_iter()
        .filter(|path| path.exists())
        .filter(|path| seen.insert(path_key(path)))
        .collect()
}

fn path_key(path: &Path) -> String {
    std::path::absolute(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .to_ascii_lowercase()
}

fn compress_batch(paths: Vec<PathBuf>) -> Result<usize, String> {
    let items = plan_batch(paths)?;

    let mut completed = 0usize;
    let mut errors = Vec::new();
    for item in items {
        let label = item.destination.display().to_string();
        match compress_to(item.paths, item.destination) {
            Ok(()) => completed += 1,
            Err(error) => errors.push(format!("{label}: {error}")),
        }
    }

    if errors.is_empty() {
        Ok(completed)
    } else {
        Err(errors.join("\n"))
    }
}

pub fn plan_batch(paths: Vec<PathBuf>) -> Result<Vec<BatchItem>, String> {
    let mut groups: BTreeMap<String, (PathBuf, Vec<PathBuf>)> = BTreeMap::new();
    for path in dedupe_existing(paths) {
        let parent = absolute_parent(&path);
        groups
            .entry(parent.to_string_lossy().to_ascii_lowercase())
            .or_insert_with(|| (parent, Vec::new()))
            .1
            .push(path);
    }

    if groups.is_empty() {
        return Err("압축할 항목을 찾지 못했습니다.".to_string());
    }

    let mut items = Vec::with_capacity(groups.len());
    for (_, (parent, paths)) in groups {
        let destination = if paths.len() == 1 {
            single_destination(&paths[0])?
        } else {
            let name = group_name(&parent);
            unique_zip_destination(&parent, name)
        };
        items.push(BatchItem { paths, destination });
    }
    Ok(items)
}

fn group_name(parent: &Path) -> &str {
    parent
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("선택한 항목")
}

fn absolute_parent(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    absolute.parent().map(Path::to_path_buf).unwrap_or(absolute)
}

fn single_destination(path: &Path) -> Result<PathBuf, String> {
    let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
        return Err("이름을 찾지 못했습니다.".to_string());
    };
    let name = if path.is_dir() {
        file_name.to_string()
    } else {
        path.file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or(file_name)
            .to_string()
    };
    let location = path.parent().unwrap_or_else(|| Path::new("."));
    Ok(unique_zip_destination(location, &name))
}

fn compress_to(paths: Vec<PathBuf>, destination: PathBuf) -> Result<(), String> {
    let task = archive::start_compress(
        paths,
        destination,
        CompressOptions {
            password: None,
            split_mb: None,
            level: CompressionLevel::Normal,
        },
    );
    wait_for(&task)
}

fn wait_for(task: &ZipTask) -> Result<(), String> {
    loop {
        match task.rx.recv() {
            Ok(Event::Progress(_)) | Ok(Event::Entry(_)) | Ok(Event::EntryProgress(_)) => {}
            Ok(Event::Done(result)) => return result,
            Err(_) => return Err("압축 작업이 중단되었습니다.".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn groups_multiple_files_into_one_zip() {
        let root = std::env::temp_dir().join(format!(
            "doleun_zip-headless-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        let mut paths = Vec::new();
        for index in 0..3 {
            let path = root.join(format!("{index}.txt"));
            fs::write(&path, b"x").unwrap();
            paths.push(path);
        }

        let created = compress_batch(paths).unwrap();
        assert_eq!(created, 1);

        let folder_name = root.file_name().unwrap().to_string_lossy();
        let zip_path = root.join(format!("{folder_name}.zip"));
        assert!(zip_path.exists());

        let file = fs::File::open(&zip_path).unwrap();
        let archive = zip::ZipArchive::new(file).unwrap();
        assert_eq!(archive.len(), 3);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn coalesce_releases_socket_after_collect() {
        let root = std::env::temp_dir().join(format!(
            "doleun_zip-headless-socket-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        let file = root.join("a.zip");
        fs::write(&file, b"zip").unwrap();
        let socket = format!(
            "doleun_zip-test-socket-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );

        let first = coalesce(&socket, vec![file.clone()]);
        assert!(first.is_ok());
        assert_eq!(first.unwrap().unwrap().len(), 1);

        let second = coalesce(&socket, vec![file.clone()]);
        assert!(second.is_ok());
        assert_eq!(second.unwrap().unwrap().len(), 1);

        let _ = fs::remove_dir_all(&root);
    }
}
