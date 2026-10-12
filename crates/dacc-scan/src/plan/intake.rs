//! Входящие (решение 65, работа w-intake-record): скан каталога `intake` и
//! утверждение сверки заявок с работами.

use std::path::Path;

use super::{scan_plan, INTAKES};
use crate::{ScanError, ScannedSlug};

/// Каталог записей входящих в каталоге реестра.
pub(crate) const DIR: &str = "intake";

/// Каталог необязателен: реестр без входящих остаётся валидным и порождает
/// пустой список и пустой модуль ссылок (нужны ссылке `WorkOrigin::Request`).
pub(crate) fn scan_intakes(registry_dir: &Path) -> Result<Vec<ScannedSlug>, ScanError> {
    let dir = registry_dir.join(DIR);
    if dir.is_dir() {
        scan_plan(&dir, &INTAKES)
    } else {
        Ok(Vec::new())
    }
}

/// Утверждение «исход заявки и происхождение работы сходятся в обе стороны».
/// Порождается, когда в реестре есть заявки: работа `Request` без заявки не
/// компилируется (ссылка не резолвится), а сверку вычисляет компилятор.
pub(crate) fn emit_intake_checks(intakes: &[ScannedSlug]) -> String {
    if intakes.is_empty() {
        return String::new();
    }
    String::from(
        "// Every intake outcome agrees with the origin of its work, and every Request work with its intake — the compiler evaluates it (decision 65).\nconst _: () = assert!(dacc_work::intakes_reconciled(ALL_INTAKES, ALL_WORK), \"dacc: an intake outcome and the Request origin of its work disagree\");\n",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Status;

    #[test]
    fn the_reconciliation_is_emitted_only_when_intakes_exist() {
        let entry = ScannedSlug {
            slug: "i-ask".into(),
            status: Status::Draft,
            file: "/x/i-ask.rs".into(),
        };
        let code = emit_intake_checks(&[entry]);
        crate::tests::assert_no_swallowed_checks("intake checks", &code);
        assert!(
            code.contains("intakes_reconciled(ALL_INTAKES, ALL_WORK)"),
            "{code}"
        );
        assert!(emit_intake_checks(&[]).is_empty());
    }
}
