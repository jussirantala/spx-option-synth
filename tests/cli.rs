use serde_json::Value;
use spx_option_synth::config::Config;
use std::{
    fs,
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

fn binary() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_spx-option-synth"));
    for key in ["DATA_DIR", "CONFIG", "BIND", "LOG"] {
        command.env_remove(format!("SPX_SYNTH_{key}"));
    }
    command
}

struct TempConfigDir(PathBuf);

impl TempConfigDir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("spx-cli-{}-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempConfigDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn get(addr: SocketAddr, path: &str) -> io::Result<Value> {
    let timeout = Duration::from_millis(150);
    let mut stream = TcpStream::connect_timeout(&addr, timeout)?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
    )?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    let (headers, body) = response.split_once("\r\n\r\n").unwrap();
    assert!(headers.starts_with("HTTP/1.1 200 OK"), "{headers}");
    Ok(serde_json::from_str(body)?)
}

fn coverage(command: &mut Command) -> Value {
    let reservation = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = reservation.local_addr().unwrap();
    command.env("SPX_SYNTH_BIND", addr.to_string());
    drop(reservation);
    let mut server = Server(
        command
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap(),
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        assert_eq!(
            server.0.try_wait().unwrap(),
            None,
            "server exited before readiness"
        );
        if let Ok(health) = get(addr, "/healthz") {
            assert_eq!(health["status"], "ok");
            return get(addr, "/v1/data").unwrap();
        }
        assert!(Instant::now() < deadline, "server did not become ready");
        thread::sleep(Duration::from_millis(25));
    }
}

#[test]
fn print_config_round_trips_through_the_binary_and_env_only_serves_data() {
    let output = binary().arg("print-config").output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let config: Config = toml::from_str(std::str::from_utf8(&output.stdout).unwrap()).unwrap();
    assert_eq!(config, Config::default());

    let dir = TempConfigDir::new("roundtrip");
    let config_path = dir.0.join("generated.toml");
    fs::write(&config_path, output.stdout).unwrap();
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let with_config = coverage(
        binary()
            .current_dir(&dir.0)
            .arg("--config")
            .arg(config_path)
            .arg("--data-dir")
            .arg(&fixtures),
    );
    let env_only = coverage(
        binary()
            .current_dir(&dir.0)
            .env("SPX_SYNTH_DATA_DIR", &fixtures)
            .env("SPX_SYNTH_LOG", "warn"),
    );
    assert_eq!(with_config, env_only);
    assert_eq!(env_only["base_step_ms"], 60000);
    for key in ["vix_loaded", "treasury_loaded", "dividends_loaded"] {
        assert_eq!(env_only[key], true);
    }
}

#[test]
fn invalid_toml_is_reported_before_attempting_data_load() {
    let dir = TempConfigDir::new("invalid");
    let path = dir.0.join("bad.toml");
    fs::write(&path, "[api]\nmax_base_bars = 0\n").unwrap();
    let output = binary()
        .arg("--config")
        .arg(path)
        .arg("--data-dir")
        .arg(dir.0.join("missing"))
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("api.max_base_bars") && !stderr.contains("spx.csv"),
        "{stderr}"
    );
}
