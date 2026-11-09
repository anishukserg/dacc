use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-evidence-kinds",
    title: NonEmptyStr::new("Анти-вакуумные виды доказательства заявлены, но не выражены типом"),
    violated: NonEmptyStr::new(
        "GUARANTEES.md обещает содержательность проверки — тест падал до починки, проверка ловит внесённые поломки, «ничего не найдено» не засчитывается успехом, — и DACC 1.1 называет виды доказательства RedBefore, MutationProof и AntiVacuum, а событие landed несёт только Gate или History: заявить вид нечем, пустой предмет ничто не отвергает, и приземление дефекта без «тест падал до починки» неотличимо от содержательного."
    );
    status: LimitationStatus::Resolved(crate::work::w_evidence_land)
);
