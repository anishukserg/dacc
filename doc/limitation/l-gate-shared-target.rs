use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-gate-shared-target",
    title: NonEmptyStr::new("Выгрузки калитки делят каталог сборки"),
    violated: NonEmptyStr::new(
        "Вердикт калитки — вердикт проверяемого дерева: сборка выгрузки коммита и выгрузки приземления не делят артефакты, и бинарник, исполняемый тестами, собран из того же дерева, что и проверяется (решения 4 и 33)."
    );
    status: LimitationStatus::Resolved(crate::work::w_gate_target_isolation)
);
