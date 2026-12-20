//! Класс статуса ограничения, прочитанный из текста записи, совпадает со значением, которое видит
//! компилятор (дефект, работа w-limitation-status-agreement, ограничение
//! l-status-read-from-text): тип-тень `LimitationStatus` в файле записи — текст называет живое,
//! компилятор вычисляет принятое — не собирается, а сообщение называет slug записи. Честные
//! записи всех трёх форм собираются, и значение не из трёх форм (`status: HIDDEN`) скан не
//! утверждает: запись легальна для компилятора, команды называют её `unreadable`. Утверждение
//! вычисляет компилятор, поэтому проверка — сборка, в обеих формах реестра: прямой (слои
//! `dacc-*`) и на одном фасаде `dacc`.

#[path = "support/facade_registry.rs"]
mod facade_registry;
// Оснастка реестра открыта только в тестовой сборке: `expect` на ошибке ввода-вывода в ней — отказ теста.
#[cfg(test)]
#[path = "support/limitation_registry.rs"]
mod limitation_registry;
#[path = "support/registry_build.rs"]
mod registry_build;
use limitation_registry::{
    builds, refused, registry, Limitation, Origin, State, Status, Work, FORMS,
};

/// Тип-тень: текст называет живое, компилятор видит принятое, и отказ называет запись, класс
/// из текста и способ починки; честный сосед по реестру в сообщении не назван.
#[test]
fn a_shadow_type_is_refused_with_the_slug() {
    for form in FORMS {
        let root = registry(
            form,
            "agreement-shadow",
            &[
                Limitation("l-shadow", Status::ShadowedLive),
                Limitation("l-honest", Status::Accepted),
            ],
            &[],
        );
        let output = refused(form, &root);
        assert!(
            output.contains(
                "by its text the limitation l-shadow has the status class Live, the compiler evaluated otherwise"
            ),
            "{}: {output}",
            form.tag
        );
        assert!(
            !output.contains("limitation l-honest has the status class"),
            "{}: {output}",
            form.tag
        );
    }
}

/// Честные записи всех трёх форм собираются: текст и значение согласны.
#[test]
fn honest_records_of_all_three_forms_build() {
    for form in FORMS {
        let root = registry(
            form,
            "agreement-honest",
            &[
                Limitation("l-live", Status::Live),
                Limitation("l-accepted", Status::Accepted),
                Limitation("l-resolved", Status::Resolved("w-resolved")),
            ],
            &[
                Work("w-live", Origin::Divergence("l-live"), State::Planned),
                Work(
                    "w-resolved",
                    Origin::Divergence("l-resolved"),
                    State::Landed,
                ),
            ],
        );
        builds(form, &root);
    }
}

/// Записи, которые собираются, хотя скан не утверждает их или читает не по первой строке. Значение не
/// из трёх литеральных форм скан не утверждает: оно принятое для компилятора, и если бы скан
/// утвердил запись как живую, сборка упала бы; команды называют такую запись `unreadable`. Честная
/// запись, у которой заголовок (поле до статуса) — сырая строка с нечётным числом `"`, читается
/// правильно: лексика записи знает сырые строки, а не теряет чётность кавычек и не читает принятое
/// как живое. Принятой работа не
/// нужна, поэтому реестр из одной записи.
#[test]
fn an_unreadable_value_and_a_raw_string_build() {
    for (case, slug, status) in [
        ("agreement-hidden", "l-hidden", Status::Hidden),
        ("agreement-raw", "l-raw", Status::AcceptedRawTitle),
    ] {
        for form in FORMS {
            builds(
                form,
                &registry(form, case, &[Limitation(slug, status)], &[]),
            );
        }
    }
}
