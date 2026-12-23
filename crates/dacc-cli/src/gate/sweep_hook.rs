//! Чистка каталогов сборки в калитке (работа w-build-dir-sweep, ADR-2026-086): шаг с JSON-сборкой
//! дописывает хэши, названные его журналом, в журнал использования каталога сборки, а в конце
//! прогона, при любом вердикте, [`Sweeper::finish`] чистит эти каталоги. Шаг на тестовой машине
//! через `cargo_step` не идёт: пути в его журнале — машины, и местный каталог он не собирал.

use super::Gate;
use crate::sweep::{self, Tree};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

/// Каталоги сборки с JSON-сборкой dacc в этом прогоне; ячейка общая у копий калитки.
pub(super) type Built = Rc<RefCell<BTreeSet<PathBuf>>>;

/// Чистка в конце прогона: дерево с окном из его `dacc.toml` и каталоги, где шла сборка.
pub(super) struct Sweeper {
    tree: Tree,
    built: Built,
}

impl Sweeper {
    /// Чистит каталоги сборки прогона; сбой — строка на stderr, вердикт прогона тот же.
    pub(super) fn finish(self) {
        let dirs: Vec<PathBuf> = self.built.borrow().iter().cloned().collect();
        sweep::finish(&dirs, &self.tree);
    }
}

/// Каталог сборки команды: `CARGO_TARGET_DIR`, заданный ей (`build_env`).
fn target_of(command: &Command) -> Option<PathBuf> {
    command
        .get_envs()
        .find(|(key, _)| *key == "CARGO_TARGET_DIR")
        .and_then(|(_, value)| value)
        .map(PathBuf::from)
}

impl Gate {
    pub(super) fn sweeper(&self) -> Sweeper {
        Sweeper {
            tree: Tree {
                root: self.root.clone(),
                keep_days: self.config.sweep_keep_days,
            },
            built: Rc::clone(&self.built),
        }
    }

    /// Общий замок каталога сборки команды на время её запуска: чистка соседнего прогона dacc не
    /// удалит то, что шаг собирает и запускает, пока не записан журнал (from 1.2.0).
    pub(super) fn hold_build(command: &Command) -> Option<sweep::Building> {
        target_of(command).and_then(|dir| sweep::hold_build(&dir))
    }

    /// После шага с JSON: хэши из его журнала `log` — в журнал использования каталога сборки
    /// команды, а каталог — в перечень чистки конца прогона.
    pub(super) fn note_build(&self, command: &Command, log: &Path) {
        if let Some(dir) = target_of(command) {
            sweep::record_log(&dir, &super::read_lossy(log), self.config.sweep_keep_days);
            self.built.borrow_mut().insert(dir);
        }
    }
}
