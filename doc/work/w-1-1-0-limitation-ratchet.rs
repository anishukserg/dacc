use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-1-1-0-limitation-ratchet",
    title: NonEmptyStr::new("Храповик состояний ограничений: Live при приземлённых работах и Resolved без опоры не собираются"),
    slice: crate::slice::s_1_1_0_limitation_lifecycle,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Реестр ограничений утверждает, что ограничение открыто, пока каждая объявляющая его работа приземлена, и ничего не проверяет ссылку Resolved: она может назвать неприземлённую работу или работу, не объявляющую это ограничение.") },
    taxon: taxon!(Subsystem, Work),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Реестр, где ограничение Live объявлено только приземлёнными работами, и реестр, где Resolved(w) называет неприземлённую работу или работу, не объявляющую это ограничение, не собираются: на каждую запись одна сверка, и сообщение называет slug записи, случай и следующий шаг. Живое ограничение с начатой, запланированной или только снятой работой, принятое ограничение и ограничение без объявляющей работы судятся как прежде. Сверку порождает только emit_registry; emit_limitation_checks состояний не знает."),
);
