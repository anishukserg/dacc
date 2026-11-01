use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-digest-source",
    specification: crate::rfc::rfc_2026_004,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "новая ветка вердикта могла напечатать digest без строки source: или с округлённым числом подавленного, и ответ выглядел бы правдоподобно"
        ),
        tests: nonempty![crate::anchor::digest_source_and_suppressed_enforced],
    }),
    statement: NonEmptyStr::new(
        "Digest всегда называет путь к полному журналу и точное число подавленных сообщений."
    ),
    rationale: "Digest печатает одна функция Data::text — её зовут и команда cargo dacc digest, и показ отказа шага калитки (print_log), и раннер, — а машинную форму собирает одна Data::json; строки source: и suppressed N of M lines в обеих не условные и остаются при усечении ответа до потолка. Число подавленного — счётчик разбора (каждая свёрнутая непустая строка прибавляет единицу), а не оценка. Обход опробован тестом digest-source-and-suppressed-enforced: формы журналов с заранее построенными числами, текстовая и машинная, и сумма по каталогу.",
    enforced_by: &[
        crate::anchor::digest_names_source_and_suppressed,
        crate::anchor::digest_json_names_source_and_suppressed,
    ],
    tests: &[crate::anchor::digest_source_and_suppressed_enforced],
);
