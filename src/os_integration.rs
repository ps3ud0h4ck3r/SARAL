//! L8, Linux filesystem, networking and OS integration.
//! The runtime exposes safe project-scoped filesystem access plus HTTP and OS utilities.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::runtime::Runtime;

#[derive(Debug, Clone)]
pub struct OsInfo {
    pub os: String,
    pub architecture: String,
    pub executable: PathBuf,
    pub current_dir: PathBuf,
}

pub fn os_info() -> OsInfo {
    OsInfo {
        os: std::env::consts::OS.to_string(),
        architecture: std::env::consts::ARCH.to_string(),
        executable: std::env::current_exe().unwrap_or_default(),
        current_dir: std::env::current_dir().unwrap_or_default(),
    }
}

pub fn env(name: &str) -> Option<String> { std::env::var(name).ok() }

pub fn project_list(runtime: &Runtime, relative: impl AsRef<Path>) -> Result<Vec<PathBuf>, String> {
    let root = runtime.workspace_path(relative)?;
    let mut entries = Vec::new();
    for entry in fs::read_dir(&root).map_err(|e| format!("Could not list '{}': {}", root.display(), e))? {
        entries.push(entry.map_err(|e| format!("Could not read directory: {}", e))?.path());
    }
    entries.sort();
    Ok(entries)
}

pub fn project_timestamp() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

pub fn http_get(url: &str) -> Result<String, String> {
    ureq::get(url).call()
        .map_err(|e| format!("HTTP GET failed: {}", e))?
        .into_string()
        .map_err(|e| format!("HTTP GET failed: {}", e))
}

pub fn http_post_json(url: &str, body: &str) -> Result<String, String> {
    ureq::post(url)
        .set("Content-Type", "application/json")
        .send_string(body)
        .map_err(|e| format!("HTTP POST failed: {}", e))?
        .into_string()
        .map_err(|e| format!("HTTP POST failed: {}", e))
}

pub fn run_program(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("Could not start '{}': {}", program, e))?;
    if !output.status.success() {
        return Err(format!("'{}' exited with status {}", program, output.status));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_linux_environment() {
        let info = os_info();
        assert_eq!(info.os, std::env::consts::OS);
        assert_eq!(info.architecture, std::env::consts::ARCH);
    }

    #[test]
    fn runs_system_command() {
        let output = run_program("sh", &["-c", "printf SARAL"]);
        assert_eq!(output.unwrap(), "SARAL");
    }

    #[test]
    fn timestamp_is_nonzero() {
        assert!(project_timestamp() > 0);
    }

    #[test]
    fn local_http_get_works() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0u8; 1024];
            let _ = stream.read(&mut request);
            stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nSARAL"
            ).unwrap();
        });

        let body = http_get(&format!("http://{}", address)).unwrap();
        server.join().unwrap();
        assert_eq!(body, "SARAL");
    }
}
