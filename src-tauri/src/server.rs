use std::error::Error;
use std::fs::{self, File};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use std::{env, thread};

use tauri::{AppHandle, Manager, Url};

// Not 8000, so the installed app keeps running alongside `npm run dev`...
const PORT: u16 = 8765;

/// The release build's own copy of the server, bundled into the app and stopped when the app quits.
pub struct Server(Mutex<Child>);

impl Server {
    pub fn start(app: &AppHandle) -> Result<Self, Box<dyn Error>> {
        let dir = app.path().resource_dir()?.join("server");
        let env = environment(app)?;
        let log = log_file(app)?;

        let migrated = Command::new(dir.join("ynava"))
            .args(["migrate", "--force"])
            .current_dir(&dir)
            .envs(env.clone())
            .stdout(log.try_clone()?)
            .stderr(log.try_clone()?)
            .status()?;

        if !migrated.success() {
            return Err(format!("Migrations failed. See {}", log_path(app)?.display()).into());
        }

        let child = Command::new(dir.join("ynava"))
            .current_dir(&dir)
            .envs(env)
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;

        Ok(Self(Mutex::new(child)))
    }

    pub fn wait_until_ready(&self, app: &AppHandle) -> Result<(), Box<dyn Error>> {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, PORT));
        let started = Instant::now();

        while started.elapsed() < Duration::from_secs(30) {
            if TcpStream::connect_timeout(&address, Duration::from_millis(200)).is_ok() {
                return Ok(());
            }

            if let Some(status) = self.0.lock().unwrap().try_wait()? {
                return Err(format!("The server stopped ({status}). See {}", log_path(app)?.display()).into());
            }

            thread::sleep(Duration::from_millis(100));
        }

        Err(format!("The server didn't start. See {}", log_path(app)?.display()).into())
    }

    pub fn stop(&self) {
        let _ = self.0.lock().unwrap().kill();
    }
}

pub fn url() -> Url {
    format!("http://localhost:{PORT}").parse().unwrap()
}

fn env_path(app: &AppHandle) -> Result<PathBuf, tauri::Error> {
    Ok(app.path().app_config_dir()?.join(".env"))
}

fn environment(app: &AppHandle) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let path = env_path(app)?;

    if !path.exists() {
        return Err(format!("ynava reads its settings from {}. Copy your .env there.", path.display()).into());
    }

    let mut env = Vec::new();

    // Apps opened from the Finder don't get the shell's PATH, which is where gh, jira and solo live...
    if let Some(path) = login_shell_path() {
        env.push(("PATH".into(), path));
    }

    env.extend(dotenvy::from_path_iter(&path)?.collect::<Result<Vec<_>, _>>()?);
    env.extend([
        ("DB_CONNECTION".into(), "sqlite".into()),
        ("DATABASE_URL".into(), database_url(app)?),
        ("APP_ENV".into(), "production".into()),
        ("APP_DEBUG".into(), "false".into()),
        ("APP_URL".into(), url().as_str().trim_end_matches('/').into()),
        ("SERVER_HOST".into(), Ipv4Addr::LOCALHOST.to_string()),
        ("SERVER_PORT".into(), PORT.to_string()),
    ]);

    Ok(env)
}

/// The app's data lives beside its settings, not in the bundle, which is replaced on every install.
fn database_url(app: &AppHandle) -> Result<String, Box<dyn Error>> {
    let dir = app.path().app_data_dir()?;
    fs::create_dir_all(&dir)?;

    Ok(format!("sqlite://{}?mode=rwc&journal_mode=wal", dir.join("database.sqlite").display()))
}

fn login_shell_path() -> Option<String> {
    let shell = env::var("SHELL").ok()?;
    let output = Command::new(shell)
        .args(["-ilc", "printf '\\n__YNAVA_PATH__%s' \"$PATH\""])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;

    String::from_utf8(output.stdout)
        .ok()?
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix("__YNAVA_PATH__"))
        .map(str::to_owned)
}

fn log_file(app: &AppHandle) -> Result<File, Box<dyn Error>> {
    let path = log_path(app)?;
    fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;

    Ok(File::create(path)?)
}

fn log_path(app: &AppHandle) -> Result<PathBuf, tauri::Error> {
    Ok(app.path().app_log_dir()?.join("server.log"))
}
