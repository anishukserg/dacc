use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-pilot-verdict",
    title: NonEmptyStr::new("Вердикт пилота B: девять гипотез против критериев до старта"),
    angle: NonEmptyStr::new(
        "Чтение вердикта v0012 (Reviewer C, 2026-09-29) против девяти гипотез пилота и их мер — как исход направления пилота, а не как мнение о методологии."
    ),
    work: crate::work::w_pilot_verdict,
    reviewer: Reviewer::Outside {
        name: NonEmptyStr::new("Reviewer C"),
    },
    // Запись до привязки проверки к дереву: прочитанный коммит не назван.
    reviewed: Reviewed::Unbound,
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Вердикт — продолжать: все девять гипотез держатся против критериев, записанных до старта. Компилируемые ссылки ловят переименования и удаления (H1), запись стоит минут (H2), никто не обходит гейт — 104 из 112 коммитов после переключения несут основание (H3), доля Toil нулевая (H4), каждое приземление несёт gate-запись на том же дереве (H5), радиус размечен честно (H6), учёт постоянен — три записи на работу (H7), конвертация без потерь байт-в-байт на 48 записях (H8), локальные типы зарабатывают своё место (H9)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Открытые зазоры названы границами, а не провалами гипотез: шаг external names калитки ни разу не исполнялся, потому что список внешних имён пуст, и на момент чтения семь из шестьдесят двух инвариантов не были Enforced. Что стало: в реестре пилота B все инварианты уже Enforced, и шесть обещаний пилота получили записи-исполнители (adr-2026-068 пилота B)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Что с находками: вердикт становится исходом направления t-external-pilot; наблюдение «gate_command дублирует состав шагов гейта» продолжает вопрос замены против дополнения (решение 28 уже выбрало замену) — работой w-gate-composition; «work new не выражает --origin obligation» — работой w-work-new-obligation; двойной прогон пересекающихся шагов был закрыт ещё в s-pilot-gate-findings."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Состояние проставлено при переходе на состояния находок (работа w-review-links): судьба названа в тексте находки."),
            },
        },
    ],
    authors: nonempty_str!["Reviewer C"],
    decided_at: dacc_core::date!(2026, 9, 29),
);
