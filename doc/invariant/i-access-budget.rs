use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-access-budget",
    specification: crate::rfc::rfc_2026_004,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "новая читающая команда или новая ветка ответа могла печатать без потолка, считать его в символах вместо байтов, снимать его без флага --full или усекать молча — без подвала shown X of Y и полей shown, total, truncated; а digest мог прятать число ошибок за усечением"
        ),
        tests: nonempty![
            crate::anchor::access_budget_enforced,
            crate::anchor::digest_budget_enforced,
        ],
    }),
    statement: NonEmptyStr::new(
        "Ответ читающей команды слоя доступа не превышает её бюджета в байтах; усечение явное."
    ),
    rationale: "Результат инструмента живёт в контексте агента сотни ходов, и каждый ход платит за него снова, поэтому важен потолок ответа, а не средний размер. ACCESS_LIMIT — 8192 байта у show, refs, find, brief, where, digest и run (map, ls и state держат свои, i-map-limit и i-state-limit), а fit собирает ответ уже усечённым: длина считается по готовому ответу в байтах, с экранированием JSON и подвалом усечения, и усечение идёт между элементами, а clip режет поле по границе символа. Усечение названо строкой shown X of Y с тем, как получить остальное, и полями shown, total, truncated; число ошибок и упавших тестов берётся из полного digest, а не из показанного. Обход опробован двумя тестами: access-budget-enforced прогоняет пять команд слоя доступа в тексте и в JSON на реестре, который не влезает, digest-budget-enforced — digest и run на журнале из четырёхсот различных ошибок с кириллицей.",
    enforced_by: &[
        crate::anchor::access_limit,
        crate::anchor::access_budget_fit,
        crate::anchor::access_clip,
        crate::anchor::explicit_truncation,
    ],
    tests: &[
        crate::anchor::access_budget_enforced,
        crate::anchor::digest_budget_enforced,
    ],
);
