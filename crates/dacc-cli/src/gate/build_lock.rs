//! Замок прогона калитки (работа w-attack-count-flake).
//!
//! Журналы шагов (`target/gate/attacks.log` и другие), файлы пробы и каталоги
//! сборки делит всякий прогон калитки над одним деревом: ручной `gate`, фоновый
//! прогон, хук коммита. Журнал открывается заново при каждом шаге (усечение без
//! дозаписи), и два прогона писали в него со своих смещений: после конца
//! второго оставался хвост первого, и число прошедших атак на неизменном дереве
//! расходилось с настоящим. Замок держит один прогон над основным каталогом
//! сборки; второй ждёт, как cargo ждёт свой замок каталога сборки.
//!
//! Замок — тот же файл с номером процесса, что у коммита и журнала: брошенный
//! умершим процессом снимает ожидающий. Ожидание — `DACC_GATE_LOCK_WAIT`
//! секунд, по умолчанию как у коммита.
//!
//! Замок сборки — последний в порядке замков: перед ним стоит замок выгрузки
//! дерева (`export_lock`), и процесс, держащий замок сборки, замков выгрузки,
//! коммита и журнала не ждёт.
//!
//! Цена принята сознательно (верность важнее скорости): калитка хука
//! pre-commit ждёт идущий ручной или фоновый прогон над тем же деревом и всё
//! это время держит `index.lock` git — другие команды git в этом рабочем
//! дереве ждут вместе с ней, не дольше срока ожидания. Ожидающий пишет в stderr,
//! кого ждёт.

use super::Fail;
use crate::code;
use crate::commit;
use crate::layout;
use crate::lock::Lock;
use std::path::Path;

/// Ожидание замка в секундах; та же переменная задаёт ожидание замка выгрузки.
pub(super) const WAIT_VAR: &str = "DACC_GATE_LOCK_WAIT";

/// Замок прогона над основным каталогом сборки `target`; снимается, когда
/// возвращённое значение отпущено.
pub(super) fn acquire(target: &Path) -> Result<Lock, Fail> {
    let path = target.join(layout::GATE_LOCK);
    let wait = Lock::wait_from_env(WAIT_VAR, commit::DEFAULT_TIMEOUT);
    if path.exists() {
        eprintln!(
            "gate: another gate run holds {} — waiting up to {}s",
            path.display(),
            wait.as_secs()
        );
    }
    Lock::acquire(&path, wait).map_err(|problem| Fail {
        step: match problem.strip_prefix("commit lock") {
            Some(rest) => format!("gate lock{rest}"),
            None => format!("gate lock: {problem}"),
        },
        refusal: code::LOCK_NOT_ACQUIRED,
        exit_code: 2,
    })
}
