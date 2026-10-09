//! Вывод git и хуков коммита: в журнал или на терминал с копией в памяти.

use super::{refuse, Refusal};
use crate::code;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;

/// Куда идёт вывод git и хуков: в журнал или на терминал с копией в памяти.
pub(super) struct Output {
    log: Option<File>,
    path: Option<PathBuf>,
    /// Копия вывода, когда журнала нет: по ней находится причина отказа хука.
    seen: Mutex<String>,
}

impl Output {
    pub(super) fn open(path: Option<&Path>) -> Result<Output, Refusal> {
        let Some(path) = path else {
            return Ok(Output {
                log: None,
                path: None,
                seen: Mutex::new(String::new()),
            });
        };
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|_| {
                refuse(
                    2,
                    code::LOG_NOT_OPEN,
                    format!("cannot create a directory for {}", path.display()),
                )
            })?;
        }
        let log = File::create(path).map_err(|_| {
            refuse(
                2,
                code::LOG_NOT_OPEN,
                format!("cannot open log {}", path.display()),
            )
        })?;
        Ok(Output {
            log: Some(log),
            path: Some(path.to_path_buf()),
            seen: Mutex::new(String::new()),
        })
    }

    /// Собственное сообщение инструмента.
    pub(super) fn note(&self, text: &str) {
        match self.log.as_ref() {
            Some(mut log) => {
                let _ = log.write_all(text.as_bytes());
            }
            None => eprint!("{text}"),
        }
    }

    /// Всё, что напечатали git и хуки: из журнала или из копии в памяти.
    pub(super) fn text(&self) -> String {
        match &self.path {
            Some(path) => fs::read(path)
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                .unwrap_or_default(),
            None => self
                .seen
                .lock()
                .map(|seen| seen.clone())
                .unwrap_or_default(),
        }
    }

    /// Запускает команду с выводом в журнал или на терминал; успех — код 0.
    pub(super) fn run(&self, command: &mut Command) -> bool {
        if let Some(log) = &self.log {
            let (Ok(out), Ok(err)) = (log.try_clone(), log.try_clone()) else {
                return false;
            };
            command.stdout(out).stderr(err);
            return command.status().is_ok_and(|status| status.success());
        }
        // Без журнала вывод идёт на терминал сразу и копируется в память.
        command.stdout(Stdio::piped()).stderr(Stdio::piped());
        let Ok(mut child) = command.spawn() else {
            return false;
        };
        let (out, err) = (child.stdout.take(), child.stderr.take());
        std::thread::scope(|scope| {
            scope.spawn(|| self.tee(out, false));
            scope.spawn(|| self.tee(err, true));
        });
        child.wait().is_ok_and(|status| status.success())
    }

    /// Строки потока — на терминал и в копию.
    fn tee(&self, stream: Option<impl Read>, to_stderr: bool) {
        let Some(stream) = stream else { return };
        let mut reader = BufReader::new(stream);
        let mut line = Vec::new();
        while reader
            .read_until(b'\n', &mut line)
            .is_ok_and(|read| read > 0)
        {
            let text = String::from_utf8_lossy(&line);
            if to_stderr {
                eprint!("{text}");
            } else {
                print!("{text}");
            }
            if let Ok(mut seen) = self.seen.lock() {
                seen.push_str(&text);
            }
            line.clear();
        }
    }
}
